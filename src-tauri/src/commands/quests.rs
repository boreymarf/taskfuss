//! Commands for working with Quests.

use std::path::Path;

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::errors::{AppError, PlanError};
use crate::managed::AppState;

#[tauri::command]
#[specta::specta]
pub fn create_quest(app: AppHandle, plan_id: String, settings_data: Value) -> Result<(), AppError> {
    log::info!(
        "create_quest: plan_id={}, settings_data={}",
        plan_id,
        settings_data
    );

    let app_state = app.state::<AppState>();

    let plan = app_state
        .plan_registry
        .get(&plan_id)
        .ok_or_else(|| PlanError::NotFound {
            plan_id: plan_id.clone(),
        })?;

    let entry_path = Path::new(&plan.path).join(&plan.entry);
    let plan_runtime_manager = app_state.plan_manager.clone();

    app_state
        .quest_orchestrator
        .create_quest(&plan, settings_data)?;

    Ok(())
}
