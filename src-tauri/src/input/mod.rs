//! Turns touches from the phone into mouse input on the screen it shows.

pub mod action;
#[cfg(target_os = "windows")]
mod windows;

use serde::Deserialize;

use crate::display::Display;

#[cfg(target_os = "windows")]
use self::windows as system;

/// A message from the phone. Positions go from 0 to 1 across the screen.
/// `viewer/viewer.js` sends them.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Touch {
    Down {
        x: f64,
        y: f64,
    },
    Move {
        x: f64,
        y: f64,
    },
    Up {
        x: f64,
        y: f64,
    },
    Menu {
        x: f64,
        y: f64,
    },
    /// A two-finger scroll, in wheel units where 120 is one notch.
    Scroll {
        x: f64,
        y: f64,
        dx: f64,
        dy: f64,
    },
}

/// The mouse as the phone controls it. It lets go of the button when dropped, so
/// a lost connection never leaves something held down.
pub struct Pointer {
    pressed: bool,
}

impl Pointer {
    pub fn new() -> Self {
        Self { pressed: false }
    }

    pub fn apply(&mut self, touch: Touch, display: &Display) {
        match touch {
            Touch::Down { x, y } => {
                system::move_to(position(display, x, y));
                self.press();
            }
            Touch::Move { x, y } => system::move_to(position(display, x, y)),
            Touch::Up { x, y } => {
                system::move_to(position(display, x, y));
                self.release();
            }
            Touch::Menu { x, y } => {
                self.release();
                system::move_to(position(display, x, y));
                system::right_click();
            }
            Touch::Scroll { x, y, dx, dy } => {
                system::move_to(position(display, x, y));
                system::scroll(wheel(dx), wheel(dy));
            }
        }
    }

    fn press(&mut self) {
        if !std::mem::replace(&mut self.pressed, true) {
            system::left_button(true);
        }
    }

    pub fn release(&mut self) {
        if std::mem::take(&mut self.pressed) {
            system::left_button(false);
        }
    }
}

impl Default for Pointer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Pointer {
    fn drop(&mut self) {
        self.release();
    }
}

/// The pixel under a touch. It always stays on the shown screen.
fn position(display: &Display, x: f64, y: f64) -> (i32, i32) {
    let along = |start: i32, length: u32, part: f64| {
        let part = if part.is_finite() { part } else { 0.0 };
        let last = f64::from(length.saturating_sub(1));
        start + (part.clamp(0.0, 1.0) * last).round() as i32
    };
    (
        along(display.x, display.width, x),
        along(display.y, display.height, y),
    )
}

/// Limits one message to ten notches. NaN becomes 0.
fn wheel(amount: f64) -> i32 {
    amount.clamp(-1200.0, 1200.0).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display() -> Display {
        Display {
            id: String::new(),
            name: String::new(),
            x: -1920,
            y: 100,
            width: 1920,
            height: 1080,
            primary: false,
            handle: 0,
        }
    }

    #[test]
    fn touches_stay_on_the_shown_screen() {
        assert_eq!(position(&display(), 0.0, 0.0), (-1920, 100));
        assert_eq!(position(&display(), 1.0, 1.0), (-1, 1179));
        assert_eq!(position(&display(), 9.0, -9.0), (-1, 100));
        assert_eq!(position(&display(), f64::NAN, 0.0), (-1920, 100));
    }

    #[test]
    fn the_middle_is_found_on_a_screen_to_the_right() {
        let right = Display {
            x: 1920,
            y: 0,
            ..display()
        };
        assert_eq!(position(&right, 0.5, 0.5), (2880, 540));
    }

    #[test]
    fn scrolling_is_limited() {
        assert_eq!(wheel(1e9), 1200);
        assert_eq!(wheel(f64::NAN), 0);
    }

    #[test]
    fn messages_from_the_phone_are_read() {
        let touch: Touch = serde_json::from_str(r#"{"type":"down","x":0.5,"y":0.25}"#).unwrap();
        assert_eq!(touch, Touch::Down { x: 0.5, y: 0.25 });
        assert!(serde_json::from_str::<Touch>(r#"{"type":"key","code":1}"#).is_err());
    }
}
