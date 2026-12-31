//! One WebRTC connection to a phone.

use std::{
    io::ErrorKind,
    net::SocketAddr,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use str0m::{
    Candidate, Event, IceConnectionState, Input, Output, Rtc, RtcConfig,
    bwe::{Bitrate, BweKind},
    change::{SdpAnswer, SdpOffer},
    channel::ChannelId,
    format::Codec,
    media::{MediaTime, Mid, Pt},
    net::{Protocol, Receive},
};
use tokio::net::UdpSocket;

use super::video::{Message, Video};
use crate::{
    devices::{Phone, pairing::StopOnDrop},
    display::{self, Display},
    error::{AppError, Result},
    input::{Pointer, Touch, action::Action},
    settings::Settings,
    state::{AppState, Connection, Stats},
};

/// How long the phone may take to reach this computer after it was allowed.
const CONNECT_TIME: Duration = Duration::from_secs(20);
const LOWEST_BITRATE: u32 = 800_000;
const FIRST_BITRATE: u64 = 4;

/// Everything the phone can send.
#[derive(Deserialize)]
#[serde(untagged)]
enum FromPhone {
    Wish(Wish),
    Touch(Touch),
    Action(Action),
}

/// Tells the phone which controls to offer. It is only a hint: every message is
/// checked again when it arrives.
#[derive(Serialize)]
struct Abilities {
    abilities: Allowed,
}

#[derive(Serialize)]
struct Allowed {
    touch: bool,
    keyboard: bool,
    media: bool,
    lock: bool,
}

/// What the phone's menu asks for.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Wish {
    /// The list of screens to choose from.
    Screens,
    /// Another screen.
    Screen { id: String },
}

/// The answer to `Wish::Screens`.
#[derive(Serialize)]
struct Screens<'a> {
    screens: Vec<Screen>,
    shown: Option<&'a str>,
}

#[derive(Serialize)]
struct Screen {
    id: String,
    name: String,
}

pub struct Session {
    rtc: Rtc,
    socket: UdpSocket,
    address: SocketAddr,
    track: Option<(Mid, Pt)>,
    channel: Option<ChannelId>,
}

impl Session {
    /// Accepts what the phone's browser offers.
    pub fn accept(offer: SdpOffer, socket: UdpSocket) -> Result<(Self, SdpAnswer)> {
        let bad = |error: &dyn std::fmt::Display| AppError::BadOffer(error.to_string());
        let address = socket
            .local_addr()
            .map_err(AppError::system("open the video connection"))?;
        let mut rtc = RtcConfig::new()
            .clear_codecs()
            .enable_h264(true)
            .enable_bwe(Some(Bitrate::mbps(FIRST_BITRATE)))
            .set_stats_interval(Some(Duration::from_secs(1)))
            .build(Instant::now());
        let candidate = Candidate::host(address, "udp").map_err(|error| bad(&error))?;
        rtc.add_local_candidate(candidate);
        let answer = rtc
            .sdp_api()
            .accept_offer(offer)
            .map_err(|error| bad(&error))?;
        Ok((
            Self {
                rtc,
                socket,
                address,
                track: None,
                channel: None,
            },
            answer,
        ))
    }

