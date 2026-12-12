use tauri::{AppHandle, Manager};

use crate::{domain::HookStatsSnapshot, managed::AppState};

#[tauri::command]
#[specta::specta]
pub fn get_plan_runtime_stats(app: AppHandle) -> Vec<HookStatsSnapshot> {
    let app_state = app.state::<AppState>();
    app_state.plan_runtime.snapshot_stats()
}
