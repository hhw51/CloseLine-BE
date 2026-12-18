pub mod sessions;

use axum::{http::StatusCode, response::IntoResponse, routing::{get, post}, Json, Router};
use serde_json::json;

use crate::config::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/sessions", post(sessions::create_session))
        .route("/sessions/{id}/end", post(sessions::end_session))
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "status": "ok" })))
}
