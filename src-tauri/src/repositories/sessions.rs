use diesel::prelude::*;
use log::trace;

use crate::db::{DbConn, sessions};

pub struct SessionRepository;

impl SessionRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, conn: &mut DbConn, started_at: i64) -> QueryResult<i32> {
        diesel::insert_into(sessions::table)
            .values(sessions::started_at.eq(started_at))
            .returning(sessions::id)
            .get_result(conn)
            .inspect(|id| trace!("created session {} at {}", id, started_at))
    }
}