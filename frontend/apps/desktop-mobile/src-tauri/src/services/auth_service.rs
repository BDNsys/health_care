//! Auth service – proxies auth requests to the Django Ninja backend.
//!
//! In the PKCE flow, **all Google OAuth logic lives in Django**.
//! Rust / Tauri is responsible for:
//!   - Storing the Django-issued JWT in the local session DB
//!   - Validating tokens by forwarding to Django (or decoding locally)
//!   - Managing local SQLite user cache for offline use

use crate::{
    db::pool::DbPool, models::user::User, repositories::session_repository::SessionRepository,
};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

/// Response from Django `/api/user/auth/google/pkce`
#[derive(Debug, Deserialize)]
pub struct DjangoAuthResponse {
    pub success: bool,
    pub access_token: String,
    pub refresh_token: String,
    pub user: DjangoUser,
}

#[derive(Debug, Deserialize)]
pub struct DjangoUser {
    pub id: serde_json::Value, // UUID from Django
    pub email: String,
    pub name: String,
}

// ── Django API URL ─────────────────────────────────────────────────────────────

fn django_api_url() -> String {
    std::env::var("DJANGO_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8000/api/user".to_string())
}

// ── PKCE exchange (Tauri IPC path) ────────────────────────────────────────────
//
// In the desktop/mobile build, Tauri receives the code + verifier from the
// system browser deep-link and forwards them to Django.

pub async fn exchange_pkce_code_via_django(
    code: &str,
    code_verifier: &str,
    redirect_uri: &str,
) -> Result<DjangoAuthResponse> {
    let http = reqwest::Client::new();
    let url = format!("{}/auth/google/pkce", django_api_url());

    #[derive(Serialize)]
    struct Payload<'a> {
        code: &'a str,
        code_verifier: &'a str,
        redirect_uri: &'a str,
    }

    let resp = http
        .post(&url)
        .json(&Payload {
            code,
            code_verifier,
            redirect_uri,
        })
        .send()
        .await?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Django auth failed: {body}"));
    }

    let data: DjangoAuthResponse = resp.json().await?;
    Ok(data)
}

// ── Session management ────────────────────────────────────────────────────────
//
// After Django issues a JWT, Rust stores a reference in the local SQLite DB
// so it can answer "is this token still valid?" quickly (offline use).

/// Store a Django-issued token in the local SQLite session table.
pub fn store_local_session(
    user_id: &str,
    access_token: &str,
    session_repo: &SessionRepository,
) -> Result<String> {
    // Expiry: mirror Django's 15-min access token TTL
    let expires_at = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::minutes(15))
        .map(|dt| dt.format("%Y-%m-%dT%H:%M:%S").to_string())
        .unwrap_or_default();

    let hash = simple_hash(access_token);
    session_repo.create(user_id, &hash, &expires_at)?;
    Ok(access_token.to_string())
}

/// Check whether a token hash has a live entry in the local session DB.
/// Falls back to `true` if the token was never stored locally (e.g., web mode
/// where sessions are managed entirely by Django).
pub fn validate_local_session(token: &str, db: &DbPool) -> Result<bool> {
    let hash = simple_hash(token);
    let session_repo = SessionRepository::new(db.clone());
    Ok(session_repo.find_valid(&hash)?.is_some())
}

/// Revoke the local session entry (logout).
pub fn revoke_local_session(token: &str, db: &DbPool) -> Result<()> {
    // We only know the token hash, not the user_id directly.
    // Look up the session to get user_id, then revoke all.
    let hash = simple_hash(token);
    let session_repo = SessionRepository::new(db.clone());
    if let Some(session) = session_repo.find_valid(&hash)? {
        session_repo.revoke_all_for_user(&session.user_id)?;
    }
    Ok(())
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Fast non-cryptographic hash for local DB lookups.
/// NOTE: Replace with `sha2::Sha256` for production hardening.
fn simple_hash(input: &str) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    input.hash(&mut h);
    format!("{:016x}", h.finish())
}
