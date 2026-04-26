use anyhow::Result;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use kinetal::controller::config::ControllerConfig;
use kinetal::controller::manager::ControllerManager;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = ControllerConfig::load()?;
    info!("Starting Kinetal Controller v{}", env!("CARGO_PKG_VERSION"));

    let mut manager = ControllerManager::new(config).await?;
    manager.run().await?;

    Ok(())
}
