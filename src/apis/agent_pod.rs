use super::meta::ObjectMeta;
use crate::constants::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fmt;

/// AgentPod represents a set of agents that share context and execute together.
/// Similar to Kubernetes Pods, AgentPods are the smallest deployable units in Kinetal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentPod {
    pub metadata: ObjectMeta,
    pub spec: AgentPodSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentPodStatus>,
}

impl AgentPod {
    pub fn new(metadata: ObjectMeta, spec: AgentPodSpec) -> Self {
        Self {
            metadata,
            spec,
            status: None,
        }
    }

    /// Generate the etcd key for this pod
    pub fn key(&self) -> String {
        format!(
            "{}/{}/{}/{}",
            ETCD_PREFIX,
            resource_types::AGENT_POD,
            self.metadata.namespace,
            self.metadata.name
        )
    }

    /// Get the UID of this pod
    pub fn uid(&self) -> &str {
        self.metadata.uid.as_deref().unwrap_or("")
    }

    /// Check if this pod has been scheduled to a node
    pub fn is_scheduled(&self) -> bool {
        self.spec.node_name.is_some()
    }

    /// Check if the pod is in a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.status.as_ref().map(|s| s.phase),
            Some(AgentPodPhase::Succeeded | AgentPodPhase::Failed | AgentPodPhase::Terminated)
        )
    }

    /// Check if the pod is ready (all agents are ready)
    pub fn is_ready(&self) -> bool {
        self.status
            .as_ref()
            .and_then(|s| {
                s.conditions
                    .iter()
                    .find(|c| matches!(c.condition_type, AgentPodConditionType::Ready))
            })
            .map(|c| c.status == ConditionStatus::True)
            .unwrap_or(false)
    }

    /// Get an agent spec by name
    pub fn get_agent(&self, name: &str) -> Option<&AgentSpec> {
        self.spec.agents.iter().find(|a| a.name == name)
    }

    /// Get the total number of agents in this pod
    pub fn agent_count(&self) -> usize {
        self.spec.agents.len()
    }

    /// Validate the pod specification
    pub fn validate(&self) -> Result<(), String> {
        if self.spec.agents.is_empty() {
            return Err("Pod must contain at least one agent".to_string());
        }

        let mut agent_names = BTreeMap::new();
        for (idx, agent) in self.spec.agents.iter().enumerate() {
            if agent.name.is_empty() {
                return Err(format!("Agent at index {} has empty name", idx));
            }
            if agent_names.contains_key(&agent.name) {
                return Err(format!("Duplicate agent name: {}", agent.name));
            }
            agent_names.insert(agent.name.clone(), ());
        }

        Ok(())
    }
}

impl fmt::Display for AgentPod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "AgentPod[{}/{} phase={:?}]",
            self.metadata.namespace,
            self.metadata.name,
            self.status
                .as_ref()
                .map(|s| s.phase)
                .unwrap_or(AgentPodPhase::Pending)
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentPodSpec {
    pub agents: Vec<AgentSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<ResourceRequirements>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_name: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub node_selector: BTreeMap<String, String>,
    #[serde(default)]
    pub restart_policy: RestartPolicy,
    #[serde(default)]
    pub communication: CommunicationMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affinity: Option<Affinity>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tolerations: Vec<Toleration>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentSpec {
    pub name: String,
    pub image: String,
    #[serde(default)]
    pub role: AgentRole,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<MemoryConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_config: Option<LlmConfig>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<ResourceRequirements>,
}

impl AgentSpec {
    /// Check if agent has a specific tool by name
    pub fn has_tool(&self, tool_name: &str) -> bool {
        self.tools.iter().any(|t| t.name == tool_name)
    }

    /// Get environment variable value
    pub fn get_env(&self, key: &str) -> Option<&String> {
        self.env.get(key)
    }

    /// Calculate required resources from spec
    pub fn required_resources(&self) -> ResourceList {
        let mut resources = ResourceList::default();

        if let Some(ref req) = self.resources {
            resources.cpu = req.requests.as_ref().and_then(|r| r.cpu.clone());
            resources.memory = req.requests.as_ref().and_then(|r| r.memory.clone());
            resources.gpu = req.requests.as_ref().and_then(|r| r.gpu.clone());
        }

        resources
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgentRole {
    #[default]
    Worker,
    Leader,
    Specialist,
    Orchestrator,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolReference {
    pub name: String,
    #[serde(default)]
    pub tool_type: ToolType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ToolType {
    #[default]
    BuiltIn,
    Custom,
    Gpt,
    WebSearch,
    FileSystem,
    Database,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryConfig {
    #[serde(default)]
    pub memory_type: MemoryType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_entries: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retention_seconds: Option<i64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MemoryType {
    #[default]
    ShortTerm,
    LongTerm,
    Episodic,
    VectorStore,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LlmConfig {
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_base: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<SecretKeyRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SecretKeyRef {
    pub name: String,
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ResourceRequirements {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<ResourceList>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requests: Option<ResourceList>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ResourceList {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RestartPolicy {
    #[default]
    Always,
    OnFailure,
    Never,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CommunicationMode {
    #[default]
    SharedMemory,
    Http,
    Grpc,
    PubSub,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Affinity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_affinity: Option<NodeAffinity>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeAffinity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<NodeSelector>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct NodeSelector {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub node_selector_terms: Vec<NodeSelectorTerm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct NodeSelectorTerm {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub match_expressions: Vec<NodeSelectorRequirement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeSelectorRequirement {
    pub key: String,
    pub operator: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Toleration {
    pub key: String,
    pub operator: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub effect: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentPodStatus {
    #[serde(default)]
    pub phase: AgentPodPhase,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<AgentPodCondition>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub agent_statuses: Vec<AgentStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgentPodPhase {
    #[default]
    Pending,
    Running,
    Succeeded,
    Failed,
    Terminated,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentPodCondition {
    pub condition_type: AgentPodConditionType,
    pub status: ConditionStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_transition_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgentPodConditionType {
    PodScheduled,
    Ready,
    Initialized,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConditionStatus {
    True,
    False,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentStatus {
    pub name: String,
    #[serde(default)]
    pub phase: AgentPhase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready: Option<bool>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgentPhase {
    #[default]
    Pending,
    Running,
    Succeeded,
    Failed,
    Waiting,
    Terminated,
}
