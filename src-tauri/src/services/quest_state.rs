use std::sync::Arc;

use diesel::result::{DatabaseErrorKind, Error as DieselError};
use uuid::Uuid;

use crate::db::DbConn;
use crate::domain::{NewQuestState, QuestState, QuestStateFilter, UpdateQuestState};
use crate::errors::{AppError, QuestError};
use crate::repositories::QuestStateRepository;

pub struct QuestStateService {
    quest_state_repo: Arc<QuestStateRepository>,
}

impl QuestStateService {
    pub fn new(quest_state_repo: Arc<QuestStateRepository>) -> Self {
        Self { quest_state_repo }
    }

    pub fn create(
        &self,
        conn: &mut DbConn,
        new_state: NewQuestState,
    ) -> Result<QuestState, AppError> {
        let quest_uuid = new_state.quest_uuid;
        self.quest_state_repo
            .create(conn, new_state)
            .map_err(|e| match e {
                DieselError::DatabaseError(DatabaseErrorKind::ForeignKeyViolation, _) => {
                    QuestError::NotFound {
                        quest_uuid: quest_uuid.to_string(),
                    }
                    .into()
                }
                other => AppError::from(other),
            })
    }

    pub fn get(&self, conn: &mut DbConn, state_uuid: Uuid) -> Result<QuestState, AppError> {
        self.quest_state_repo
            .get(
                conn,
                QuestStateFilter {
                    uuid: Some(state_uuid),
                    ..Default::default()
                },
            )
            .map_err(AppError::from)
    }

    pub fn get_all(&self, conn: &mut DbConn) -> Result<Vec<QuestState>, AppError> {
        self.quest_state_repo
            .get_all(conn, QuestStateFilter::default())
            .map_err(AppError::from)
    }

    pub fn get_by_quest(
        &self,
        conn: &mut DbConn,
        quest_uuid: Uuid,
    ) -> Result<Vec<QuestState>, AppError> {
        self.quest_state_repo
            .get_all(
                conn,
                QuestStateFilter {
                    quest_uuid: Some(quest_uuid),
                    ..Default::default()
                },
            )
            .map_err(AppError::from)
    }

    pub fn update(
        &self,
        conn: &mut DbConn,
        state_uuid: &str,
        update: UpdateQuestState,
    ) -> Result<QuestState, AppError> {
        self.quest_state_repo
            .update(conn, state_uuid, update)
            .map_err(AppError::from)
    }

    pub fn delete(&self, conn: &mut DbConn, state_uuid: &str) -> Result<usize, AppError> {
        self.quest_state_repo
            .delete(conn, state_uuid)
            .map_err(AppError::from)
    }
}