use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use crate::domain::Fields;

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