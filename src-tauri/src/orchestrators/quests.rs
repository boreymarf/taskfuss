use std::sync::Arc;

use serde_json::Value;

use crate::{
    domain::Plan,
    errors::AppError,
    execution::PlanRuntime,
    services::QuestService,
};

pub struct QuestOrchestrator {
    quest_service: Arc<QuestService>,
}

impl QuestOrchestrator {
    pub fn new(quest_service: Arc<QuestService>) -> Self {
        Self { quest_service }
    }

    pub fn create_quest(
        &self,
        plan: &Plan,
        runtime: Arc<PlanRuntime>,
        settings_data: Value,
    ) -> Result<(), AppError> {
        log::info!(
            "create_quest: plan_id={}, settings_data={}",
            plan.id,
            settings_data
        );

        let _ = (&self.quest_service, runtime, settings_data);

        Ok(())
    }
}