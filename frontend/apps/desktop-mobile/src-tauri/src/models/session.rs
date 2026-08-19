//! Session domain model.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub token_hash: String,
    pub expires_at: String,
}

/// Result of token validation.
pub enum SessionStatus {
    Valid(Session),
    Invalid,
}
