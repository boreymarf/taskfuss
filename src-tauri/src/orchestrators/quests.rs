use serde_json::Value;
use std::sync::Arc;

use crate::db::DbConn;
use crate::domain::{
    CreateQuestStateActionData, Fields, NewQuest, NewQuestState, Plan, Quest, QuestCreateAction, QuestCreateParams,
};
use crate::errors::AppError;
use crate::execution::{PlanRuntime, PlanRuntimeManager};
use crate::services::{QuestService, QuestStateService};

pub struct QuestOrchestrator {
    quest_service: Arc<QuestService>,
    quest_state_service: Arc<QuestStateService>,
    plan_runtime_manager: Arc<PlanRuntimeManager>,
}

impl QuestOrchestrator {
    pub fn new(
        quest_service: Arc<QuestService>,
        quest_state_service: Arc<QuestStateService>,
        plan_runtime_manager: Arc<PlanRuntimeManager>,
    ) -> Self {
        Self {
            quest_service,
            quest_state_service,
            plan_runtime_manager,
        }
    }

    pub fn create_quest(
        &self,
        conn: &mut DbConn,
        plan: &Plan,
        settings_data: Value,
    ) -> Result<Quest, AppError> {
        log::info!(
            "create_quest: plan_id={}, settings_data={}",
            plan.id,
            settings_data
        );

        let runtime = self.plan_runtime_manager.create_runtime(&plan)?;

        // TODO: Луа должен проверить самостоятельно ещё

        let params = QuestCreateParams {};
        let actions = runtime.on_quest_create(params)?;

        let quest = self.quest_service.create(
            conn,
            NewQuest {
                plan_id: plan.id.clone(),
            },
        )?;

        // Reuse it later
        for action in actions {
            match action {
                QuestCreateAction::CreateQuestState(data) => {
                    let new_state = NewQuestState {
                        quest_uuid: quest.uuid,
                        internal: serde_json::to_string(&data.internal).map_err(AppError::from)?, // TODO: Хз, не нравится тут парсить Value
                        starts_at: data.starts_at,
                        ends_at: data.ends_at,
                        fields: data.fields,
                    };

                    self.quest_state_service.create(conn, new_state)?;
                }
            }
        }

        Ok(quest)
    }
}
