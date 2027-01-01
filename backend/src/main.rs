use std::net::SocketAddr;

use axum::Router;
use brandmeld_api::{
    config::AppConfig,
    http::{health::health_routes, signals::protected_signal_routes},
    state::AppState,
};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let config = AppConfig::from_env()?;
    let state = AppState::from_config(&config).await?;
    let app = Router::new()
        .merge(health_routes())
        .merge(protected_signal_routes(state))
        .layer(TraceLayer::new_for_http());

    let address = SocketAddr::from((config.host, config.port));
    let listener = TcpListener::bind(address).await?;
    tracing::info!(%address, "BrandMeld Rust API listening");

    axum::serve(listener, app).await?;
    Ok(())
}
