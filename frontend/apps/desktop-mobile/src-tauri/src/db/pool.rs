//! Database connection pool and initialization.
//!
//! Uses a `Mutex<Connection>` wrapped in `Arc` so it can be shared across
//! Tauri's async command handlers and the optional Axum HTTP router.

use rusqlite::{Connection, Result as RusqliteResult};
use std::sync::{Arc, Mutex};

/// Thread-safe SQLite connection handle shared app-wide via Tauri state.
pub type DbPool = Arc<Mutex<Connection>>;

/// Open (or create) the application database file and run all migrations.
pub fn init_pool(db_path: &str) -> RusqliteResult<DbPool> {
    let conn = Connection::open(db_path)?;

    // Enable WAL mode for better concurrency
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;

    // Run schema migrations
    crate::db::migrations::run(&conn)?;

    Ok(Arc::new(Mutex::new(conn)))
}
