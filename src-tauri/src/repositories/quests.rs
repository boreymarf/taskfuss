use diesel::prelude::*;
use log::trace;
use uuid::Uuid;

use crate::db::{DbConn, quests};
use crate::domain::{NewQuest, Quest};
use crate::types::UuidText;

#[derive(Queryable, Selectable, Debug, Clone)]
#[diesel(table_name = quests)]
#[diesel(primary_key(uuid))]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct QuestRow {
    #[diesel(deserialize_as = UuidText)]
    pub uuid: Uuid,
    pub plan_id: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl TryFrom<QuestRow> for Quest {
    type Error = diesel::result::Error;

    fn try_from(row: QuestRow) -> Result<Self, Self::Error> {
        let err = |e: jiff::Error| diesel::result::Error::DeserializationError(Box::new(e));
        Ok(Quest {
            uuid: row.uuid,
            plan_id: row.plan_id,
            created_at: jiff::Timestamp::from_millisecond(row.created_at_ms).map_err(err)?,
            updated_at: jiff::Timestamp::from_millisecond(row.updated_at_ms).map_err(err)?,
        })
    }
}

impl From<Quest> for QuestRow {
    fn from(q: Quest) -> Self {
        QuestRow {
            uuid: q.uuid,
            plan_id: q.plan_id,
            created_at_ms: q.created_at.as_millisecond(),
            updated_at_ms: q.updated_at.as_millisecond(),
        }
    }
}

#[derive(Insertable, Debug, Clone)]
#[diesel(table_name = quests)]
pub struct NewQuestRow {
    #[diesel(serialize_as = UuidText)]
    pub uuid: Uuid,
    pub plan_id: String,
}

pub struct QuestRepository;

impl QuestRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, conn: &mut DbConn, new_quest: NewQuest) -> QueryResult<Quest> {
        let row: QuestRow = diesel::insert_into(quests::table)
            .values(NewQuestRow {
                uuid: Uuid::now_v7(),
                plan_id: new_quest.plan_id,
            })
            .returning(QuestRow::as_returning())
            .get_result(conn)
            .inspect(|row| trace!("inserted quest {}", row.uuid))?;
        row.try_into()
    }

    pub fn get(&self, conn: &mut DbConn, quest_uuid: &str) -> QueryResult<Quest> {
        let row: QuestRow = quests::table
            .find(quest_uuid)
            .first(conn)
            .inspect(|_| trace!("found quest {}", quest_uuid))
            .inspect_err(|e| {
                if matches!(e, diesel::result::Error::NotFound) {
                    trace!("quest {} not found", quest_uuid);
                }
            })?;
        row.try_into()
    }

    pub fn get_all(&self, conn: &mut DbConn) -> QueryResult<Vec<Quest>> {
        quests::table
            .load::<QuestRow>(conn)
            .inspect(|rows| trace!("loaded {} quests", rows.len()))?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }

    pub fn get_by_plan(&self, conn: &mut DbConn, plan_id: &str) -> QueryResult<Vec<Quest>> {
        quests::table
            .filter(quests::plan_id.eq(plan_id))
            .load::<QuestRow>(conn)
            .inspect(|rows| trace!("loaded {} quests for plan {}", rows.len(), plan_id))?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }

    pub fn delete(&self, conn: &mut DbConn, quest_uuid: &str) -> QueryResult<usize> {
        diesel::delete(quests::table.find(quest_uuid))
            .execute(conn)
            .inspect(|&n| trace!("deleted quest {} ({} rows)", quest_uuid, n))
    }
}