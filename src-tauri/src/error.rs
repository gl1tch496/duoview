use std::fmt;

use serde::Serialize;

pub type Result<T> = std::result::Result<T, AppError>;

/// Errors shown to the user, so each one says what went wrong in plain words. The UI
/// has the same sentences in Arabic, in `src/i18n/ar.ts`.
#[derive(Debug)]
pub enum AppError {
    /// Duoview is running on an operating system it does not know.
    UnknownDesktopOs(&'static str),
    NoLocalNetwork,
    CodeExpired,
    DisplayMissing,
    PhoneUnreachable,
    /// The usual end of a connection, which the user should hear about too.
    PhoneLeft,
    /// The phone's browser sent something that could not be used.
    BadOffer(String),
    /// A system call failed. The text says what Duoview was doing.
    System(&'static str, String),
}

impl AppError {
    /// Adds what Duoview was doing to a lower-level error.
    pub fn system<E: fmt::Display>(doing: &'static str) -> impl FnOnce(E) -> Self {
        move |error| Self::System(doing, error.to_string())
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownDesktopOs(os) => write!(f, "Unknown desktop system: {os}"),
            Self::NoLocalNetwork => write!(
                f,
                "No local network found. Connect this computer to the same Wi-Fi as your phone."
            ),
            Self::CodeExpired => write!(f, "The code expired. Show a new one to try again."),
            Self::DisplayMissing => write!(f, "The chosen screen is no longer connected."),
            Self::PhoneUnreachable => write!(
                f,
                "The phone could not be reached. Allow Duoview through Windows Firewall and check that both are on the same Wi-Fi."
            ),
            Self::PhoneLeft => write!(f, "The phone disconnected."),
            Self::BadOffer(why) => write!(f, "The phone's browser could not connect: {why}"),
            Self::System(doing, why) => write!(f, "Could not {doing}: {why}"),
        }
    }
}

impl std::error::Error for AppError {}

/// An error as the UI receives it. Keep in sync with `Problem` in `src/types/app.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct Problem {
    /// Which error it is, for finding its translation.
    code: &'static str,
    /// The whole message in English.
    message: String,
    /// What Duoview was doing, if the message says so.
    doing: Option<&'static str>,
    /// A detail that has no translation, such as the system's own message.
    why: Option<String>,
}

impl From<&AppError> for Problem {
    fn from(error: &AppError) -> Self {
        let (code, doing, why) = match error {
            AppError::UnknownDesktopOs(os) => ("unknownDesktop", None, Some((*os).into())),
            AppError::NoLocalNetwork => ("noNetwork", None, None),
            AppError::CodeExpired => ("codeExpired", None, None),
            AppError::DisplayMissing => ("displayMissing", None, None),
            AppError::PhoneUnreachable => ("phoneUnreachable", None, None),
            AppError::PhoneLeft => ("phoneLeft", None, None),
            AppError::BadOffer(why) => ("badOffer", None, Some(why.clone())),
            AppError::System(doing, why) => ("system", Some(*doing), Some(why.clone())),
        };
        Self {
            code,
            message: error.to_string(),
            doing,
            why,
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        Problem::from(self).serialize(serializer)
    }
}
