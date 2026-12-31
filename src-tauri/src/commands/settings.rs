use tauri::State;

use crate::{error::Result, settings::Settings, state::AppState};

#[tauri::command]
pub fn update_settings(state: State<'_, AppState>, settings: Settings) -> Result<()> {
    state.update_settings(settings)
}
