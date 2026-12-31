//! Tells the page whether its window is in use. The page cannot tell by itself: the
//! browser inside the window keeps saying that it has the focus.

use std::{thread, time::Duration};

use tauri::WebviewWindow;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

const CHECK: Duration = Duration::from_millis(400);
/// Repeats the answer now and then, for a page that has loaded again.
const REPEAT: u32 = 10;

/// Follows the window until it closes. `src/hooks/use-streaks.ts` rests the
/// background while another window is in use.
pub fn follow(window: WebviewWindow) {
    thread::spawn(move || {
        let mut last = None;
        for count in 0_u32.. {
            let Ok(own) = window.hwnd() else {
                return;
            };
            // SAFETY: takes nothing and only reads from the system.
            let away = unsafe { GetForegroundWindow() } != own;
            if last != Some(away) || count % REPEAT == 0 {
                last = Some(away);
                let script =
                    format!("document.documentElement.toggleAttribute('data-away', {away})");
                if window.eval(script).is_err() {
                    return;
                }
            }
            thread::sleep(CHECK);
        }
    });
}
