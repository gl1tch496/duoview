//! Sends mouse and keyboard input to Windows. Windows ignores it for apps that run as
//! administrator, unless Duoview does too.

use std::mem::size_of;

use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::{
    Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
        KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC,
        MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN,
        MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
        MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL, MOUSEINPUT, MapVirtualKeyW, SendInput,
        VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_F1, VK_HOME,
        VK_LEFT, VK_LWIN, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK, VK_MENU,
        VK_NEXT, VK_OEM_MINUS, VK_OEM_PLUS, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SNAPSHOT,
        VK_SPACE, VK_TAB, VK_UP, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
    },
    WindowsAndMessaging::{
        GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN,
    },
};

use super::action::{Held, Media};

pub fn move_to((x, y): (i32, i32)) {
    // SAFETY: these only read numbers from the system.
    let (left, top, width, height) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    };
    send(&[mouse(
        MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
        absolute(x - left, width),
        absolute(y - top, height),
        0,
    )]);
}

pub fn move_by(dx: i32, dy: i32) {
    send(&[mouse(MOUSEEVENTF_MOVE, dx, dy, 0)]);
}

/// Windows spreads 0 to 65536 over all screens. This aims at a pixel's middle.
fn absolute(offset: i32, length: i32) -> i32 {
    let length = i64::from(length.max(1));
    (((i64::from(offset) * 2 + 1) * 65536) / (length * 2)) as i32
}

pub fn left_button(down: bool) {
    let flags = if down {
        MOUSEEVENTF_LEFTDOWN
    } else {
        MOUSEEVENTF_LEFTUP
    };
    send(&[mouse(flags, 0, 0, 0)]);
}

pub fn right_click() {
    send(&[
        mouse(MOUSEEVENTF_RIGHTDOWN, 0, 0, 0),
        mouse(MOUSEEVENTF_RIGHTUP, 0, 0, 0),
    ]);
}

pub fn scroll(dx: i32, dy: i32) {
    if dy != 0 {
        send(&[mouse(MOUSEEVENTF_WHEEL, 0, 0, dy)]);
    }
    if dx != 0 {
        send(&[mouse(MOUSEEVENTF_HWHEEL, 0, 0, dx)]);
    }
}

/// Types characters without depending on the keyboard layout.
pub fn type_text(text: impl Iterator<Item = char>) {
    let mut inputs = Vec::new();
    for character in text {
        match character {
            '\n' => inputs.extend(tap(VK_RETURN)),
            '\t' => inputs.extend(tap(VK_TAB)),
            _ if character.is_control() => {}
            _ => {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    let down = |flags| keyboard(VIRTUAL_KEY(0), *unit, KEYEVENTF_UNICODE | flags);
                    inputs.extend([down(KEYBD_EVENT_FLAGS(0)), down(KEYEVENTF_KEYUP)]);
                }
            }
        }
    }
    send(&inputs);
}

/// Presses a key by its name. Everything goes to Windows in one piece, so a lost
/// connection cannot leave a key held down.
pub fn press_key(name: &str, held: Held, times: u16) {
    let Some(key) = key_code(name) else {
        return;
    };
    let held: Vec<VIRTUAL_KEY> = [
        (held.ctrl, VK_CONTROL),
        (held.alt, VK_MENU),
        (held.shift, VK_SHIFT),
        (held.win, VK_LWIN),
    ]
    .into_iter()
    .filter_map(|(on, key)| on.then_some(key))
    .collect();

    let mut inputs: Vec<INPUT> = held.iter().map(|key| key_event(*key, false)).collect();
    for _ in 0..times {
        inputs.extend(tap(key));
    }
    inputs.extend(held.iter().rev().map(|key| key_event(*key, true)));
    send(&inputs);
}

