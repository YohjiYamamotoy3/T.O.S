mod api;
mod config;
mod integrator;
mod orbital;
mod tle;

use axum::{
    extract::Extension,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

use crate::api::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "orbital_simulator=info".into()),
        )
        .init();

    tracing::info!("starting backend...");

    let state = Arc::new(AppState {
        satellites: Arc::new(RwLock::new(Vec::new())),
        sim_running: Arc::new(RwLock::new(false)),
    });

    let app = Router::new()
        .route("/api/health", get(api::health))
        .route("/api/satellites", get(api::get_satellites))
        .route("/api/satellites", post(api::add_satellite))
        .route("/api/tle/fetch", post(api::fetch_tle))
        .route("/api/sim/start", post(api::start_sim))
        .route("/api/sim/stop", post(api::stop_sim))
        .route("/ws", get(api::ws_handler))
        .layer(Extension(state))
        .layer(CorsLayer::permissive());

    let addr: std::net::SocketAddr = config::SERVER_ADDR.parse()?;
    tracing::info!("listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

