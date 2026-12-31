//! Phones, and how they pair with this computer.

pub mod pairing;
pub mod platform;
pub mod qr;
#[cfg(target_os = "windows")]
mod windows;

use serde::Serialize;

use self::platform::PhonePlatform;

/// The phone that asks to connect. Keep in sync with `Phone` in `src/types/device.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct Phone {
    pub platform: PhonePlatform,
    /// Its address on the local network.
    pub address: String,
}
