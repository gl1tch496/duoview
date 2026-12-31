//! Captures the frames of a screen, together with the mouse pointer.

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub use self::windows::{Capture, Gpu, Next, SystemThread};
