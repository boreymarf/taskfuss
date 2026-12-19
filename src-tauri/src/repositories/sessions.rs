use crate::domain::Session;
use diesel::prelude::*;
use log::trace;

use crate::db::{DbConn, sessions};

pub struct SessionRepository;

impl SessionRepository {
    pub fn new() -> Self {
        Self
    }

    /// INSERT + возврат id (AUTOINCREMENT).
    pub fn create(&self, conn: &mut DbConn, started_at: i64) -> QueryResult<i32> {
        diesel::insert_into(sessions::table)
            .values(sessions::started_at.eq(started_at))
            .returning(sessions::id)
            .get_result(conn)
            .inspect(|id| trace!("created session {} at {}", id, started_at))
    }

    /// Получить сессию по id. NotFound → diesel::result::Error::NotFound.
    pub fn get_by_id(&self, conn: &mut DbConn, id: i32) -> QueryResult<Session> {
        sessions::table
            .find(id)
            .first(conn)
            .inspect(|s: &Session| trace!("found session {} at {}", s.id, s.started_at))
    }

    /// Какая сессия была активна в момент `timestamp_millis`?
    /// Активна = started_at <= T и до следующей сессии.
    /// Возвращает последнюю сессию, стартовавшую до T (или ровно в T).
    pub fn get_active_at(
        &self,
        conn: &mut DbConn,
        timestamp_millis: i64,
    ) -> QueryResult<Option<Session>> {
        sessions::table
            .filter(sessions::started_at.le(timestamp_millis))
            .order(sessions::started_at.desc())
            .first(conn)
            .optional()
    }

    /// Все сессии, свежие сверху.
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
