use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControllerConfig {
    #[serde(default = "default_etcd_endpoints")]
    pub etcd_endpoints: Vec<String>,

    #[serde(default = "default_reconcile_interval_secs")]
    pub reconcile_interval_secs: u64,

    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

impl ControllerConfig {
    pub fn load() -> Result<Self> {
        let settings = config::Config::builder()
            .add_source(config::File::with_name("kin-controller").required(false))
            .add_source(config::Environment::with_prefix("KIN_CONTROLLER"))
            .build()?;

        settings
            .try_deserialize()
            .map_err(|e| anyhow::anyhow!("Failed to parse config: {}", e))
    }
}

fn default_etcd_endpoints() -> Vec<String> {
    vec!["http://127.0.0.1:2379".to_string()]
}

fn default_reconcile_interval_secs() -> u64 {
    10
}

fn default_concurrency() -> usize {
    10
}
