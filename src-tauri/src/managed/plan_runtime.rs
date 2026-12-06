use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use mlua::{Function, Lua, LuaSerdeExt, Table, Value};
use serde::Serialize;

use crate::domain::{Field, HookName, QuestCreateAction, QuestCreateParams};
use crate::errors::{AppError, PlanRuntimeError};


// TODO: Write docs
// TODO: Also Hookstats don't work

pub struct PlanRuntime {
    stats: HashMap<HookName, HookStats>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct HookStatsSnapshot {
    pub hook: HookName,
    pub calls: u64,
    pub errors: u64,
    pub total_duration_ns: u64,
}

#[derive(Default)]
pub struct HookStats {
    calls: AtomicU64,
    errors: AtomicU64,
    total_duration_ns: AtomicU64,
}

impl HookStats {
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::Relaxed)
    }
    pub fn errors(&self) -> u64 {
        self.errors.load(Ordering::Relaxed)
    }
    pub fn total_duration_ns(&self) -> u64 {
        self.total_duration_ns.load(Ordering::Relaxed)
    }
}

impl PlanRuntime {
    pub fn new() -> Self {
        let stats = HookName::ALL
            .iter()
            .copied()
            .map(|h| (h, HookStats::default()))
            .collect();

        Self { stats }
    }

    pub fn hook_stats(&self, hook: HookName) -> Option<&HookStats> {
        self.stats.get(&hook)
    }

    pub fn all_hook_stats(&self) -> &HashMap<HookName, HookStats> {
        &self.stats
    }

    pub fn snapshot_stats(&self) -> Vec<HookStatsSnapshot> {
        self.stats
            .iter()
            .map(|(hook, s)| HookStatsSnapshot {
                hook: *hook,
                calls: s.calls(),
                errors: s.errors(),
                total_duration_ns: s.total_duration_ns(),
            })
            .collect()
    }

    pub fn create_lua_vm(&self) -> Lua {
        Lua::new()
    }

    pub fn load_module(&self, lua: &Lua, path: &Path) -> Result<Table, AppError> {
        let module: Table =
            lua.load(path)
                .set_name("main")
                .eval()
                .map_err(|e| PlanRuntimeError::LoadModule {
                    path: path.to_string_lossy().into_owned(),
                    source: e,
                })?;

        Ok(module)
    }

    pub fn create_context(&self, lua: &Lua, path: &Path) -> Result<Table, AppError> {
        let err = |e| PlanRuntimeError::ContextCreate {
            path: path.to_string_lossy().into_owned(),
            source: e,
        };

        let ctx = lua.create_table().map_err(err)?;
        ctx.set("now", chrono::Utc::now().timestamp())
            .map_err(err)?;

        Ok(ctx)
    }

    pub fn get_settings_fields(
        &self,
        lua: &Lua,
        module: &Table,
        path: &Path,
        ctx: Table,
    ) -> Result<Vec<Field>, AppError> {
        self.instrument(HookName::GetSettingsFields, || {
            let hook = HookName::GetSettingsFields;
            let path_str = path.to_string_lossy().into_owned();

            let get_fields: Function =
                module
                    .get(hook.as_str())
                    .map_err(|e| PlanRuntimeError::HookResolve {
                        path: path_str.clone(),
                        hook,
                        source: e,
                    })?;

            let result_value: Value =
                get_fields
                    .call(ctx)
                    .map_err(|e| PlanRuntimeError::HookInvoke {
                        path: path_str.clone(),
                        hook,
                        source: e,
                    })?;

            let fields: Vec<Field> =
                lua.from_value(result_value)
                    .map_err(|e| PlanRuntimeError::HookDeserialize {
                        path: path_str,
                        hook,
                        source: e,
                    })?;

            Ok(fields)
        })
    }

    pub fn on_quest_create(
        &self,
        lua: &Lua,
        module: &Table,
        path: &Path,
        ctx: Table,
        params: QuestCreateParams,
    ) -> Result<Vec<QuestCreateAction>, AppError> {
        self.instrument(HookName::OnQuestCreate, || {
            let hook = HookName::OnQuestCreate;
            let path_str = path.to_string_lossy().into_owned();

            let params_value: Value =
                lua.to_value(&params)
                    .map_err(|e| PlanRuntimeError::HookInvoke {
                        path: path_str.clone(),
                        hook,
                        source: e,
                    })?;

            let on_create: Function =
                module
                    .get(hook.as_str())
                    .map_err(|e| PlanRuntimeError::HookResolve {
                        path: path_str.clone(),
                        hook,
                        source: e,
                    })?;

            let result_value: Value =
                on_create
                    .call((ctx, params_value))
                    .map_err(|e| PlanRuntimeError::HookInvoke {
                        path: path_str.clone(),
                        hook,
                        source: e,
                    })?;

            let actions: Vec<QuestCreateAction> =
                lua.from_value(result_value)
                    .map_err(|e| PlanRuntimeError::HookDeserialize {
                        path: path_str,
                        hook,
                        source: e,
                    })?;

            Ok(actions)
        })
    }

    fn instrument<T, F>(&self, hook: HookName, f: F) -> Result<T, AppError>
    where
        F: FnOnce() -> Result<T, AppError>,
    {
        let start = Instant::now();
        let result = f();

        if let Some(stats) = self.stats.get(&hook) {
            stats.calls.fetch_add(1, Ordering::Relaxed);
            stats
                .total_duration_ns
                .fetch_add(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
            if result.is_err() {
                stats.errors.fetch_add(1, Ordering::Relaxed);
            }
        }

        result
    }
}

impl Default for PlanRuntime {
    fn default() -> Self {
        Self::new()
    }
}
