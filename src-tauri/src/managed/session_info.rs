use chrono::{DateTime, Utc};
use diesel::result::QueryResult;
use serde::Serialize;

use crate::db::DbConn;
use crate::repositories::SessionRepository;

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct SessionInfo {
    pub session_id: i32,
    /// Session start time in UTC.
    pub started_at: DateTime<Utc>,
    pub app_version: &'static str,
    pub tauri_version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
    pub family: &'static str,
}

impl SessionInfo {
    pub fn new(repo: &SessionRepository, conn: &mut DbConn) -> QueryResult<Self> {
        let started_at = Utc::now();
        let session_id = repo.create(conn, started_at.naive_utc())?;

        Ok(Self {
            session_id,
            started_at,
            app_version: env!("CARGO_PKG_VERSION"),
            tauri_version: tauri::VERSION,
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            family: std::env::consts::FAMILY,
        })
    }
}
