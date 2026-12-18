//! Base database errors.
//!
//! Kept separate because the [db] module is self-contained.

use thiserror::Error;

#[derive(specta::Type, Debug, Error, serde::Serialize)]
pub enum DbError {
    #[error("invalid UTF-8 in DB path: {0}")]
    NonUtf8Path(String),

    #[error("failed to create DB directory at {path}: {source}")]
    CreateDir {
        path: String,
        #[serde(skip)]
        #[source]
        #[specta(skip)]
        source: std::io::Error,
    },

    #[error("failed to create a pool at {path}: {source}")]
    PoolOpen {
        path: String,
        #[serde(skip)]
        #[source]
        #[specta(skip)]
        source: diesel::r2d2::PoolError,
    },

    #[error("failed to get connection from pool: {0}")]
    PoolConn(
        #[from]
        #[serde(skip)]
        #[specta(skip)]
        diesel::r2d2::PoolError,
    ),

    #[error("failed to run migrations: {0}")]
    Migration(
        #[serde(skip)]
        #[source]
        #[specta(skip)]
        Box<dyn std::error::Error + Send + Sync>,
    ),

    #[error("database error: {0}")]
    Diesel(
        #[from]
        #[serde(skip)]
        #[specta(skip)]
        diesel::result::Error,
    ),
}
