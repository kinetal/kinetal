use crate::constants::scheduler;
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Configuration for the kin-scheduler component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerConfig {
    #[serde(default = "default_etcd_endpoints")]
    pub etcd_endpoints: Vec<String>,

    #[serde(default = "default_scheduling_interval_secs")]
    pub scheduling_interval_secs: u64,

    #[serde(default = "default_schedule_timeout_secs")]
    pub schedule_timeout_secs: u64,

    #[serde(default = "default_max_pods_per_node")]
    pub max_pods_per_node: i32,

    #[serde(default = "default_enable_resource_based_scheduling")]
    pub enable_resource_based_scheduling: bool,

    #[serde(default = "default_enable_node_affinity_scheduling")]
    pub enable_node_affinity_scheduling: bool,
}

impl SchedulerConfig {
    pub fn load() -> Result<Self> {
        let settings = config::Config::builder()
            .add_source(config::File::with_name("kin-scheduler").required(false))
            .add_source(config::Environment::with_prefix("KIN_SCHEDULER"))
            .build()?;

        settings
            .try_deserialize()
            .map_err(|e| anyhow::anyhow!("Failed to parse config: {}", e))
    }
}

fn default_etcd_endpoints() -> Vec<String> {
    vec!["http://127.0.0.1:2379".to_string()]
}

fn default_scheduling_interval_secs() -> u64 {
    5
}

fn default_schedule_timeout_secs() -> u64 {
    scheduler::DEFAULT_SCHEDULING_TIMEOUT_SECS
}

fn default_max_pods_per_node() -> i32 {
    scheduler::DEFAULT_MAX_PODS_PER_NODE
}

fn default_enable_resource_based_scheduling() -> bool {
    true
}

fn default_enable_node_affinity_scheduling() -> bool {
    true
}
