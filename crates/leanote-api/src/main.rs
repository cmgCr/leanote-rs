mod config;
mod error;
mod state;
mod router;
mod handler;
mod middleware;
mod extractor;

use tracing_subscriber::EnvFilter;
use std::net::SocketAddr;

use crate::config::AppConfig;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let config = AppConfig::from_env()?;

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let pool = leanote_db::MongoPool::new().await?;
    leanote_db::migration::Migration::run(&pool).await?;

    let state = state::AppState::new(&pool, &config);
    let app = router::create_router(state, &config);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}