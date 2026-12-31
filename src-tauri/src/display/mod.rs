//! Finds the screens of this computer.
//!
//! A virtual monitor from a display driver is listed like any other. Creating one
//! from here is not implemented.

#[cfg(target_os = "windows")]
mod windows;

use serde::Serialize;

use crate::error::{AppError, Result};

#[cfg(target_os = "windows")]
pub use self::windows::list;

/// A screen, measured in real pixels. Keep in sync with `Display` in `src/types/app.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
    /// The system's handle for the screen, used by capture.
    #[serde(skip)]
    pub handle: isize,
}

/// Finds the chosen screen, or the main one when none is chosen.
pub fn find(id: Option<&str>) -> Result<Display> {
    list()?
        .into_iter()
        .find(|display| match id {
            Some(id) => display.id == id,
            None => display.primary,
        })
        .ok_or(AppError::DisplayMissing)
}
