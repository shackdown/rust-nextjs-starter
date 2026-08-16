use axum::{Json, Router, routing::get};
use starter_core::HealthStatus;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let app = Router::new().route("/health", get(health));
    let listener = TcpListener::bind("127.0.0.1:3001").await?;

    tracing::info!("API listening on http://127.0.0.1:3001");
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> Json<HealthStatus> {
    Json(HealthStatus::default())
}
