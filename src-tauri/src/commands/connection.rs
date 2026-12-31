use tauri::{AppHandle, State, ipc::Channel};

use crate::{
    devices::pairing,
    state::{AppState, Update},
};

#[tauri::command]
pub fn watch_status(state: State<'_, AppState>, channel: Channel<Update>) {
    state.watch(channel);
}

/// Shows a new code. This ends any connection that is open.
#[tauri::command]
pub fn start_pairing(app: AppHandle, state: State<'_, AppState>) {
    state.start(|generation| tauri::async_runtime::spawn(pairing::run(app.clone(), generation)));
}

/// Answers the phone that is waiting for approval.
#[tauri::command]
pub fn answer_phone(state: State<'_, AppState>, allow: bool) {
    state.answer(allow);
}

/// Cancels pairing or ends the connection.
#[tauri::command]
pub fn disconnect(state: State<'_, AppState>) {
    state.stop();
}
