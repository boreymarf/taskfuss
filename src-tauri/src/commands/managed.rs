//! Commands that return application state.

use tauri::{AppHandle, Manager};

use crate::errors::AppError;
use crate::managed::{AppState, SessionInfo};

#[tauri::command]
#[specta::specta]
pub fn get_session_info(app: AppHandle) -> SessionInfo {
    let state = app.state::<AppState>();
    (*state.session_info).clone()
}
