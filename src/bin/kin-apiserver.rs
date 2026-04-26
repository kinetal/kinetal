use anyhow::Result;
use std::net::SocketAddr;
use tracing::info;

use kinetal::apiserver::api::routes::create_router;
use kinetal::apiserver::config::ApiServerConfig;
use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // Load configuration
    let config = ApiServerConfig::load()?;

    info!("Starting Kinetal API Server v{}", env!("CARGO_PKG_VERSION"));
    info!("Bind address: {}:{}", config.bind_address, config.port);
    info!("etcd endpoints: {:?}", config.etcd_endpoints);

    // Create router
    let app = create_router().await?;

    // Build server with CORS
    let app = app.layer(
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any),
    );

    let addr = SocketAddr::new(config.bind_address, config.port);
    let listener = tokio::net::TcpListener::bind(addr).await?;

    info!("API server listening on {}", addr);

    // Graceful shutdown handler
    let shutdown_signal = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install CTRL+C handler");
        info!("Received shutdown signal");
    };

    // Start server
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal)
        .await?;

    info!("API server shut down gracefully");
    Ok(())
}
