use chrono::NaiveDateTime;
use diesel::prelude::*;
use log::trace;

use crate::db::{DbConn, sessions};
use crate::domain::Session;

pub struct SessionRepository;

impl SessionRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, conn: &mut DbConn, started_at: NaiveDateTime) -> QueryResult<i32> {
        diesel::insert_into(sessions::table)
            .values(sessions::started_at.eq(started_at))
            .returning(sessions::id)
            .get_result(conn)
            .inspect(|id| trace!("created session {} at {}", id, started_at))
    }

    pub fn get_by_id(&self, conn: &mut DbConn, id: i32) -> QueryResult<Session> {
        sessions::table
            .find(id)
            .first(conn)
            .inspect(|s: &Session| trace!("found session {} at {}", s.id, s.started_at))
    }

    pub fn get_active_at(
        &self,
        conn: &mut DbConn,
        timestamp: NaiveDateTime,
    ) -> QueryResult<Option<Session>> {
        sessions::table
            .filter(sessions::started_at.le(timestamp))
            .order(sessions::started_at.desc())
            .first(conn)
            .optional()
    }

    pub fn get_all(&self, conn: &mut DbConn) -> QueryResult<Vec<Session>> {
        sessions::table
            .order(sessions::started_at.desc())
            .load(conn)
    }
}

impl Default for SessionRepository {
    fn default() -> Self {
        Self::new()
    }
}
