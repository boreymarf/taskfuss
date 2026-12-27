use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use crate::{domain::Fields, types::NullablePatch};

#[derive(Serialize, Deserialize, Type, Debug, Clone)]
pub struct QuestState {
    pub uuid: Uuid,
    pub quest_uuid: Uuid,
    pub internal: String,
    pub fields: Fields,
    pub starts_at: Option<ZonedDateTime>,
    pub ends_at: Option<ZonedDateTime>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewQuestState {
    pub quest_uuid: Uuid,
    pub internal: String,
    pub fields: Fields,
    pub starts_at: Option<ZonedDateTime>,
    pub ends_at: Option<ZonedDateTime>,
}

#[derive(Serialize, Deserialize, Type, Debug, Clone, Default)]
pub struct QuestStateFilter {
    pub uuid: Option<Uuid>,
    pub quest_uuid: Option<Uuid>,
    pub internal: Option<String>,
    pub starts_at_from: Option<Timestamp>,
    pub starts_at_to: Option<Timestamp>,
    pub ends_at_from: Option<Timestamp>,
    pub ends_at_to: Option<Timestamp>,
    pub created_at_from: Option<Timestamp>,
    pub created_at_to: Option<Timestamp>,
    pub updated_at_from: Option<Timestamp>,
    pub updated_at_to: Option<Timestamp>,
}

#[derive(Serialize, Deserialize, Type, Debug, Clone, Default)]
pub struct UpdateQuestState {
    pub internal: Option<String>,
    pub fields: Option<Fields>,
    pub starts_at: NullablePatch<ZonedDateTime>,
    pub ends_at: NullablePatch<ZonedDateTime>,
}
