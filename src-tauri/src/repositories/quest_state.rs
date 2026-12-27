use diesel::prelude::*;
use log::trace;
use uuid::Uuid;

use crate::db::{DbConn, quest_states};
use crate::domain::{NewQuestState, QuestState};
use crate::types::{FieldsText, UuidText};

pub struct QuestStateRepository;

impl QuestStateRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, conn: &mut DbConn, new_state: NewQuestState) -> QueryResult<QuestState> {
        let uuid = Uuid::now_v7();

        diesel::insert_into(quest_states::table)
            .values((
                quest_states::uuid.eq(UuidText(uuid)),
                quest_states::quest_uuid.eq(UuidText(new_state.quest_uuid)),
                quest_states::internal.eq(&new_state.internal),
                quest_states::fields.eq(FieldsText(new_state.fields)),
                quest_states::starts_at.eq(new_state.starts_at),
                quest_states::ends_at.eq(new_state.ends_at),
            ))
            .returning(QuestState::as_returning())
            .get_result(conn)
            .inspect(|state| trace!("inserted quest_state {}", state.uuid))
    }

    pub fn get(&self, conn: &mut DbConn, state_uuid: &str) -> QueryResult<QuestState> {
        quest_states::table
            .find(state_uuid)
            .first(conn)
            .inspect(|_| trace!("found quest_state {}", state_uuid))
            .inspect_err(|e| {
                if matches!(e, diesel::result::Error::NotFound) {
                    trace!("quest_state {} not found", state_uuid);
                }
            })
    }

    pub fn get_all(&self, conn: &mut DbConn) -> QueryResult<Vec<QuestState>> {
        quest_states::table
            .load(conn)
            .inspect(|rows| trace!("loaded {} quest_states", rows.len()))
    }

    pub fn get_by_quest(
        &self,
        conn: &mut DbConn,
        quest_uuid: &str,
    ) -> QueryResult<Vec<QuestState>> {
        quest_states::table
            .filter(quest_states::quest_uuid.eq(quest_uuid))
            .load(conn)
            .inspect(|rows| {
                trace!(
                    "loaded {} quest_states for quest {}",
                    rows.len(),
                    quest_uuid
                )
            })
    }

    pub fn delete(&self, conn: &mut DbConn, state_uuid: &str) -> QueryResult<usize> {
        diesel::delete(quest_states::table.find(state_uuid))
            .execute(conn)
            .inspect(|&n| trace!("deleted quest_state {} ({} rows)", state_uuid, n))
    }
}