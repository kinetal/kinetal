use anyhow::Result;
use tracing::info;

use kinetal::kinlet::config::KinletConfig;
use kinetal::kinlet::kinlet::Kinlet;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();

    let config = KinletConfig::load()?;
    info!("Starting Kinlet v{}", env!("CARGO_PKG_VERSION"));
    info!("Node name: {}", config.node_name);
    info!("API Server: {}", config.api_server_url);

    let mut kinlet = Kinlet::new(config).await?;
    kinlet.run().await?;

    Ok(())
}
