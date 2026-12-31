//! What the phone can do besides touching the picture: a trackpad, a keyboard,
//! media keys and locking the computer.

use serde::Deserialize;

use super::{Pointer, system};
use crate::settings::Settings;

/// The most characters taken from one message.
const MAX_TEXT: usize = 2000;
/// The most times one message can repeat a key.
const MAX_TIMES: u16 = 200;

/// A message from the phone. `viewer/controls.js` sends them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Action {
    /// Moves the mouse from where it is, in pixels.
    Nudge {
        dx: f64,
        dy: f64,
    },
    /// Scrolls where the mouse is, in wheel units where 120 is one notch.
    Wheel {
        dx: f64,
        dy: f64,
    },
    /// Holds the left button down, to drag.
    Press,
    Release,
    Click {
        button: Button,
    },
    /// Types text as it is, in any language.
    Text {
        text: String,
    },
    /// Presses a key, together with others that are held for it.
    Key {
        key: String,
        #[serde(default)]
        ctrl: bool,
        #[serde(default)]
        alt: bool,
        #[serde(default)]
        shift: bool,
        #[serde(default)]
        win: bool,
        #[serde(default = "once")]
        times: u16,
    },
    Media {
        action: Media,
    },
    Lock,
}

fn once() -> u16 {
    1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Media {
    Play,
    Next,
    Previous,
    Louder,
    Quieter,
    Mute,
}

/// The keys held while another one is pressed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Held {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Action {
    /// Whether the user lets the phone do this.
    pub fn allowed(&self, settings: &Settings) -> bool {
        match self {
            Self::Nudge { .. }
            | Self::Wheel { .. }
            | Self::Press
            | Self::Release
            | Self::Click { .. } => settings.touch_control,
            Self::Text { .. } | Self::Key { .. } => settings.keyboard_control,
            Self::Media { .. } => settings.media_control,
            Self::Lock => settings.lock_control,
        }
    }
}

impl Pointer {
    /// Does what the phone asks. The caller checks `Action::allowed` first.
    pub fn act(&mut self, action: Action) {
        match action {
            Action::Nudge { dx, dy } => system::move_by(pixels(dx), pixels(dy)),
            Action::Wheel { dx, dy } => system::scroll(super::wheel(dx), super::wheel(dy)),
            Action::Press => self.press(),
            Action::Release => self.release(),
            Action::Click {
                button: Button::Left,
            } => {
                self.press();
                self.release();
            }
            Action::Click {
                button: Button::Right,
            } => system::right_click(),
            Action::Text { text } => system::type_text(text.chars().take(MAX_TEXT)),
            Action::Key {
                key,
                ctrl,
                alt,
                shift,
                win,
                times,
            } => {
                let held = Held {
                    ctrl,
                    alt,
                    shift,
                    win,
                };
                system::press_key(&key, held, times.min(MAX_TIMES));
            }
            Action::Media { action } => system::press_media(action),
            Action::Lock => system::lock(),
        }
    }
}

/// Limits one message to a sensible distance. NaN becomes 0.
fn pixels(distance: f64) -> i32 {
    distance.clamp(-4000.0, 4000.0).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: &str) -> Action {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn messages_from_the_phone_are_read() {
        assert_eq!(
            read(r#"{"type":"key","key":"c","ctrl":true}"#),
            Action::Key {
                key: "c".into(),
                ctrl: true,
                alt: false,
                shift: false,
                win: false,
                times: 1,
            }
        );
        assert_eq!(
            read(r#"{"type":"media","action":"louder"}"#),
            Action::Media {
                action: Media::Louder
            }
        );
        assert_eq!(read(r#"{"type":"lock"}"#), Action::Lock);
        assert!(serde_json::from_str::<Action>(r#"{"type":"run","text":"a"}"#).is_err());
    }

    #[test]
    fn each_permission_only_opens_its_own_actions() {
        let none = Settings {
            touch_control: false,
            keyboard_control: false,
            media_control: false,
            lock_control: false,
            ..Settings::default()
        };
        let all = [
            r#"{"type":"nudge","dx":1,"dy":1}"#,
            r#"{"type":"wheel","dx":1,"dy":1}"#,
            r#"{"type":"press"}"#,
            r#"{"type":"release"}"#,
            r#"{"type":"click","button":"left"}"#,
            r#"{"type":"text","text":"a"}"#,
            r#"{"type":"key","key":"a"}"#,
            r#"{"type":"media","action":"play"}"#,
            r#"{"type":"lock"}"#,
        ];
        let count = |settings: &Settings| {
            all.iter()
                .filter(|json| read(json).allowed(settings))
                .count()
        };
        assert_eq!(count(&none), 0);
        let with = |change: fn(&mut Settings)| {
            let mut settings = none.clone();
            change(&mut settings);
            count(&settings)
        };
        assert_eq!(with(|s| s.touch_control = true), 5);
        assert_eq!(with(|s| s.keyboard_control = true), 2);
        assert_eq!(with(|s| s.media_control = true), 1);
        assert_eq!(with(|s| s.lock_control = true), 1);
    }

    #[test]
    fn distances_are_limited() {
        assert_eq!(pixels(1e12), 4000);
        assert_eq!(pixels(f64::NAN), 0);
    }
}
