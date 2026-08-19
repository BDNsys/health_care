//! Tauri IPC command handlers.
//!
//! Each `#[tauri::command]` function becomes a callable from the frontend via
//! `invoke('cmd_name', { ...args })`. For the web build the same logic is
//! exposed via Axum HTTP handlers in `src/routes/`.

pub mod auth;
