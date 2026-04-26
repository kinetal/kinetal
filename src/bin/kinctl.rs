use anyhow::Result;
use clap::Parser;

use kinetal::kinctl::cli::{Cli, Commands};
use kinetal::kinctl::commands;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let server_url = cli.server.clone();

    match cli.command {
        Commands::Get {
            resource_type,
            name,
            namespace,
            output,
        } => commands::get::run(server_url, resource_type, name, namespace, output).await?,
        Commands::Apply {
            file,
            namespace,
            dry_run,
        } => commands::apply::run(file, namespace, dry_run).await?,
        Commands::Delete {
            resource_type,
            name,
            namespace,
        } => commands::delete::run(server_url, resource_type, name, namespace).await?,
        Commands::Describe {
            resource_type,
            name,
            namespace,
        } => commands::describe::run(server_url, resource_type, name, namespace).await?,
    }

    Ok(())
}
