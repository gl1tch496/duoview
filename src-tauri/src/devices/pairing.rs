//! Pairs one phone with this computer.
//!
//! A small web server gives the phone the viewer page. The QR code holds a
//! single-use secret, and the user must also allow the phone on the computer.
//! The server stops once the phone is connected.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use axum::{
    Json, Router,
    body::Body,
    extract::{ConnectInfo, DefaultBodyLimit, State},
    http::{HeaderName, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use serde::Deserialize;
use str0m::change::{SdpAnswer, SdpOffer};
use tauri::{AppHandle, Manager, UserAttentionType};
use tokio::{
    net::{TcpListener, UdpSocket},
    sync::{mpsc, oneshot, watch},
    time::{Instant, timeout, timeout_at},
};

use super::{Phone, platform::PhonePlatform, qr::QrCode, windows::random_bytes};
use crate::{
    error::{AppError, Problem, Result},
    settings::{Language, Settings},
    state::{AppState, Connection},
    stream::session::Session,
};

const CODE_LIFETIME: Duration = Duration::from_secs(5 * 60);
const ANSWER_TIME: Duration = Duration::from_secs(60);

/// Runs from showing the code until the phone disconnects.
pub async fn run(app: AppHandle, generation: u64) {
    let state = app.state::<AppState>();
    let problem = pair(&app, &state, generation)
        .await
        .err()
        .map(|error| Problem::from(&error));
    state.publish(generation, Connection::Idle, problem);
}

async fn pair(app: &AppHandle, state: &AppState, generation: u64) -> Result<()> {
    let ip = local_address().await?;
    // Listening on this one address keeps other networks out.
    let listener = TcpListener::bind((ip, 0))
        .await
        .map_err(AppError::system("open the page for the phone"))?;
    let port = listener
        .local_addr()
        .map_err(AppError::system("open the page for the phone"))?
        .port();
    let secret: String = random_bytes::<16>()?
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    // Browsers do not send the part after "#", so the secret stays out of the
    // page request.
    let url = format!("http://{ip}:{port}/#{secret}");
    let pairing = Connection::Pairing {
        qr: QrCode::new(&url)?,
        url,
    };

    let (requests, mut inbox) = mpsc::channel(1);
    let server = StopOnDrop(tokio::spawn(serve(
        listener,
        secret,
        requests,
        state.watch_settings(),
    )));
    let deadline = Instant::now() + CODE_LIFETIME;

    loop {
        state.publish(generation, pairing.clone(), None);
        let Request {
            offer,
            phone,
            mut reply,
        } = timeout_at(deadline, inbox.recv())
            .await
            .map_err(|_| AppError::CodeExpired)?
            .ok_or(AppError::CodeExpired)?;

        let approval = state.ask(generation, phone.clone());
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.request_user_attention(Some(UserAttentionType::Critical));
        }
        let allowed = tokio::select! {
            answer = timeout(ANSWER_TIME, approval) => matches!(answer, Ok(Ok(true))),
            // The phone closed the page, so show the code again.
            () = reply.closed() => continue,
        };
        if !allowed {
            let _ = reply.send(Err(Refusal::Denied));
            // Leaves the server time to tell the phone.
            tokio::time::sleep(Duration::from_millis(300)).await;
            return Ok(());
        }

        state.publish(
            generation,
            Connection::Connecting {
                phone: phone.clone(),
            },
            None,
        );
        let socket = UdpSocket::bind((ip, 0))
            .await
            .map_err(AppError::system("open the video connection"))?;
        let (session, answer) = match Session::accept(offer, socket) {
            Ok(accepted) => accepted,
            Err(error) => {
                let _ = reply.send(Err(Refusal::BadOffer));
                tokio::time::sleep(Duration::from_millis(300)).await;
                return Err(error);
            }
        };
        let _ = reply.send(Ok(answer));
        return session.run(state, generation, phone, server).await;
    }
}

/// Finds this computer's address on the local network.
async fn local_address() -> Result<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .await
        .map_err(|_| AppError::NoLocalNetwork)?;
    // Connecting a UDP socket sends nothing. It only makes the system pick the
    // network it would use, and this address is reserved for documentation.
    socket
        .connect((Ipv4Addr::new(192, 0, 2, 1), 9))
        .await
        .map_err(|_| AppError::NoLocalNetwork)?;
    match socket.local_addr().map(|address| address.ip()) {
        Ok(IpAddr::V4(ip)) if ip.is_private() || ip.is_link_local() => Ok(ip),
        _ => Err(AppError::NoLocalNetwork),
    }
}

