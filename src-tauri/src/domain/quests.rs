use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Type, Debug, Clone, PartialEq)]
pub struct Quest {
    pub uuid: Uuid,
    pub plan_id: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewQuest {
    pub plan_id: String,
}