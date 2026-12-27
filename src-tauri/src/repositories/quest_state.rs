use diesel::prelude::*;
use diesel::result::Error::DeserializationError;
use jiff::Timestamp;
use log::trace;
use uuid::Uuid;

use crate::db::{DbConn, quest_states};
use crate::domain::{Fields, NewQuestState, QuestState};
use crate::types::{FieldsText, TimeZoneText, UuidText};

#[derive(Queryable, Selectable, Debug, Clone)]
#[diesel(table_name = quest_states)]
#[diesel(primary_key(uuid))]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct QuestStateRow {
    #[diesel(deserialize_as = UuidText)]
    pub uuid: Uuid,
    #[diesel(deserialize_as = UuidText)]
    pub quest_uuid: Uuid,
    pub internal: String,
    #[diesel(deserialize_as = FieldsText)]
    pub fields: Fields,
    pub starts_at_ms: Option<i64>,
    pub starts_at_tz: Option<TimeZoneText>,
    pub ends_at_ms: Option<i64>,
    pub ends_at_tz: Option<TimeZoneText>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Insertable, Debug, Clone)]
#[diesel(table_name = quest_states)]
pub struct NewQuestStateRow {
    #[diesel(serialize_as = UuidText)]
    pub uuid: Uuid,
    #[diesel(serialize_as = UuidText)]
    pub quest_uuid: Uuid,
    pub internal: String,
    pub fields: FieldsText,
    pub starts_at_ms: Option<i64>,
    pub starts_at_tz: Option<String>,
    pub ends_at_ms: Option<i64>,
    pub ends_at_tz: Option<String>,
}

impl From<NewQuestState> for NewQuestStateRow {
    fn from(n: NewQuestState) -> Self {
        let (starts_at_ms, starts_at_tz) = match &n.starts_at {
            Some(z) => (
                Some(z.timestamp().as_millisecond()),
                Some(z.time_zone().iana_name().unwrap_or("UTC").to_owned()),
            ),
            None => (None, None),
        };
        let (ends_at_ms, ends_at_tz) = match &n.ends_at {
            Some(z) => (
                Some(z.timestamp().as_millisecond()),
                Some(z.time_zone().iana_name().unwrap_or("UTC").to_owned()),
            ),
            None => (None, None),
        };
        Self {
            uuid: Uuid::now_v7(),
            quest_uuid: n.quest_uuid,
            internal: n.internal,
            fields: FieldsText(n.fields),
            starts_at_ms,
            starts_at_tz,
            ends_at_ms,
            ends_at_tz,
        }
    }
}

impl TryFrom<QuestStateRow> for QuestState {
    type Error = diesel::result::Error;

    fn try_from(row: QuestStateRow) -> Result<Self, Self::Error> {
        let err = |e: jiff::Error| DeserializationError(Box::new(e));
        let starts_at = match (row.starts_at_ms, row.starts_at_tz) {
            (Some(ms), Some(tz)) => Some(
                Timestamp::from_millisecond(ms)
                    .map_err(err)?
                    .to_zoned_datetime(tz.0),
            ),
            _ => None,
        };
        let ends_at = match (row.ends_at_ms, row.ends_at_tz) {
            (Some(ms), Some(tz)) => Some(
                Timestamp::from_millisecond(ms)
                    .map_err(err)?
                    .to_zoned_datetime(tz.0),
            ),
            _ => None,
        };
        Ok(QuestState {
            uuid: row.uuid,
            quest_uuid: row.quest_uuid,
            internal: row.internal,
            fields: row.fields,
            starts_at,
            ends_at,
            created_at: Timestamp::from_millisecond(row.created_at_ms).map_err(err)?,
            updated_at: Timestamp::from_millisecond(row.updated_at_ms).map_err(err)?,
        })
    }
}

pub struct QuestStateRepository;

impl QuestStateRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, conn: &mut DbConn, new_state: NewQuestState) -> QueryResult<QuestState> {
        let row: QuestStateRow = diesel::insert_into(quest_states::table)
            .values(NewQuestStateRow::from(new_state))
            .returning(QuestStateRow::as_returning())
            .get_result(conn)
            .inspect(|row| trace!("inserted quest_state {}", row.uuid))?;
        row.try_into()
    }

    pub fn get(&self, conn: &mut DbConn, state_uuid: &str) -> QueryResult<QuestState> {
        let row: QuestStateRow = quest_states::table
            .find(state_uuid)
            .first(conn)
            .inspect(|_| trace!("found quest_state {}", state_uuid))
            .inspect_err(|e| {
                if matches!(e, diesel::result::Error::NotFound) {
                    trace!("quest_state {} not found", state_uuid);
                }
            })?;
        row.try_into()
    }

    pub fn get_all(&self, conn: &mut DbConn) -> QueryResult<Vec<QuestState>> {
        quest_states::table
            .load::<QuestStateRow>(conn)
            .inspect(|rows| trace!("loaded {} quest_states", rows.len()))?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }

    pub fn get_by_quest(
        &self,
        conn: &mut DbConn,
        quest_uuid: &str,
    ) -> QueryResult<Vec<QuestState>> {
        quest_states::table
            .filter(quest_states::quest_uuid.eq(quest_uuid))
            .load::<QuestStateRow>(conn)
            .inspect(|rows| {
                trace!(
                    "loaded {} quest_states for quest {}",
                    rows.len(),
                    quest_uuid
                )
            })?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }

    pub fn delete(&self, conn: &mut DbConn, state_uuid: &str) -> QueryResult<usize> {
        diesel::delete(quest_states::table.find(state_uuid))
            .execute(conn)
            .inspect(|&n| trace!("deleted quest_state {} ({} rows)", state_uuid, n))
    }
}

impl Default for QuestStateRepository {
    fn default() -> Self {
        Self::new()
    }
}