/// Stops the web server when pairing ends for any reason.
pub struct StopOnDrop(tokio::task::JoinHandle<()>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

struct Request {
    offer: SdpOffer,
    phone: Phone,
    reply: oneshot::Sender<std::result::Result<SdpAnswer, Refusal>>,
}

#[derive(Clone)]
struct Server {
    secret: Arc<str>,
    requests: mpsc::Sender<Request>,
    /// Set while a phone waits, so a second one cannot take its place.
    busy: Arc<AtomicBool>,
    /// The page opens in the language of the app.
    settings: watch::Receiver<Settings>,
}

#[derive(Debug, Clone, Copy)]
enum Refusal {
    WrongCode,
    Busy,
    Denied,
    BadOffer,
    Closed,
}

impl IntoResponse for Refusal {
    fn into_response(self) -> axum::response::Response {
        // `viewer/viewer.js` turns these into messages.
        match self {
            Self::WrongCode => (StatusCode::FORBIDDEN, "code"),
            Self::Busy => (StatusCode::CONFLICT, "busy"),
            Self::Denied => (StatusCode::FORBIDDEN, "denied"),
            Self::BadOffer => (StatusCode::BAD_REQUEST, "offer"),
            Self::Closed => (StatusCode::GONE, "code"),
        }
        .into_response()
    }
}

async fn serve(
    listener: TcpListener,
    secret: String,
    requests: mpsc::Sender<Request>,
    settings: watch::Receiver<Settings>,
) {
    let service = router(Server {
        secret: secret.into(),
        requests,
        busy: Arc::default(),
        settings,
    })
    .into_make_service_with_connect_info::<SocketAddr>();
    let _ = axum::serve(listener, service).await;
}

fn router(server: Server) -> Router {
    Router::new()
        .route("/", get(page))
        .route(
            "/viewer.css",
            get(|| async { file("text/css", include_str!("../../../viewer/viewer.css")) }),
        )
        .route(
            "/viewer.js",
            get(|| async { file("text/javascript", include_str!("../../../viewer/viewer.js")) }),
        )
        .route(
            "/arabic.js",
            get(|| async { file("text/javascript", include_str!("../../../viewer/arabic.js")) }),
        )
        .route(
            "/controls.js",
            get(|| async {
                file(
                    "text/javascript",
                    include_str!("../../../viewer/controls.js"),
                )
            }),
        )
        .route("/connect", post(connect))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(server)
}

async fn page(State(server): State<Server>) -> impl IntoResponse {
    let language = server.settings.borrow().language;
    file("text/html; charset=utf-8", page_in(language))
}

/// The page is written in English. `viewer/arabic.js` translates it when it says so.
fn page_in(language: Language) -> String {
    let page = include_str!("../../../viewer/index.html");
    match language {
        Language::En => page.into(),
        Language::Ar => page.replacen(r#"<html lang="en">"#, r#"<html lang="ar" dir="rtl">"#, 1),
    }
}

fn file(kind: &'static str, content: impl Into<Body>) -> impl IntoResponse {
    const HEADERS: [(HeaderName, &str); 4] = [
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; media-src blob:; frame-ancestors 'none'; base-uri 'none'",
        ),
        (header::CACHE_CONTROL, "no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ];
    (HEADERS, [(header::CONTENT_TYPE, kind)], content.into())
}

#[derive(Deserialize)]
struct ConnectBody {
    secret: String,
    platform: PhonePlatform,
    offer: SdpOffer,
}

/// Waits here until the user has answered on the computer.
async fn connect(
    State(server): State<Server>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    Json(body): Json<ConnectBody>,
) -> std::result::Result<Json<SdpAnswer>, Refusal> {
    if !same(body.secret.as_bytes(), server.secret.as_bytes()) {
        return Err(Refusal::WrongCode);
    }
    if server.busy.swap(true, Ordering::AcqRel) {
        return Err(Refusal::Busy);
    }
    // Dropped when the phone leaves, which also cancels this function.
    let _free = FreeOnDrop(&server.busy);

    let (reply, answer) = oneshot::channel();
    let request = Request {
        offer: body.offer,
        phone: Phone {
            platform: body.platform,
            address: address.ip().to_string(),
        },
        reply,
    };
    server
        .requests
        .send(request)
        .await
        .map_err(|_| Refusal::Closed)?;
    answer.await.map_err(|_| Refusal::Closed)?.map(Json)
}

struct FreeOnDrop<'a>(&'a AtomicBool);

impl Drop for FreeOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Compares without revealing, through timing, how much of a guess was right.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |found, (a, b)| found | (a ^ b)) == 0
}

#[cfg(test)]
mod tests {
    use super::{Language, page_in, same};

    #[test]
    fn the_page_follows_the_language() {
        assert!(page_in(Language::En).contains(r#"<html lang="en">"#));
        assert!(page_in(Language::Ar).contains(r#"<html lang="ar" dir="rtl">"#));
    }

    #[test]
    fn only_the_exact_secret_matches() {
        assert!(same(b"abc", b"abc"));
        assert!(!same(b"abd", b"abc"));
        assert!(!same(b"", b"abc"));
        assert!(!same(b"abcd", b"abc"));
    }
}
