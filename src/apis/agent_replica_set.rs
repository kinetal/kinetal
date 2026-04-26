use super::agent_deployment::AgentPodTemplateSpec;
use super::meta::{LabelSelector, ObjectMeta};
use serde::{Deserialize, Serialize};

/// AgentReplicaSet maintains a stable set of replica AgentPods
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentReplicaSet {
    pub metadata: ObjectMeta,
    pub spec: AgentReplicaSetSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentReplicaSetStatus>,
}

impl AgentReplicaSet {
    pub fn new(metadata: ObjectMeta, spec: AgentReplicaSetSpec) -> Self {
        Self {
            metadata,
            spec,
            status: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentReplicaSetSpec {
    /// Number of desired pods
    pub replicas: i32,

    /// Minimum ready seconds
    #[serde(default)]
    pub min_ready_seconds: i32,

    /// Label selector for pods
    pub selector: LabelSelector,

    /// Template for creating pods
    pub template: AgentPodTemplateSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentReplicaSetStatus {
    #[serde(default)]
    pub replicas: i32,
    #[serde(default)]
    pub fully_labeled_replicas: i32,
    #[serde(default)]
    pub ready_replicas: i32,
    #[serde(default)]
    pub available_replicas: i32,
    #[serde(default)]
    pub observed_generation: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<ReplicaSetCondition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReplicaSetCondition {
    pub condition_type: ReplicaSetConditionType,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_transition_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReplicaSetConditionType {
    ReplicaFailure,
}
