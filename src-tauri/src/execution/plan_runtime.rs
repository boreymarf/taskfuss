use mlua::{Function, Lua, LuaSerdeExt, Table, Value};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use uuid::Uuid;

use super::RunningPlans;
use crate::domain::{Field, Fields, HookName, QuestCreateAction, QuestCreateParams};
use crate::errors::AppError;
use crate::execution::PlanRuntimeError;

pub struct PlanRuntime {
    id: Uuid,
    plan_id: String,
    path: PathBuf,
    lua: Lua,
    module: Table,
    ctx: Table,
    running: Arc<RunningPlans>,
}

impl PlanRuntime {
    pub(crate) fn load(
        id: Uuid,
        plan_id: String,
        path: &Path,
        running: Arc<RunningPlans>,
    ) -> Result<Self, AppError> {
        let lua = Lua::new();
        let module: Table =
            lua.load(path)
                .set_name("main")
                .eval()
                .map_err(|e| PlanRuntimeError::LoadModule {
                    path: path.to_string_lossy().into_owned(),
                    source: e,
                })?;

        let ctx = lua
            .create_table()
            .and_then(|t| {
                t.set("now", jiff::Timestamp::now().as_second())?;
                Ok(t)
            })
            .map_err(|e| PlanRuntimeError::ContextCreate {
                path: path.to_string_lossy().into_owned(),
                source: e,
            })?;

        Ok(Self {
            id,
            plan_id,
            path: path.to_owned(),
            lua,
            module,
            ctx,
            running,
        })
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn plan_id(&self) -> &str {
        &self.plan_id
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn get_settings_fields(&self) -> Result<Fields, AppError> {
        self.invoke_hook(HookName::GetSettingsFields, ())
    }

    pub fn on_quest_create(
        &self,
        params: QuestCreateParams,
    ) -> Result<Vec<QuestCreateAction>, AppError> {
        self.invoke_hook(HookName::OnQuestCreate, params)
    }

    fn invoke_hook<Out, P>(&self, hook: HookName, params: P) -> Result<Out, AppError>
    where
        P: Serialize,
        Out: DeserializeOwned,
    {
        let path_str = self.path.to_string_lossy().into_owned();

        self.ctx
            .set("now", jiff::Timestamp::now().as_second())
            .map_err(|e| PlanRuntimeError::ContextCreate {
                path: path_str.clone(),
                source: e,
            })?;

        let func: Function =
            self.module
                .get(hook.as_str())
                .map_err(|e| PlanRuntimeError::HookResolve {
                    path: path_str.clone(),
                    hook,
                    source: e,
                })?;

        let params_value =
            self.lua
                .to_value(&params)
                .map_err(|e| PlanRuntimeError::HookInvoke {
                    path: path_str.clone(),
                    hook,
                    source: e,
                })?;

        let value = func.call((self.ctx.clone(), params_value)).map_err(|e| {
            PlanRuntimeError::HookInvoke {
                path: path_str.clone(),
                hook,
                source: e,
            }
        })?;

        Ok(self
            .lua
            .from_value(value)
            .map_err(|e| PlanRuntimeError::HookDeserialize {
                path: path_str,
                hook,
                source: e,
            })?)
    }
}

impl Drop for PlanRuntime {
    fn drop(&mut self) {
        self.running.remove(self.id);
    }
}