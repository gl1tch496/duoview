use serde::Serialize;
use tauri::State;

use crate::{
    error::{AppError, Result},
    state::AppState,
};

/// Keep in sync with `DesktopOs` in `src/types/app.ts`.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DesktopOs {
    Windows,
    MacOs,
    Linux,
}

impl DesktopOs {
    fn current() -> Result<Self> {
        match std::env::consts::OS {
            "windows" => Ok(Self::Windows),
            "macos" => Ok(Self::MacOs),
            "linux" => Ok(Self::Linux),
            other => Err(AppError::UnknownDesktopOs(other)),
        }
    }
}

/// Keep in sync with `AppInfo` in `src/types/app.ts`.
#[derive(Debug, Serialize)]
pub struct AppInfo {
    name: String,
    version: String,
    os: DesktopOs,
}

#[tauri::command]
pub fn get_app_info(state: State<'_, AppState>) -> Result<AppInfo> {
    Ok(AppInfo {
        name: state.name.clone(),
        version: state.version.clone(),
        os: DesktopOs::current()?,
    })
}
