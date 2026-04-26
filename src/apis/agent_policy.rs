use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::agent_pod::Toleration;
use super::meta::ObjectMeta;

/// AgentPolicy captures reusable scheduling and execution defaults for workflows.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentPolicy {
    pub metadata: ObjectMeta,
    pub spec: AgentPolicySpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentPolicyStatus>,
}

impl AgentPolicy {
    pub fn new(metadata: ObjectMeta, spec: AgentPolicySpec) -> Self {
        Self {
            metadata,
            spec,
            status: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentPolicySpec {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub default_node_selector: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub default_tolerations: Vec<Toleration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_parallelism: Option<i32>,
    #[serde(default = "default_retry_limit")]
    pub retry_limit: i32,
    #[serde(default = "default_retry_backoff_seconds")]
    pub retry_backoff_seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,
    #[serde(default)]
    pub rollback_on_failure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentPolicyStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

fn default_retry_limit() -> i32 {
    3
}

fn default_retry_backoff_seconds() -> u64 {
    10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_defaults_to_disabled() {
        let policy = AgentPolicySpec::default();
        assert!(!policy.rollback_on_failure);
    }
}
