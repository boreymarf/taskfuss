//! Commands for working with [Plans](crate::domain::Plan).

use tauri::{AppHandle, Manager};

use crate::domain::{Fields, Plan};
use crate::errors::{AppError, PlanError};
use crate::managed::AppState;

use serde_json::Value;

/// A command that returns the list of plans currently registered.
///
/// # Errors
/// - Any plan error is returned as [`AppError`].
#[tauri::command]
#[specta::specta]
pub fn get_all_plans(app: AppHandle) -> Result<Vec<Plan>, AppError> {
    let app_state = app.state::<AppState>();
    Ok(app_state.plan_registry.get_all())
}

#[tauri::command]
#[specta::specta]
pub fn get_plan_settings_fields(app: AppHandle, plan_id: String) -> Result<Fields, AppError> {
    let app_state = app.state::<AppState>();

    let plan = app_state
        .plan_registry
        .get(&plan_id)
        .ok_or_else(|| PlanError::NotFound {
            plan_id: plan_id.clone(),
        })?;

    let runtime = app_state.plan_manager.create_runtime(&plan)?;
    runtime.get_settings_fields()
}

#[tauri::command]
#[specta::specta]
pub fn validate_settings_form(
    app: AppHandle,
    plan_id: String,
    settings_data: Value,
) -> Result<(), AppError> {
    let app_state = app.state::<AppState>();

    let plan = app_state
        .plan_registry
        .get(&plan_id)
        .ok_or_else(|| PlanError::NotFound {
            plan_id: plan_id.clone(),
        })?;

    let runtime = app_state.plan_manager.create_runtime(&plan)?;

    let settings_fields = runtime.get_settings_fields()?;
    settings_fields.validate(&settings_data)?;

    Ok(())
}