    /// Runs until the phone leaves, and says why it ended.
    pub async fn run(
        mut self,
        state: &AppState,
        generation: u64,
        phone: Phone,
        server: StopOnDrop,
    ) -> Result<()> {
        let mut server = Some(server);
        let deadline = tokio::time::Instant::now() + CONNECT_TIME;
        let mut settings = state.watch_settings();
        let mut video: Option<Video> = None;
        let mut shown: Option<Shown> = None;
        let mut pointer = Pointer::new();
        let mut traffic = Traffic::default();
        let mut buffer = vec![0; 2000];

        loop {
            let wake = loop {
                match self.rtc.poll_output().map_err(connection)? {
                    Output::Timeout(at) => break at,
                    Output::Transmit(packet) => {
                        // A lost packet is normal here. WebRTC repairs it.
                        let _ = self
                            .socket
                            .send_to(&packet.contents, packet.destination)
                            .await;
                    }
                    Output::Event(event) => match event {
                        // This always comes after Connected.
                        Event::MediaAdded(media) => {
                            let pt = self.h264(media.mid).ok_or_else(|| {
                                AppError::BadOffer("it has no H.264 video".into())
                            })?;
                            self.track = Some((media.mid, pt));
                            video = Some(Video::start(state.watch_settings()));
                        }
                        Event::Connected => {
                            server = None;
                            let limit = settings.borrow().quality.max_bitrate();
                            self.rtc.bwe().set_bitrate(
                                // Anything above zero is filled with useless data while the
                                // screen is still, which costs Wi-Fi and the phone's battery.
                                Bitrate::ZERO,
                                Bitrate::bps(limit.into()),
                            );
                            state.publish(
                                generation,
                                Connection::Connected {
                                    phone: phone.clone(),
                                    stats: None,
                                },
                                None,
                            );
                        }
                        Event::IceConnectionStateChange(IceConnectionState::Disconnected) => {
                            return Err(AppError::PhoneLeft);
                        }
                        Event::KeyframeRequest(_) => {
                            if let Some(video) = &video {
                                video.request_full_frame();
                            }
                        }
                        Event::EgressBitrateEstimate(
                            BweKind::Twcc { estimate, .. } | BweKind::Remb { estimate, .. },
                        ) => {
                            if let Some(video) = &video {
                                // Leaves some room for repairs.
                                let usable = (estimate.as_f64() * 0.85) as u32;
                                video.set_available_bitrate(usable.max(LOWEST_BITRATE));
                            }
                        }
                        Event::ChannelData(message) => {
                            let current = settings.borrow().clone();
                            match serde_json::from_slice(&message.data) {
                                Ok(FromPhone::Action(action)) if action.allowed(&current) => {
                                    pointer.act(action);
                                }
                                // Without touch control the phone may only look.
                                Ok(FromPhone::Touch(touch)) if current.touch_control => {
                                    if let Some(shown) = &shown {
                                        pointer.apply(touch, &shown.display);
                                    }
                                }
                                Ok(FromPhone::Wish(wish)) if current.touch_control => match wish {
                                    Wish::Screens => {
                                        self.send_screens(message.id, shown.as_ref());
                                    }
                                    Wish::Screen { id } => {
                                        // The video thread follows the setting.
                                        if display::find(Some(&id)).is_ok() {
                                            state.update_settings(Settings {
                                                display_id: Some(id),
                                                ..current
                                            })?;
                                        }
                                    }
                                },
                                _ => {}
                            }
                        }
                        Event::ChannelOpen(channel, _) => {
                            self.channel = Some(channel);
                            self.send_abilities(&settings.borrow());
                        }
                        Event::ChannelClose(_) => {
                            return Err(AppError::PhoneLeft);
                        }
                        Event::PeerStats(peer) => {
                            if let Some(shown) = &shown {
                                let stats = traffic.measure(shown, peer.peer_bytes_tx, peer.rtt);
                                state.publish(
                                    generation,
                                    Connection::Connected {
                                        phone: phone.clone(),
                                        stats: Some(stats),
                                    },
                                    None,
                                );
                            }
                        }
                        _ => {}
                    },
                }
            };
            if !self.rtc.is_alive() {
                return Err(AppError::PhoneLeft);
            }

            let next = async {
                match &mut video {
                    Some(video) => video.messages.recv().await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                received = self.socket.recv_from(&mut buffer) => match received {
                    Ok((length, source)) => {
                        // Other programs can send anything here, so ignore what is
                        // not WebRTC.
                        if let Ok(contents) = buffer[..length].try_into() {
                            let input = Input::Receive(
                                Instant::now(),
                                Receive {
                                    proto: Protocol::Udp,
                                    source,
                                    destination: self.address,
                                    contents,
                                },
                            );
                            if self.rtc.accepts(&input) {
                                self.rtc.handle_input(input).map_err(connection)?;
                            }
                        }
                    }
                    // Windows reports an earlier packet that nobody received.
                    Err(error) if error.kind() == ErrorKind::ConnectionReset => {}
                    Err(error) => return Err(connection(error)),
                },
                message = next => match message {
                    Some(Message::Frame(frame)) => {
                        traffic.frames += 1;
                        if let Some((mid, pt)) = self.track
                            && let Some(writer) = self.rtc.writer(mid)
                        {
                            // From 100 ns units to the 90 kHz clock of video.
                            let time = MediaTime::from_90khz((frame.time * 9 / 1000) as u64);
                            writer
                                .write(pt, Instant::now(), time, frame.data)
                                .map_err(connection)?;
                        }
                    }
                    Some(Message::Started { display, size, hardware }) => {
                        pointer.release();
                        shown = Some(Shown { display, size, hardware });
                    }
                    Some(Message::Failed(error)) => return Err(error),
                    None => return Err(AppError::System(
                        "show the screen",
                        "the video stopped".into(),
                    )),
                },
                () = tokio::time::sleep_until(wake.into()) => {
                    self.rtc
                        .handle_input(Input::Timeout(Instant::now()))
                        .map_err(connection)?;
                }
                () = tokio::time::sleep_until(deadline), if server.is_some() => {
                    return Err(AppError::PhoneUnreachable);
                }
                Ok(()) = settings.changed() => {
                    let settings = settings.borrow_and_update();
                    if !settings.touch_control {
                        pointer.release();
                    }
                    self.send_abilities(&settings);
                    self.rtc.bwe().set_bitrate(
                        Bitrate::ZERO,
                        Bitrate::bps(settings.quality.max_bitrate().into()),
                    );
                }
            }
        }
    }

    fn send_abilities(&mut self, settings: &Settings) {
        let abilities = Abilities {
            abilities: Allowed {
                touch: settings.touch_control,
                keyboard: settings.keyboard_control,
                media: settings.media_control,
                lock: settings.lock_control,
            },
        };
        if let Some(id) = self.channel
            && let Ok(json) = serde_json::to_vec(&abilities)
            && let Some(mut channel) = self.rtc.channel(id)
        {
            let _ = channel.write(false, &json);
        }
    }

    /// Tells the phone which screens there are. It asks again if this is lost.
    fn send_screens(&mut self, channel: ChannelId, shown: Option<&Shown>) {
        let screens = display::list()
            .unwrap_or_default()
            .into_iter()
            .map(|display| Screen {
                id: display.id,
                name: display.name,
            })
            .collect();
        let answer = Screens {
            screens,
            shown: shown.map(|shown| shown.display.id.as_str()),
        };
        if let (Ok(json), Some(mut channel)) =
            (serde_json::to_vec(&answer), self.rtc.channel(channel))
        {
            let _ = channel.write(false, &json);
        }
    }

    /// Picks the H.264 variant that the encoder makes: constrained baseline.
    fn h264(&mut self, mid: Mid) -> Option<Pt> {
        let writer = self.rtc.writer(mid)?;
        let mut fallback = None;
        for params in writer.payload_params() {
            let spec = params.spec();
            if spec.codec != Codec::H264 || spec.format.packetization_mode != Some(1) {
                continue;
            }
            // The first byte of the profile. 0x42 is baseline.
            if spec
                .format
                .profile_level_id
                .is_some_and(|id| id >> 16 == 0x42)
            {
                return Some(params.pt());
            }
            fallback.get_or_insert(params.pt());
        }
        fallback
    }
}

impl Drop for Session {
    /// Tells the phone, so its picture does not just freeze.
    fn drop(&mut self) {
        let _ = self.rtc.close();
        while let Ok(output) = self.rtc.poll_output() {
            match output {
                Output::Transmit(packet) => {
                    let _ = self
                        .socket
                        .try_send_to(&packet.contents, packet.destination);
                }
                Output::Event(_) => {}
                Output::Timeout(_) => break,
            }
        }
    }
}

struct Shown {
    display: Display,
    size: (u32, u32),
    hardware: bool,
}

struct Traffic {
    frames: u32,
    bytes: u64,
    since: Instant,
}

impl Default for Traffic {
    fn default() -> Self {
        Self {
            frames: 0,
            bytes: 0,
            since: Instant::now(),
        }
    }
}

impl Traffic {
    /// Measures since the last call.
    fn measure(&mut self, shown: &Shown, bytes: u64, rtt: Option<Duration>) -> Stats {
        let seconds = self.since.elapsed().as_secs_f64().max(0.001);
        let stats = Stats {
            width: shown.size.0,
            height: shown.size.1,
            frames_per_second: (f64::from(self.frames) / seconds).round() as u32,
            kilobits_per_second: (bytes.saturating_sub(self.bytes) as f64 * 8.0 / 1000.0 / seconds)
                .round() as u32,
            round_trip_ms: rtt.map(|rtt| rtt.as_millis() as u32),
            hardware_encoder: shown.hardware,
        };
        *self = Self {
            frames: 0,
            bytes,
            since: Instant::now(),
        };
        stats
    }
}

fn connection(error: impl std::fmt::Display) -> AppError {
    AppError::system("keep the connection")(error)
}
