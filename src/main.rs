mod config;
mod error;
mod models;
mod routes;
mod services;
mod ws;

use axum::{
    http::{header, Method},
    Router,
};
use config::{AppConfig, AppState};
use reqwest::Client;
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "closeline_api=info,axum=info".into()),
        )
        .init();

    let cfg = AppConfig::from_env()?;

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&cfg.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?;
    info!("Database migrations applied");

    let state = AppState {
        db,
        http: Client::new(),
        llm_api_key: cfg.llm_api_key,
        llm_api_url: cfg.llm_api_url,
        llm_model: cfg.llm_model,
        whatsapp_webhook_url: cfg.whatsapp_webhook_url,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    let app = Router::new()
        .merge(routes::router())
        .merge(ws::router())
        .layer(cors)
        .with_state(state);

    info!("CloseLine API listening on http://{}", cfg.host);
    let listener = tokio::net::TcpListener::bind(cfg.host).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
