use super::meta::{LabelSelector, ObjectMeta};
use serde::{Deserialize, Serialize};

/// AgentService defines a logical set of AgentPods and a policy to access them
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentService {
    pub metadata: ObjectMeta,
    pub spec: AgentServiceSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentServiceStatus>,
}

impl AgentService {
    pub fn new(metadata: ObjectMeta, spec: AgentServiceSpec) -> Self {
        Self {
            metadata,
            spec,
            status: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentServiceSpec {
    /// Service type
    #[serde(default)]
    pub service_type: ServiceType,

    /// List of ports
    pub ports: Vec<ServicePort>,

    /// Label selector
    pub selector: LabelSelector,

    /// Cluster IP
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster_ip: Option<String>,

    /// External IPs
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub external_i_ps: Vec<String>,

    /// Session affinity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_affinity: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServiceType {
    #[default]
    ClusterIP,
    NodePort,
    LoadBalancer,
    ExternalName,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ServicePort {
    pub name: String,
    pub protocol: String,
    pub port: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_port: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_port: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentServiceStatus {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub load_balancer: Vec<LoadBalancerIngress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster_ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LoadBalancerIngress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
}
