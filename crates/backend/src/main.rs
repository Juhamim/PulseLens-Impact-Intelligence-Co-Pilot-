use std::net::SocketAddr;

use backend::gemini_llm::GeminiClient;
use backend::storage::LocalMemoryStorage;
use backend::{build_router, AppState};
use tracing::info;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=info,tower_http=info".into()),
        )
        .without_time()
        .init();

    let storage = LocalMemoryStorage::new();
    let gemini = GeminiClient::from_env();
    info!(
        llm_configured = gemini.is_configured(),
        "PulseLens local dev backend initialized (Gemini API + in-memory storage)"
    );

    let allowed_origin = std::env::var("ALLOWED_ORIGIN")
        .unwrap_or_else(|_| "http://127.0.0.1:8081,http://localhost:8081,http://127.0.0.1:8080,http://localhost:8080".to_string());

    let state = AppState { storage, gemini };
    let app = build_router(state, &allowed_origin);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    info!(%addr, "Starting PulseLens local Axum HTTP server");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("axum server failed");
}
