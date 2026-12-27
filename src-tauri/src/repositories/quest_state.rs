use diesel::prelude::*;
use diesel::result::Error::DeserializationError;
use jiff::Timestamp;
use log::trace;
use uuid::Uuid;

use crate::db::{DbConn, quest_states};
use crate::domain::{Fields, NewQuestState, QuestState, QuestStateFilter, UpdateQuestState};
use crate::types::{FieldsText, NullablePatch, TimeZoneText, UuidText};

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

#[derive(AsChangeset, Debug)]
#[diesel(table_name = quest_states)]
struct QuestStateChangeset {
    internal: Option<String>,
    fields: Option<FieldsText>,
    starts_at_ms: Option<Option<i64>>,
    starts_at_tz: Option<Option<String>>,
    ends_at_ms: Option<Option<i64>>,
    ends_at_tz: Option<Option<String>>,
    updated_at_ms: i64,
}

impl From<UpdateQuestState> for QuestStateChangeset {
    fn from(u: UpdateQuestState) -> Self {
        let (starts_at_ms, starts_at_tz) = match u.starts_at {
            NullablePatch::Unchanged => (None, None),
            NullablePatch::Clear => (Some(None), Some(None)),
            NullablePatch::Set(z) => (
                Some(Some(z.timestamp().as_millisecond())),
                Some(Some(z.time_zone().iana_name().unwrap_or("UTC").to_owned())),
            ),
        };
        let (ends_at_ms, ends_at_tz) = match u.ends_at {
            NullablePatch::Unchanged => (None, None),
            NullablePatch::Clear => (Some(None), Some(None)),
            NullablePatch::Set(z) => (
                Some(Some(z.timestamp().as_millisecond())),
                Some(Some(z.time_zone().iana_name().unwrap_or("UTC").to_owned())),
            ),
        };
        Self {
            internal: u.internal,
            fields: u.fields.map(FieldsText),
            starts_at_ms,
            starts_at_tz,
            ends_at_ms,
            ends_at_tz,
            updated_at_ms: Timestamp::now().as_millisecond(),
        }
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

    pub fn get(&self, conn: &mut DbConn, filter: QuestStateFilter) -> QueryResult<QuestState> {
        let row: QuestStateRow = Self::query(filter)
            .first::<QuestStateRow>(conn)
            .inspect(|row| trace!("found quest_state {}", row.uuid))
            .inspect_err(|e| {
                if matches!(e, diesel::result::Error::NotFound) {
                    trace!("quest_state not found");
                }
            })?;
        row.try_into()
    }

    pub fn get_all(
        &self,
        conn: &mut DbConn,
        filter: QuestStateFilter,
    ) -> QueryResult<Vec<QuestState>> {
        Self::query(filter)
            .load::<QuestStateRow>(conn)
            .inspect(|rows| trace!("loaded {} quest_states", rows.len()))?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }

    fn query(
        filter: QuestStateFilter,
    ) -> quest_states::BoxedQuery<'static, diesel::sqlite::Sqlite> {
        let mut q = quest_states::table.into_boxed();
        if let Some(uuid) = filter.uuid {
            q = q.filter(quest_states::uuid.eq(uuid.to_string()));
        }
        if let Some(quest_uuid) = filter.quest_uuid {
            q = q.filter(quest_states::quest_uuid.eq(quest_uuid.to_string()));
        }
        if let Some(internal) = &filter.internal {
            q = q.filter(quest_states::internal.eq(internal.clone()));
        }
        if let Some(ts) = filter.starts_at_from {
            q = q.filter(quest_states::starts_at_ms.ge(ts.as_millisecond()));
        }
        if let Some(ts) = filter.starts_at_to {
            q = q.filter(quest_states::starts_at_ms.le(ts.as_millisecond()));
        }
        if let Some(ts) = filter.ends_at_from {
            q = q.filter(quest_states::ends_at_ms.ge(ts.as_millisecond()));
        }
        if let Some(ts) = filter.ends_at_to {
            q = q.filter(quest_states::ends_at_ms.le(ts.as_millisecond()));
        }
        if let Some(ts) = filter.created_at_from {
            q = q.filter(quest_states::created_at_ms.ge(ts.as_millisecond()));
        }
        if let Some(ts) = filter.created_at_to {
            q = q.filter(quest_states::created_at_ms.le(ts.as_millisecond()));
        }
        if let Some(ts) = filter.updated_at_from {
            q = q.filter(quest_states::updated_at_ms.ge(ts.as_millisecond()));
        }
        if let Some(ts) = filter.updated_at_to {
            q = q.filter(quest_states::updated_at_ms.le(ts.as_millisecond()));
        }
        q
    }

    pub fn update(
        &self,
        conn: &mut DbConn,
        state_uuid: &str,
        update: UpdateQuestState,
    ) -> QueryResult<QuestState> {
        let row: QuestStateRow = diesel::update(quest_states::table.find(state_uuid))
            .set(QuestStateChangeset::from(update))
            .returning(QuestStateRow::as_returning())
            .get_result(conn)
            .inspect(|row| trace!("updated quest_state {}", row.uuid))?;
        row.try_into()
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
