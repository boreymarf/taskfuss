//! Commands that return application state.

use tauri::{AppHandle, Manager};

use crate::managed::{AppState, HookStatsSnapshot};

#[tauri::command]
#[specta::specta]
pub fn get_plan_runtime_stats(app: AppHandle) -> Vec<HookStatsSnapshot> {
    let app_state = app.state::<AppState>();
    let snapshots = app_state.plan_stats.hook_snapshots();

    log::debug!("get_plan_runtime_stats: {:?}", snapshots);

    snapshots
}