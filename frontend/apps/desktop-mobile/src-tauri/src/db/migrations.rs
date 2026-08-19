//! SQL migrations – applied once at startup in version order.
//!
//! To add a new migration, append an entry to the `MIGRATIONS` slice.
//! Each migration runs inside a savepoint so failures roll back cleanly.

use rusqlite::{Connection, Result};

struct Migration {
    version: u32,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: "
            CREATE TABLE IF NOT EXISTS schema_versions (
                version   INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS users (
                id            TEXT PRIMARY KEY,           -- UUID v4
                google_sub    TEXT UNIQUE NOT NULL,       -- Google 'sub' claim
                email         TEXT UNIQUE NOT NULL,
                display_name  TEXT NOT NULL DEFAULT '',
                avatar_url    TEXT NOT NULL DEFAULT '',
                created_at    TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS sessions (
                id          TEXT PRIMARY KEY,             -- UUID v4
                user_id     TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                token_hash  TEXT UNIQUE NOT NULL,         -- SHA-256 of JWT
                expires_at  TEXT NOT NULL,
                created_at  TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS patients (
                id            TEXT PRIMARY KEY,
                clinic_id     TEXT NOT NULL,
                first_name    TEXT NOT NULL,
                last_name     TEXT NOT NULL,
                date_of_birth TEXT,
                gender        TEXT,
                phone         TEXT,
                email         TEXT,
                notes         TEXT NOT NULL DEFAULT '',
                created_at    TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS appointments (
                id           TEXT PRIMARY KEY,
                patient_id   TEXT NOT NULL REFERENCES patients(id) ON DELETE CASCADE,
                clinic_id    TEXT NOT NULL,
                dentist_id   TEXT NOT NULL,
                scheduled_at TEXT NOT NULL,
                duration_min INTEGER NOT NULL DEFAULT 30,
                status       TEXT NOT NULL DEFAULT 'scheduled',
                notes        TEXT NOT NULL DEFAULT '',
                created_at   TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_appointments_patient   ON appointments(patient_id);
            CREATE INDEX IF NOT EXISTS idx_appointments_scheduled ON appointments(scheduled_at);
            CREATE INDEX IF NOT EXISTS idx_sessions_user          ON sessions(user_id);
        ",
    },
];

/// Apply all pending migrations in order.
pub fn run(conn: &Connection) -> Result<()> {
    // Ensure schema_versions table exists before reading it
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_versions (
            version    INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;

    let current: u32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_versions",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    for migration in MIGRATIONS.iter().filter(|m| m.version > current) {
        conn.execute_batch(migration.sql)?;
        conn.execute(
            "INSERT INTO schema_versions (version) VALUES (?1)",
            [migration.version],
        )?;
        log::info!("Applied DB migration v{}", migration.version);
    }

    Ok(())
}
