//! Application library crate.
//!
//! Contains all business logic so it can be compiled as a library for:
//!   - `main.rs`            → desktop binary (Tauri)
//!   - Mobile entry point   → `#[tauri::mobile_entry_point]`
//!   - Tests

pub mod commands;
pub mod db;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod services;

use commands::auth::AppState;
use db::pool::init_pool;
use std::sync::Arc;

/// Resolve the SQLite database path.
///
/// In production the DB lives next to the binary; in dev we use the workspace.
fn db_path() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| "dental_pro.sqlite".to_string())
}

/// Entry point shared between desktop and mobile.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Load .env in development
    let _ = dotenvy::dotenv();

    // Initialise database
    let db = init_pool(&db_path()).expect("Failed to open SQLite database");

    let state = AppState { db: db.clone() };

    tauri::Builder::default()
        .plugin(tauri_plugin_os::init())
        .manage(state)
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth::cmd_google_pkce_login,
            commands::auth::cmd_exchange_pkce_code,
            commands::auth::cmd_validate_session,
            commands::auth::cmd_logout,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Start the standalone Axum HTTP server (used in web / CI mode).
///
/// Set `WEB_MODE=1` to start Axum instead of Tauri.
pub async fn run_web_server(port: u16, static_dir: &str) {
    let _ = dotenvy::dotenv();

    let db = init_pool(&db_path()).expect("Failed to open SQLite database");
    let state = Arc::new(AppState { db });

    let router = routes::build_router(state, static_dir);
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    log::info!("Web server listening on http://{addr}");
    axum::serve(listener, router).await.unwrap();
}
