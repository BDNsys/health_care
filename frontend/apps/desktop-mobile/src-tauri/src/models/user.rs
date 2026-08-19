//! User domain model.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub google_sub: String,
    pub email: String,
    pub display_name: String,
    pub avatar_url: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Input for creating / upserting a user from a Google token.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserInput {
    pub google_sub: String,
    pub email: String,
    pub display_name: String,
    pub avatar_url: String,
}
