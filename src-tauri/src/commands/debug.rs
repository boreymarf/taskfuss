//! Commands that exist purely for debugging.
//!
//! Commands here come and go. They are created to check once what data comes back,
//! or to prototype new commands.

use std::error::Error;

use tauri::{AppHandle, Manager, State};
use mlua::LuaSerdeExt;

use crate::domain::QuestCreateAction;
use crate::managed::AppState;

#[tauri::command]
pub fn debug_something(app: AppHandle) -> Result<(), String> {
    log::info!("Clicked the debug something.");

    Ok(())
}
