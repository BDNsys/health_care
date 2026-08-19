//! Axum HTTP router – web mode (WEB_MODE=1).
//!
//! Responsibilities:
//!   1. Serve the built Vue SPA from `/public` (SPA fallback to index.html).
//!   2. Reverse-proxy all `/api/*` requests to Django Ninja backend.
//!      Django handles auth, PKCE exchange, and all business logic.
//!
//! Route map:
//!   /api/*   → reverse proxy → Django Ninja (default: http://127.0.0.1:8000)
//!   /health  → Rust health check (does not proxy)
//!   /*       → serve /public (index.html fallback for Vue Router)
//!
//! This design means the browser only talks to one origin (the Rust server),
//! which avoids CORS issues in production while keeping Django behind the scenes.

use crate::commands::auth::AppState;
use axum::{
    body::Body,
    extract::{Request, State},
    http::{StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, services::ServeDir, trace::TraceLayer};

// ── Shared state for Axum ────────────────────────────────────────────────────

pub type SharedState = Arc<AppState>;

// ── Health check ─────────────────────────────────────────────────────────────

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({"status": "ok", "service": "dental-pro-rust-gateway"}))
}

// ── Django reverse proxy ──────────────────────────────────────────────────────

/// Forward every `/api/*` request to the Django Ninja backend, preserving
/// method, headers, and body. This is a simple streaming proxy.
async fn proxy_to_django(
    State(django_url): State<String>,
    req: Request<Body>,
) -> impl IntoResponse {
    let http = reqwest::Client::new();

    // Reconstruct the full Django URL
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("");
    let target_url = format!("{}{}", django_url, path_and_query);

    // Build upstream request
    let method = reqwest::Method::from_bytes(req.method().as_str().as_bytes())
        .unwrap_or(reqwest::Method::GET);

    let mut upstream = http.request(method, &target_url);

    // Forward headers (skip Host so reqwest sets the correct one)
    for (name, value) in req.headers().iter() {
        if name.as_str().to_lowercase() != "host" {
            if let Ok(v) = value.to_str() {
                upstream = upstream.header(name.as_str(), v);
            }
        }
    }

    // Stream the body
    let body_bytes = axum::body::to_bytes(req.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    upstream = upstream.body(body_bytes.to_vec());

    match upstream.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);

            let mut builder = axum::response::Response::builder().status(status);

            for (name, value) in resp.headers().iter() {
                if let Ok(v) = value.to_str() {
                    builder = builder.header(name.as_str(), v);
                }
            }

            let body = resp.bytes().await.unwrap_or_default();
            builder
                .body(Body::from(body))
                .unwrap_or_else(|_| StatusCode::BAD_GATEWAY.into_response())
        }
        Err(e) => {
            log::error!("Django proxy error: {e}");
            (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({"error": "Django backend unavailable", "detail": e.to_string()})),
            )
                .into_response()
        }
    }
}

// ── Router builder ────────────────────────────────────────────────────────────

/// Build the full Axum router.
///
/// - `static_dir`: path to Vite build output (the `/public` folder at project root).
/// - `django_url`: base URL of the Django backend, e.g. `http://127.0.0.1:8000`.
pub fn build_router(state: SharedState, static_dir: &str) -> Router {
    let django_url = std::env::var("DJANGO_API_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());

    // Rust-only routes
    let rust_api = Router::new()
        .route("/health", get(health));

    // Django proxy: all /api/* requests forwarded upstream
    let django_proxy = Router::new()
        .route("/{*path}", axum::routing::any(proxy_to_django))
        .route("/", axum::routing::any(proxy_to_django))
        .with_state(django_url);

    Router::new()
        // /health → Rust
        .nest("/health", rust_api)
        // /api/* → Django Ninja proxy
        .nest("/api", django_proxy)
        // Everything else → Vue SPA static files
        .fallback_service(
            ServeDir::new(static_dir).fallback(
                axum::routing::get_service(
                    tower_http::services::ServeFile::new(format!("{static_dir}/index.html")),
                ),
            ),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}
