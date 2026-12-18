//! The pool, along with all related types and functions.
//!
//! Docs: [https://docs.rs/diesel/latest/diesel/r2d2/index.html](https://docs.rs/diesel/latest/diesel/r2d2/index.html)

use std::fs;
use std::path::{Path, PathBuf};

use diesel::r2d2::{ConnectionManager, Pool, PooledConnection};
use diesel::sqlite::SqliteConnection;

use crate::db::Database;
use crate::db::DbError;

/// Type alias representing a database pool from which connections of type [`DbConn`] are taken.
/// Created via [`create_pool`]. Based exclusively on the Diesel crate's SQLite connection,
/// since other databases are not supported in Tauri.
pub type DbPool = Pool<ConnectionManager<SqliteConnection>>;

/// Type alias representing a database connection.
/// Can be obtained via [`DbPool::get`] or via the wrapper in [`Database::conn()`] as a shorthand.
pub type DbConn = PooledConnection<ConnectionManager<SqliteConnection>>;

/// Target for the database pool: a file on disk or an in-memory database.
///
/// In-memory pools are limited to a single connection, since SQLite gives
/// each connection its own private in-memory database.
pub enum DbTarget {
    /// A file path on disk. The file is created if it does not exist.
    File(PathBuf),
    /// An in-memory database. The pool will be limited to a single connection.
    Memory,
}

/// Creates a pool for the given [`DbTarget`].
///
/// For [`DbTarget::File`], the database file is created automatically if it
/// does not exist. For [`DbTarget::Memory`], the pool is limited to a single
/// connection.
///
/// # Errors
///
/// - Returns [`DbError::CreateDir`] if creating parent directories fails.
/// - Returns [`DbError::NonUtf8Path`] if the path is not valid UTF-8.
/// - Returns [`DbError::PoolOpen`] if opening the pool fails.
pub fn create_pool(target: DbTarget) -> Result<DbPool, DbError> {
    let mut builder = Pool::builder()
        .event_handler(Box::new(super::pool_logger::DbPoolLogger));

    let url = match target {
        DbTarget::File(path) => {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|source| DbError::CreateDir {
                    path: parent.display().to_string(),
                    source,
                })?;
            }

            path.to_str()
                .ok_or_else(|| DbError::NonUtf8Path(path.display().to_string()))?
                .to_owned()
        }
        DbTarget::Memory => {
            builder = builder.max_size(1);
            ":memory:".to_owned()
        }
    };

    let manager = ConnectionManager::<SqliteConnection>::new(url.as_str());

    let pool = builder.build(manager).map_err(|source| DbError::PoolOpen {
        path: url.clone(),
        source,
    })?;

    log::info!("Pool was created for the path {url}");

    Ok(pool)
}
