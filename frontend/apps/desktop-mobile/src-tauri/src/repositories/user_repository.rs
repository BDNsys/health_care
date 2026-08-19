//! Repository: Users
//!
//! All database access for the `users` table is centralised here.
//! Every function receives a `MutexGuard<Connection>` so the caller owns
//! the lock for the entire operation.

use crate::db::pool::DbPool;
use crate::models::user::{CreateUserInput, User};
use anyhow::{Context, Result};

pub struct UserRepository {
    pool: DbPool,
}

impl UserRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// Find a user by their Google `sub` claim.
    pub fn find_by_google_sub(&self, sub: &str) -> Result<Option<User>> {
        let conn = self.pool.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, google_sub, email, display_name, avatar_url, created_at, updated_at
                 FROM users WHERE google_sub = ?1 LIMIT 1",
            )
            .context("prepare find_by_google_sub")?;

        let mut rows = stmt.query([sub])?;
        if let Some(row) = rows.next()? {
            Ok(Some(User {
                id: row.get(0)?,
                google_sub: row.get(1)?,
                email: row.get(2)?,
                display_name: row.get(3)?,
                avatar_url: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// Find a user by internal UUID.
    pub fn find_by_id(&self, id: &str) -> Result<Option<User>> {
        let conn = self.pool.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, google_sub, email, display_name, avatar_url, created_at, updated_at
             FROM users WHERE id = ?1 LIMIT 1",
        )?;
        let mut rows = stmt.query([id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(User {
                id: row.get(0)?,
                google_sub: row.get(1)?,
                email: row.get(2)?,
                display_name: row.get(3)?,
                avatar_url: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// Insert a new user (upsert on google_sub conflict).
    pub fn upsert(&self, input: &CreateUserInput) -> Result<User> {
        let conn = self.pool.lock().unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO users (id, google_sub, email, display_name, avatar_url)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(google_sub) DO UPDATE SET
               email        = excluded.email,
               display_name = excluded.display_name,
               avatar_url   = excluded.avatar_url,
               updated_at   = datetime('now')",
            rusqlite::params![
                &id,
                &input.google_sub,
                &input.email,
                &input.display_name,
                &input.avatar_url,
            ],
        )?;

        // Re-fetch to get the canonical row (handles conflict branch too)
        drop(conn);
        self.find_by_google_sub(&input.google_sub)?
            .context("user not found after upsert")
    }
}