pub fn press_media(action: Media) {
    send(&tap(match action {
        Media::Play => VK_MEDIA_PLAY_PAUSE,
        Media::Next => VK_MEDIA_NEXT_TRACK,
        Media::Previous => VK_MEDIA_PREV_TRACK,
        Media::Louder => VK_VOLUME_UP,
        Media::Quieter => VK_VOLUME_DOWN,
        Media::Mute => VK_VOLUME_MUTE,
    }));
}

pub fn lock() {
    // SAFETY: takes nothing and only shows the lock screen.
    let _ = unsafe { LockWorkStation() };
}

fn key_code(name: &str) -> Option<VIRTUAL_KEY> {
    // Windows gives letters and digits the codes of their capital characters.
    if let [byte] = name.as_bytes()
        && byte.is_ascii_alphanumeric()
    {
        return Some(VIRTUAL_KEY(byte.to_ascii_uppercase().into()));
    }
    if let Some(number) = name.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=12)
            .contains(&number)
            .then(|| VIRTUAL_KEY(VK_F1.0 + number - 1));
    }
    Some(match name {
        "enter" => VK_RETURN,
        "backspace" => VK_BACK,
        "delete" => VK_DELETE,
        "tab" => VK_TAB,
        "escape" => VK_ESCAPE,
        "space" => VK_SPACE,
        "left" => VK_LEFT,
        "right" => VK_RIGHT,
        "up" => VK_UP,
        "down" => VK_DOWN,
        "home" => VK_HOME,
        "end" => VK_END,
        "pageup" => VK_PRIOR,
        "pagedown" => VK_NEXT,
        "plus" => VK_OEM_PLUS,
        "minus" => VK_OEM_MINUS,
        "printscreen" => VK_SNAPSHOT,
        "win" => VK_LWIN,
        _ => return None,
    })
}

fn tap(key: VIRTUAL_KEY) -> [INPUT; 2] {
    [key_event(key, false), key_event(key, true)]
}

fn key_event(key: VIRTUAL_KEY, up: bool) -> INPUT {
    // These share their scan codes with the number pad, and the flag tells them apart.
    let extended = matches!(
        key,
        VK_LEFT
            | VK_RIGHT
            | VK_UP
            | VK_DOWN
            | VK_HOME
            | VK_END
            | VK_PRIOR
            | VK_NEXT
            | VK_DELETE
            | VK_SNAPSHOT
            | VK_LWIN
            | VK_MEDIA_PLAY_PAUSE
            | VK_MEDIA_NEXT_TRACK
            | VK_MEDIA_PREV_TRACK
            | VK_VOLUME_UP
            | VK_VOLUME_DOWN
            | VK_VOLUME_MUTE
    );
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    // SAFETY: only looks up a number. Some programs need the scan code.
    let scan = unsafe { MapVirtualKeyW(key.0.into(), MAPVK_VK_TO_VSC) } as u16;
    keyboard(key, scan, flags)
}

fn keyboard(key: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, wheel: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                // Windows reads this field as a signed number for the wheel.
                mouseData: wheel as u32,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send(inputs: &[INPUT]) {
    // SAFETY: the slice holds complete INPUT values of the stated size.
    unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
}

#[cfg(test)]
mod tests {
    use super::{VK_F1, VK_LWIN, absolute, key_code};

    #[test]
    fn keys_are_found_by_name() {
        assert_eq!(key_code("c").map(|key| key.0), Some(b'C'.into()));
        assert_eq!(key_code("7").map(|key| key.0), Some(b'7'.into()));
        assert_eq!(key_code("f").map(|key| key.0), Some(b'F'.into()));
        assert_eq!(key_code("f5").map(|key| key.0), Some(VK_F1.0 + 4));
        assert_eq!(key_code("win"), Some(VK_LWIN));
        for unknown in ["", "f0", "f13", "power", "é", "ab"] {
            assert_eq!(key_code(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn absolute_positions_map_back_to_the_same_pixel() {
        for length in [1080, 1920, 2560, 3840, 4480] {
            for pixel in [0, 1, 777, length - 1] {
                assert_eq!(absolute(pixel, length) * length / 65536, pixel);
            }
        }
    }
}
