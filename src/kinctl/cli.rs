use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "kinctl")]
#[command(about = "Kinetal CLI - Command line tool for Kinetal Agent Orchestration", long_about = None)]
pub struct Cli {
    /// API server address
    #[arg(long, default_value = "http://127.0.0.1:8080")]
    pub server: String,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Get one or many resources
    Get {
        /// Resource type (agentpod, agentdeployment, node, namespace)
        resource_type: String,

        /// Resource name (optional for list)
        name: Option<String>,

        /// Namespace
        #[arg(short, long, default_value = "default")]
        namespace: String,

        /// Output format
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Apply a configuration to a resource
    Apply {
        /// Path to the configuration file
        #[arg(short, long)]
        file: String,

        /// Namespace
        #[arg(short, long, default_value = "default")]
        namespace: String,

        /// Dry run
        #[arg(long)]
        dry_run: bool,
    },

    /// Delete resources
    Delete {
        /// Resource type
        resource_type: String,

        /// Resource name
        name: String,

        /// Namespace
        #[arg(short, long, default_value = "default")]
        namespace: String,
    },

    /// Describe resources
    Describe {
        /// Resource type
        resource_type: String,

        /// Resource name
        name: String,

        /// Namespace
        #[arg(short, long, default_value = "default")]
        namespace: String,
    },
}
