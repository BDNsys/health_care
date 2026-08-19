//! Repository: Sessions
//!
//! Manages creation and validation of short-lived session tokens (JWT).

use crate::db::pool::DbPool;
use crate::models::session::{Session, SessionStatus};
use anyhow::{Context, Result};
use uuid::Uuid;

pub struct SessionRepository {
    pool: DbPool,
}

impl SessionRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// Persist a new session for the given user.
    pub fn create(&self, user_id: &str, token_hash: &str, expires_at: &str) -> Result<Session> {
        let conn = self.pool.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO sessions (id, user_id, token_hash, expires_at)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![&id, user_id, token_hash, expires_at],
        )?;
        Ok(Session {
            id,
            user_id: user_id.to_string(),
            token_hash: token_hash.to_string(),
            expires_at: expires_at.to_string(),
        })
    }

    /// Look up a session by its token hash. Returns `None` if expired or not found.
    pub fn find_valid(&self, token_hash: &str) -> Result<Option<Session>> {
        let conn = self.pool.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, user_id, token_hash, expires_at FROM sessions
             WHERE token_hash = ?1 AND expires_at > datetime('now') LIMIT 1",
        )?;
        let mut rows = stmt.query([token_hash])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Session {
                id: row.get(0)?,
                user_id: row.get(1)?,
                token_hash: row.get(2)?,
                expires_at: row.get(3)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// Revoke (delete) all sessions for a user – used on logout.
    pub fn revoke_all_for_user(&self, user_id: &str) -> Result<usize> {
        let conn = self.pool.lock().unwrap();
        let count = conn.execute(
            "DELETE FROM sessions WHERE user_id = ?1",
            [user_id],
        )?;
        Ok(count)
    }

    /// Check if a token hash corresponds to a valid session.
    pub fn validate_token_hash(&self, token_hash: &str) -> Result<SessionStatus> {
        match self.find_valid(token_hash)? {
            Some(s) => Ok(SessionStatus::Valid(s)),
            None => Ok(SessionStatus::Invalid),
        }
    }
}
