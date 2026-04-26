use super::meta::ObjectMeta;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// KinNode represents a machine running kinlet
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct KinNode {
    pub metadata: ObjectMeta,
    pub spec: KinNodeSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<KinNodeStatus>,
}

impl KinNode {
    pub fn new(metadata: ObjectMeta, spec: KinNodeSpec) -> Self {
        Self {
            metadata,
            spec,
            status: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct KinNodeSpec {
    /// Node is schedulable
    #[serde(default = "default_unschedulable")]
    pub unschedulable: bool,

    /// Taints on the node
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub taints: Vec<Taint>,

    /// Labels
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, String>,
}

fn default_unschedulable() -> bool {
    false
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Taint {
    pub key: String,
    pub value: String,
    pub effect: TaintEffect,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaintEffect {
    NoSchedule,
    PreferNoSchedule,
    NoExecute,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct KinNodeStatus {
    /// Node phase
    #[serde(default)]
    pub phase: KinNodePhase,

    /// Node capacity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity: Option<NodeResources>,

    /// Node allocatable resources
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocatable: Option<NodeResources>,

    /// Node conditions
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<NodeCondition>,

    /// Node addresses
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<NodeAddress>,

    /// Node info
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_info: Option<NodeSystemInfo>,

    /// List of pods running on this node
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pods: Vec<String>,

    /// Last heartbeat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_heartbeat: Option<i64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum KinNodePhase {
    #[default]
    Pending,
    Running,
    NotReady,
    Terminated,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeResources {
    pub cpu: String,
    pub memory: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<String>,
    pub max_agents: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeCondition {
    pub condition_type: NodeConditionType,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_heartbeat_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_transition_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeConditionType {
    Ready,
    MemoryPressure,
    DiskPressure,
    PIDPressure,
    NetworkUnavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeAddress {
    pub address_type: NodeAddressType,
    pub address: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeAddressType {
    Hostname,
    InternalIP,
    ExternalIP,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeSystemInfo {
    pub machine_id: String,
    pub system_uuid: String,
    pub boot_id: String,
    pub os_image: String,
    pub kernel_version: String,
    pub architecture: String,
    pub kinlet_version: String,
    pub runtime_version: String,
}
