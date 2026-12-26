use std::sync::Arc;

use serde_json::Value;

use crate::{
    domain::{Plan, QuestCreateParams},
    errors::AppError,
    execution::{PlanRuntime, PlanRuntimeManager},
    services::QuestService,
};

pub struct QuestOrchestrator {
    quest_service: Arc<QuestService>,
    plan_runtime_manager: Arc<PlanRuntimeManager>,
}

impl QuestOrchestrator {
    pub fn new(
        quest_service: Arc<QuestService>,
        plan_runtime_manager: Arc<PlanRuntimeManager>,
    ) -> Self {
        Self {
            quest_service,
            plan_runtime_manager,
        }
    }

    pub fn create_quest(&self, plan: &Plan, settings_data: Value) -> Result<(), AppError> {
        log::info!(
            "create_quest: plan_id={}, settings_data={}",
            plan.id,
            settings_data
        );

        let runtime = self.plan_runtime_manager.create_runtime(&plan)?;

        // TODO: Луа должен проверить самостоятельно ещё

        let params = QuestCreateParams {};
        let actions = runtime.on_quest_create(params)?;


        // Вызвать хуки

        let _ = (&self.quest_service, settings_data);

        Ok(())
    }
}
