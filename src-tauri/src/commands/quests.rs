use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::errors::AppError;
use crate::managed::AppState;
use crate::orchestrators::QuestOrchestrator;

use serde_json::Value;

#[tauri::command]
#[specta::specta]
pub fn create_quest(app: AppHandle, plan_id: String, settings_data: Value) -> Result<(), AppError> {
    log::info!(
        "create_quest: creating quest for plan_id={}, settings_data={}",
        plan_id,
        settings_data
    );

    let app_state = app.state::<AppState>();

    let orchestrator = QuestOrchestrator::new(app_state.quest_service.clone());

    orchestrator.create_quest(
        app_state.plan_registry.clone(),
        app_state.plan_runtime.clone(),
        plan_id,
        settings_data,
    )?;

    Ok(())
}
