use diesel::prelude::*;

use crate::db::sessions;

#[derive(Queryable, Selectable, Clone, Debug)]
#[diesel(table_name = sessions)]
pub struct Session {
    pub id: i32,
    pub started_at: i64,
}
