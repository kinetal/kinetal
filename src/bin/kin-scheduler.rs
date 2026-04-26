use anyhow::Result;
use tracing::info;

use kinetal::scheduler::config::SchedulerConfig;
use kinetal::scheduler::scheduler::Scheduler;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();

    let config = SchedulerConfig::load()?;
    info!("Starting Kinetal Scheduler v{}", env!("CARGO_PKG_VERSION"));

    let scheduler = Scheduler::new(config).await?;
    scheduler.run().await?;

    Ok(())
}
