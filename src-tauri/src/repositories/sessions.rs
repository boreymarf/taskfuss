use diesel::prelude::*;
use log::trace;

use crate::db::{DbConn, sessions};
use crate::domain::Session;

#[derive(Queryable, Selectable, Debug, Clone)]
#[diesel(table_name = sessions)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct SessionRow {
    pub id: i32,
    pub started_at_ms: i64,
}

impl TryFrom<SessionRow> for Session {
    type Error = diesel::result::Error;

    fn try_from(row: SessionRow) -> Result<Self, Self::Error> {
        let err = |e: jiff::Error| diesel::result::Error::DeserializationError(Box::new(e));
        Ok(Session {
            id: row.id,
            started_at: jiff::Timestamp::from_millisecond(row.started_at_ms).map_err(err)?,
        })
    }
}

pub struct SessionRepository;

impl SessionRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, conn: &mut DbConn, started_at: jiff::Timestamp) -> QueryResult<i32> {
        diesel::insert_into(sessions::table)
            .values(sessions::started_at_ms.eq(started_at.as_millisecond()))
            .returning(sessions::id)
            .get_result(conn)
            .inspect(|id| trace!("created session {} at {}", id, started_at))
    }

    pub fn get_by_id(&self, conn: &mut DbConn, id: i32) -> QueryResult<Session> {
        let row: SessionRow = sessions::table
            .find(id)
            .first(conn)
            .inspect(|s: &SessionRow| trace!("found session {} at {}", s.id, s.started_at_ms))?;
        row.try_into()
    }

    pub fn get_active_at(
        &self,
        conn: &mut DbConn,
        timestamp: jiff::Timestamp,
    ) -> QueryResult<Option<Session>> {
        let row: Option<SessionRow> = sessions::table
            .filter(sessions::started_at_ms.le(timestamp.as_millisecond()))
            .order(sessions::started_at_ms.desc())
            .first(conn)
            .optional()?;
        row.map(TryInto::try_into).transpose()
    }

    pub fn get_all(&self, conn: &mut DbConn) -> QueryResult<Vec<Session>> {
        sessions::table
            .order(sessions::started_at_ms.desc())
            .load::<SessionRow>(conn)
            .inspect(|rows| trace!("loaded {} sessions", rows.len()))?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }
}

impl Default for SessionRepository {
    fn default() -> Self {
        Self::new()
    }
}
