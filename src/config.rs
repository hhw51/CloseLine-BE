use reqwest::Client;
use sqlx::PgPool;
use std::{env, net::SocketAddr};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub http: Client,
    pub llm_api_key: String,
    pub llm_api_url: String,
    pub llm_model: String,
    pub whatsapp_webhook_url: Option<String>,
}

pub struct AppConfig {
    pub database_url: String,
    pub host: SocketAddr,
    pub llm_api_key: String,
    pub llm_api_url: String,
    pub llm_model: String,
    pub whatsapp_webhook_url: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let database_url = env::var("DATABASE_URL")?;
        let host: SocketAddr = env::var("HOST")
            .unwrap_or_else(|_| "0.0.0.0:8080".into())
            .parse()?;

        let whatsapp_webhook_url = env::var("WHATSAPP_WEBHOOK_URL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Ok(Self {
            database_url,
            host,
            llm_api_key: env::var("LLM_API_KEY").unwrap_or_default(),
            llm_api_url: env::var("LLM_API_URL")
                .unwrap_or_else(|_| "https://api.groq.com/openai/v1/chat/completions".into()),
            llm_model: env::var("LLM_MODEL")
                .unwrap_or_else(|_| "llama-3.3-70b-versatile".into()),
            whatsapp_webhook_url,
        })
    }
}
