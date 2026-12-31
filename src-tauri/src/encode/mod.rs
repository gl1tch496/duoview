//! Encodes captured frames as H.264 video, on the GPU when it can.

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_convert;

#[cfg(target_os = "windows")]
pub use self::windows::Encoder;

/// The most frames per second to send.
pub const FRAME_RATE: u32 = 60;

/// One encoded frame.
pub struct EncodedFrame {
    pub data: Vec<u8>,
    /// When the frame was shown, in units of 100 nanoseconds.
    pub time: i64,
}

/// Shrinks a screen to fit the longest side. H.264 needs even numbers.
pub fn video_size((width, height): (u32, u32), max_side: u32) -> (u32, u32) {
    let longest = width.max(height).max(1);
    let fit = |side: u32| {
        let scaled = if longest > max_side {
            (u64::from(side) * u64::from(max_side) / u64::from(longest)) as u32
        } else {
            side
        };
        (scaled & !1).max(2)
    };
    (fit(width), fit(height))
}

/// Whether H.264 data holds a unit of the given type. Type 7 is the stream
/// description that a phone needs before it can show anything.
fn has_unit(data: &[u8], kind: u8) -> bool {
    data.windows(4)
        .any(|bytes| bytes[..3] == [0, 0, 1] && bytes[3] & 0x1f == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_fits_and_stays_even() {
        assert_eq!(video_size((1920, 1080), 1920), (1920, 1080));
        assert_eq!(video_size((3840, 2160), 1920), (1920, 1080));
        assert_eq!(video_size((1440, 2560), 1280), (720, 1280));
        assert_eq!(video_size((1366, 768), 1280), (1280, 718));
        assert_eq!(video_size((801, 601), 1920), (800, 600));
    }

    #[test]
    fn units_are_found() {
        assert!(has_unit(&[0, 0, 0, 1, 0x67, 1], 7));
        assert!(!has_unit(&[0, 0, 0, 1, 0x65, 1], 7));
    }
}
