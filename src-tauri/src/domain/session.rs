use chrono::{NaiveDateTime};
use diesel::prelude::*;

use crate::db::sessions;

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = sessions)]
pub struct Session {
    pub id: i32,
    pub started_at: NaiveDateTime,
}
