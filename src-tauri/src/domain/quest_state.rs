use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use crate::db::quest_states;
use crate::domain::Fields;
use crate::types::{FieldsText, UuidText};

#[derive(Serialize, Deserialize, Type, Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = quest_states)]
#[diesel(primary_key(uuid))]
pub struct QuestState {
    #[diesel(deserialize_as = UuidText)]
    pub uuid: Uuid,
    #[diesel(deserialize_as = UuidText)]
    pub quest_uuid: Uuid,
    pub internal: String,
    #[diesel(deserialize_as = FieldsText)]
    pub fields: Fields,
    pub starts_at: Option<NaiveDateTime>,
    pub ends_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = quest_states)]
pub struct NewQuestState {
    #[diesel(serialize_as = UuidText)]
    pub quest_uuid: Uuid,
    pub internal: String,
    #[diesel(serialize_as = FieldsText)]
    pub fields: Fields,
    pub starts_at: Option<NaiveDateTime>,
    pub ends_at: Option<NaiveDateTime>,
}
