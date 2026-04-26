use super::agent_pod::AgentPodSpec;
use super::meta::{LabelSelector, ObjectMeta};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// AgentDeployment manages a set of AgentPods with declarative updates.
/// Similar to Kubernetes Deployments, it provides:
/// - Rolling updates with configurable strategies
/// - Revision history
/// - Paused deployments
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentDeployment {
    pub metadata: ObjectMeta,
    pub spec: AgentDeploymentSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentDeploymentStatus>,
}

impl AgentDeployment {
    pub fn new(metadata: ObjectMeta, spec: AgentDeploymentSpec) -> Self {
        Self {
            metadata,
            spec,
            status: None,
        }
    }

    /// Check if deployment is paused
    pub fn is_paused(&self) -> bool {
        self.spec.paused
    }

    /// Check if deployment is rolling out
    pub fn is_rolling(&self) -> bool {
        matches!(
            self.spec.strategy.strategy_type,
            DeploymentStrategyType::RollingUpdate
        )
    }

    /// Get max unavailable from strategy
    pub fn max_unavailable(&self) -> Option<i32> {
        self.spec.strategy.rolling_update.as_ref()?.max_unavailable
    }

    /// Get max surge from strategy
    pub fn max_surge(&self) -> Option<i32> {
        self.spec.strategy.rolling_update.as_ref()?.max_surge
    }
}

impl fmt::Display for AgentDeployment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "AgentDeployment[{}/{} replicas={}]",
            self.metadata.namespace, self.metadata.name, self.spec.replicas
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentDeploymentSpec {
    /// Number of desired pods
    pub replicas: i32,

    /// Label selector for pods
    pub selector: LabelSelector,

    /// Template for creating pods
    pub template: AgentPodTemplateSpec,

    /// Deployment strategy
    #[serde(default)]
    pub strategy: DeploymentStrategy,

    /// Minimum ready seconds
    #[serde(default)]
    pub min_ready_seconds: i32,

    /// Revision history limit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision_history_limit: Option<i32>,

    /// Paused
    #[serde(default)]
    pub paused: bool,

    /// Progress deadline seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress_deadline_seconds: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentPodTemplateSpec {
    pub metadata: ObjectMeta,
    pub spec: AgentPodSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DeploymentStrategy {
    #[serde(default)]
    pub strategy_type: DeploymentStrategyType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rolling_update: Option<RollingUpdateDeployment>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeploymentStrategyType {
    #[default]
    RollingUpdate,
    Recreate,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RollingUpdateDeployment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_unavailable: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_surge: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentDeploymentStatus {
    #[serde(default)]
    pub observed_generation: i64,
    #[serde(default)]
    pub replicas: i32,
    #[serde(default)]
    pub updated_replicas: i32,
    #[serde(default)]
    pub ready_replicas: i32,
    #[serde(default)]
    pub available_replicas: i32,
    #[serde(default)]
    pub unavailable_replicas: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_revision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_revision: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<DeploymentCondition>,
}

impl AgentDeploymentStatus {
    /// Check if deployment is available
    pub fn is_available(&self) -> bool {
        self.available_replicas > 0 && self.available_replicas == self.replicas
    }

    /// Check if deployment is progressing
    pub fn is_progressing(&self) -> bool {
        self.updated_replicas < self.replicas || self.available_replicas < self.replicas
    }

    /// Get condition by type
    pub fn get_condition(&self, c_type: DeploymentConditionType) -> Option<&DeploymentCondition> {
        self.conditions.iter().find(|c| c.condition_type == c_type)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeploymentCondition {
    pub condition_type: DeploymentConditionType,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_update_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_transition_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeploymentConditionType {
    Available,
    Progressing,
    ReplicaFailure,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RolloutConfig {
    pub max_unavailable: Option<i32>,
    pub max_surge: Option<i32>,
}
