use crate::ari::{RuntimeConfig, RuntimeType};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KinletConfig {
    #[serde(default = "default_node_name")]
    pub node_name: String,

    #[serde(default = "default_bind_address")]
    pub bind_address: IpAddr,

    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default = "default_api_server_url")]
    pub api_server_url: String,

    #[serde(default = "default_etcd_endpoints")]
    pub etcd_endpoints: Vec<String>,

    #[serde(default = "default_heartbeat_interval_secs")]
    pub heartbeat_interval_secs: u64,

    #[serde(default = "default_max_agents")]
    pub max_agents: i32,

    /// Default runtime type to use for agents
    #[serde(default = "default_runtime_type")]
    pub default_runtime_type: RuntimeType,

    /// Runtime configurations (keyed by runtime type)
    #[serde(default)]
    pub runtime_configs: HashMap<String, RuntimeConfig>,

    /// Enable ARI
    #[serde(default = "default_enable_ari")]
    pub enable_ari: bool,
}

impl KinletConfig {
    pub fn load() -> Result<Self> {
        let settings = config::Config::builder()
            .add_source(config::File::with_name("kinlet").required(false))
            .add_source(config::Environment::with_prefix("KINLET"))
            .build()?;

        settings
            .try_deserialize()
            .map_err(|e| anyhow::anyhow!("Failed to parse config: {}", e))
    }
}

fn default_node_name() -> String {
    hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "kin-node".to_string())
}

fn default_bind_address() -> IpAddr {
    "0.0.0.0".parse().unwrap()
}

fn default_port() -> u16 {
    10500
}

fn default_api_server_url() -> String {
    "http://127.0.0.1:8080".to_string()
}

fn default_etcd_endpoints() -> Vec<String> {
    vec!["http://127.0.0.1:2379".to_string()]
}

fn default_heartbeat_interval_secs() -> u64 {
    10
}

fn default_max_agents() -> i32 {
    110
}

fn default_runtime_type() -> RuntimeType {
    RuntimeType::ClaudeCode
}

fn default_enable_ari() -> bool {
    true
}
