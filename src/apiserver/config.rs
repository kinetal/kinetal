use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// API server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiServerConfig {
    #[serde(default = "default_bind_address")]
    pub bind_address: IpAddr,

    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default = "default_etcd_endpoints")]
    pub etcd_endpoints: Vec<String>,

    #[serde(default = "default_etcd_timeout_secs")]
    pub etcd_timeout_secs: u64,

    #[serde(default = "default_shutdown_timeout_secs")]
    pub shutdown_timeout_secs: u64,

    #[serde(default = "default_request_timeout_secs")]
    pub request_timeout_secs: u64,
}

impl ApiServerConfig {
    pub fn load() -> Result<Self> {
        let settings = config::Config::builder()
            .add_source(config::File::with_name("kinetal").required(false))
            .add_source(config::Environment::with_prefix("KIN_APISERVER"))
            .build()?;

        settings
            .try_deserialize()
            .map_err(|e| anyhow::anyhow!("Failed to parse config: {}", e))
    }
}

fn default_bind_address() -> IpAddr {
    "0.0.0.0"
        .parse()
        .unwrap_or_else(|_| IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
}

fn default_port() -> u16 {
    8080
}

fn default_etcd_endpoints() -> Vec<String> {
    vec!["http://127.0.0.1:2379".to_string()]
}

fn default_etcd_timeout_secs() -> u64 {
    5
}

fn default_shutdown_timeout_secs() -> u64 {
    30
}

fn default_request_timeout_secs() -> u64 {
    10
}
