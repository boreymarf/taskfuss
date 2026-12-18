//! Tauri commands exposed to the frontend.
//!
//! Learn more about Tauri commands at [https://tauri.app/develop/calling-rust/](https://tauri.app/develop/calling-rust/)
//!
//! This is the topmost layer and delegates to methods from the [orchestrators] module.
//! A command must pass only the data the orchestrator actually needs. Passing the entire
//! application state ([`AppState`](crate::managed::AppState)) is forbidden, since doing so makes orchestrators untestable outside of Tauri.
//! Extract all required data beforehand.
//!
//! Frontend handlers are generated via the [specta] crate, which takes care of most of
//! the heavy lifting. See: [https://github.com/specta-rs/tauri-specta](https://github.com/specta-rs/tauri-specta)

pub(crate) mod debug;
pub(crate) mod managed;
pub(crate) mod plans;
pub(crate) mod quests;
