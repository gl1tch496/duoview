//! Duoview desktop backend.
//!
//! `docs/architecture.md` describes what each module owns.

#[cfg(not(target_os = "windows"))]
compile_error!("Duoview only runs on Windows for now. See docs/platform-support.md.");

pub mod capture;
pub mod commands;
pub mod devices;
pub mod display;
pub mod encode;
pub mod error;
pub mod focus;
pub mod input;
pub mod settings;
pub mod state;
pub mod stream;

use tauri::Manager;

use crate::state::AppState;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let settings_file = app.path().app_config_dir()?.join("settings.json");
            app.manage(AppState::new(app.package_info(), settings_file));
            if let Some(window) = app.get_webview_window("main") {
                focus::follow(window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::connection::watch_status,
            commands::connection::start_pairing,
            commands::connection::answer_phone,
            commands::connection::disconnect,
            commands::display::list_displays,
            commands::settings::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Duoview");
}
