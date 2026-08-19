// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tokio::main]
async fn main() {
    // If WEB_MODE env var is set, run as a standalone HTTP server
    // (useful for deploying the web build or running in CI).
    if std::env::var("WEB_MODE").is_ok() {
        let port: u16 = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(3000);

        // The web build output is placed in the project root /public by Vite.
        let static_dir = std::env::var("STATIC_DIR")
            .unwrap_or_else(|_| "public".to_string());

        app_lib::run_web_server(port, &static_dir).await;
    } else {
        // Normal Tauri desktop/mobile run
        app_lib::run();
    }
}
