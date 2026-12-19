//! The database module.
//!
//! [`Database`] is stored in [`AppState`](crate::managed::AppState) but lives here
//! rather than in [`managed`](crate::managed), since [db](crate::db) is self-contained.

use diesel::Connection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

use crate::db::{DbConn, DbError, DbPool};
use crate::managed::AppState;

const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

/// State struct stored in [`AppState`] and serves as the interface for working with the database.
/// Holds the database pool.
///
/// Typically wrapped in [`Arc`](std::sync::Arc) and stored in
/// [`AppState`](crate::managed::AppState).
#[derive(Clone)]
pub struct Database {
    pool: DbPool,
}

impl Database {
    /// Creates a new `Database` from a `DbPool`.
    /// The `DbPool` is created separately via the [`create_pool`](crate::db::create_pool) function.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// Takes a connection from the pool.
    ///
    /// Blocks if the pool is exhausted, until a connection becomes available
    /// or the pool's connection timeout elapses.
    pub fn conn(&self) -> Result<DbConn, DbError> {
        Ok(self.pool.get()?)
    }

    /// Runs all available Diesel migrations.
    /// Returns [`DbError::Migration`] on any error.
    pub fn run_migrations(&self) -> Result<(), DbError> {
        let mut conn = self.conn()?;
        conn.run_pending_migrations(MIGRATIONS)
            .map_err(DbError::Migration)?;
        Ok(())
    }

    /// Creates a connection `conn` and runs function `F` within a transaction.
    ///
    /// # Type parameters
    ///
    /// - `T`: the success value returned by `F` and passed through unchanged.
    /// - `E`: the error type of both the closure `F` and the function itself. Must
    ///   implement `From<DbError>` (connection acquisition) and
    ///   `From<diesel::result::Error>` (the transaction itself, including rollback).
    ///   Both bounds are required simultaneously.
    /// - `F`: the closure executed inside the transaction. Receives a mutable
    ///   reference to the connection and returns `Result<T, E>`. If it returns `Err`,
    ///   the transaction is rolled back.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use crate::db::{Database, DbError};
    /// # fn example(db: &Database) -> Result<(), DbError> {
    /// db.transaction(|conn| {
    ///     // perform operations with `conn`
    ///     Ok(())
    /// })?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn transaction<T, E, F>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut DbConn) -> Result<T, E>,
        E: From<DbError> + From<diesel::result::Error>,
    {
        let mut conn = self.conn()?;
        conn.transaction(f)
    }
}
