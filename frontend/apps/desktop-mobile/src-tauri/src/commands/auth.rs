//! Tauri IPC commands – Authentication (PKCE flow)
//!
//! These are called from the Vue frontend with:
//!   `invoke('cmd_google_pkce_login', { clientId, redirectUri, codeChallenge, state, verifier })`
//!
//! Tauri desktop/mobile flow:
//!   1. This command opens the system browser with the Google OAuth URL (+ PKCE params).
//!   2. Google redirects to the registered custom URI scheme (deep-link).
//!   3. Tauri intercepts the deep-link, extracts `code`, and POSTs to Django.
//!   4. Returns the Django access_token to the Vue webview.

use crate::{
    db::pool::DbPool,
    repositories::session_repository::SessionRepository,
    services::auth_service,
};
use serde::{Deserialize, Serialize};
use tauri::State;

/// Shared app state injected into every command via Tauri `manage`.
pub struct AppState {
    pub db: DbPool,
}

// ── Response types ────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub user_id: String,
    pub email: String,
    pub display_name: String,
}

// ── Commands ──────────────────────────────────────────────────────────────────

/// Initiate Google PKCE login from desktop/mobile.
///
/// Opens the system browser, waits for the deep-link redirect,
/// then forwards the code + verifier to Django and returns the JWT.
///
/// NOTE: `tauri-plugin-deep-link` and `tauri-plugin-shell` are required.
/// This is a scaffolded command — the deep-link interception wiring must
/// be implemented before this command is fully functional.
#[tauri::command]
pub async fn cmd_google_pkce_login(
    client_id: String,
    redirect_uri: String,
    code_challenge: String,
    state: String,
    verifier: String,
    app_state: tauri::State<'_, AppState>,
) -> Result<AuthResponse, String> {
    // Build Google OAuth URL with PKCE params
    let params = [
        ("client_id", client_id.as_str()),
        ("redirect_uri", redirect_uri.as_str()),
        ("response_type", "code"),
        ("scope", "openid email profile"),
        ("code_challenge", code_challenge.as_str()),
        ("code_challenge_method", "S256"),
        ("state", state.as_str()),
        ("prompt", "select_account"),
    ];
    let query = params
        .iter()
        .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    let auth_url = format!("https://accounts.google.com/o/oauth2/v2/auth?{query}");

    // TODO: Open system browser and wait for deep-link callback
    // Requires: tauri-plugin-shell + tauri-plugin-deep-link
    // Example (once those plugins are added):
    //   tauri::api::shell::open(&app.shell_scope(), &auth_url, None)?;
    //   let code = wait_for_deep_link_code(state).await?;
    let _ = auth_url; // placeholder until deep-link plugin is wired

    Err("Deep-link OAuth not yet wired. Use the web flow for now.".into())
}

/// Exchange a PKCE code + verifier for a Django JWT.
/// Called after the deep-link delivers the code to the Tauri backend.
#[tauri::command]
pub async fn cmd_exchange_pkce_code(
    code: String,
    verifier: String,
    redirect_uri: String,
    app_state: tauri::State<'_, AppState>,
) -> Result<AuthResponse, String> {
    // Forward to Django
    let resp = auth_service::exchange_pkce_code_via_django(&code, &verifier, &redirect_uri)
        .await
        .map_err(|e| e.to_string())?;

    // Store in local SQLite session cache
    let user_id = resp.user.id.to_string();
    let session_repo = SessionRepository::new(app_state.db.clone());
    auth_service::store_local_session(&user_id, &resp.access_token, &session_repo)
        .map_err(|e| e.to_string())?;

    Ok(AuthResponse {
        access_token:  resp.access_token,
        refresh_token: resp.refresh_token,
        user_id,
        email:         resp.user.email,
        display_name:  resp.user.name,
    })
}

/// Validate a token against the local session cache.
#[tauri::command]
pub async fn cmd_validate_session(
    token: String,
    app_state: tauri::State<'_, AppState>,
) -> Result<bool, String> {
    auth_service::validate_local_session(&token, &app_state.db)
        .map_err(|e| e.to_string())
}

/// Logout – revoke local session cache.
#[tauri::command]
pub async fn cmd_logout(
    token: String,
    app_state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    auth_service::revoke_local_session(&token, &app_state.db)
        .map_err(|e| e.to_string())
}
