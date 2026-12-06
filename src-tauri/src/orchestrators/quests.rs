use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use crate::{
    domain::{Field, Plan, validate_form},
    errors::{AppError, PlanError},
    managed::{PlanRegistry, PlanRuntime},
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
        plan_registry: Arc<PlanRegistry>,
        plan_runtime: Arc<PlanRuntime>,
        plan_id: String,
        settings_data: Value,
    ) -> Result<(), AppError> {
        log::info!(
            "create_quest: plan_id={}, settings_data={}",
            plan_id,
            settings_data
        );

        let plan: Plan = plan_registry
            .get(&plan_id)
            .ok_or_else(|| PlanError::NotFound {
                plan_id: plan_id.clone(),
            })?;

        let _ = (&self.quest_service, plan, plan_runtime, Path::new(&plan_id));

        Ok(())
    }
}