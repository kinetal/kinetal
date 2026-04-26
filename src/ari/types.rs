use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Agent Runtime Type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeType {
    /// Claude Code - Anthropic's Claude Code CLI
    ClaudeCode,
    /// Code - OpenAI's Code Interpreter
    Code,
    /// OpenClaw - Custom claw-based agent runtime
    OpenClaw,
    /// Custom runtime implementation
    Custom,
}

impl RuntimeType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "claude-code" | "claudecode" | "claude_code" => Some(RuntimeType::ClaudeCode),
            "code" => Some(RuntimeType::Code),
            "openclaw" | "open-claw" => Some(RuntimeType::OpenClaw),
            "custom" => Some(RuntimeType::Custom),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            RuntimeType::ClaudeCode => "claude-code",
            RuntimeType::Code => "code",
            RuntimeType::OpenClaw => "openclaw",
            RuntimeType::Custom => "custom",
        }
    }
}

/// Memory Type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MemoryType {
    #[default]
    ShortTerm,
    LongTerm,
    Episodic,
    VectorStore,
}

/// Agent Runtime Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    /// Type of runtime
    pub runtime_type: RuntimeType,

    /// Path to the runtime binary/executable
    pub binary_path: Option<String>,

    /// API endpoint (if applicable)
    pub api_endpoint: Option<String>,

    /// API key (if applicable)
    pub api_key: Option<String>,

    /// Model to use
    pub model: Option<String>,

    /// Maximum concurrent agents
    pub max_concurrent_agents: usize,

    /// Timeout for agent operations (in seconds)
    pub operation_timeout_secs: u64,

    /// Runtime-specific configuration
    #[serde(flatten)]
    pub runtime_specific: HashMap<String, serde_json::Value>,

    /// Working directory for agent execution
    pub working_dir: Option<PathBuf>,

    /// Memory limit for the runtime
    pub memory_limit_mb: Option<u64>,

    /// Enable debug logging
    pub debug: bool,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            runtime_type: RuntimeType::ClaudeCode,
            binary_path: None,
            api_endpoint: None,
            api_key: None,
            model: None,
            max_concurrent_agents: 10,
            operation_timeout_secs: 300,
            runtime_specific: HashMap::new(),
            working_dir: None,
            memory_limit_mb: None,
            debug: false,
        }
    }
}

/// Agent Instance ID
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AgentInstanceId {
    pub pod_name: String,
    pub agent_name: String,
    pub runtime_instance_id: String,
}

impl AgentInstanceId {
    pub fn new(pod_name: String, agent_name: String, runtime_instance_id: String) -> Self {
        Self {
            pod_name,
            agent_name,
            runtime_instance_id,
        }
    }

    pub fn unique_id(&self) -> String {
        format!(
            "{}/{}@{}",
            self.pod_name, self.agent_name, self.runtime_instance_id
        )
    }
}

/// Agent Runtime Phase
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentRuntimePhase {
    /// Agent is being created
    Creating,
    /// Agent is waiting for resources
    Pending,
    /// Agent is running
    Running,
    /// Agent is stopping
    Terminating,
    /// Agent has terminated
    Terminated,
    /// Agent has terminated successfully
    Succeeded,
    /// Agent has terminated with an error
    Failed,
    /// Agent state is unknown
    Unknown,
}

/// Agent Runtime Status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRuntimeStatus {
    pub phase: AgentRuntimePhase,
    pub message: Option<String>,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub exit_code: Option<i32>,
    pub resource_usage: Option<ResourceUsage>,
}

impl Default for AgentRuntimeStatus {
    fn default() -> Self {
        Self {
            phase: AgentRuntimePhase::Unknown,
            message: None,
            started_at: None,
            finished_at: None,
            exit_code: None,
            resource_usage: None,
        }
    }
}

/// Resource Usage Statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsage {
    pub cpu_percent: Option<f32>,
    pub memory_mb: Option<u64>,
    pub tokens_used: Option<u64>,
    pub tokens_limit: Option<u64>,
}

/// Agent Create Request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentCreateRequest {
    pub pod_name: String,
    pub agent_name: String,
    pub runtime_config: RuntimeConfig,

    /// System prompt for the agent
    pub system_prompt: Option<String>,

    /// Environment variables
    pub env: HashMap<String, String>,

    /// Tools configuration
    pub tools: Vec<ToolConfig>,

    /// Memory configuration
    pub memory_config: Option<MemoryConfig>,

    /// LLM configuration
    pub llm_config: Option<LlmConfig>,

    /// User data or initial context
    pub user_data: Option<serde_json::Value>,
}

/// Tool Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolConfig {
    pub name: String,
    pub tool_type: String,
    pub enabled: bool,
    pub config: HashMap<String, String>,
}

/// Memory Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryConfig {
    pub max_entries: Option<i32>,
    pub retention_seconds: Option<i64>,
    pub persist: bool,
}

/// LLM Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub model: String,
    pub api_base: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<i32>,
    pub top_p: Option<f32>,
}

/// Agent Create Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentCreateResponse {
    pub instance_id: AgentInstanceId,
    pub status: AgentRuntimeStatus,
}

/// Agent Execute Request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentExecuteRequest {
    pub instance_id: AgentInstanceId,
    pub input: String,
    pub context: Option<serde_json::Value>,
    pub stream: bool,
}

/// Agent Execute Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentExecuteResponse {
    pub output: String,
    pub finished: bool,
    pub status: AgentRuntimeStatus,
}

/// Agent Stream Event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentStreamEvent {
    /// Output chunk
    OutputChunk { content: String },
    /// Status update
    StatusUpdate { status: AgentRuntimeStatus },
    /// Error occurred
    Error { message: String },
    /// Execution finished
    Finished { result: AgentExecuteResponse },
}

/// Agent Status Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStatusResponse {
    pub instance_id: AgentInstanceId,
    pub status: AgentRuntimeStatus,
    pub metadata: HashMap<String, String>,
}

/// Agent Stop Request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStopRequest {
    pub instance_id: AgentInstanceId,
    pub timeout_secs: Option<u64>,
    pub force: bool,
}

/// Agent Stop Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStopResponse {
    pub success: bool,
    pub message: Option<String>,
    pub final_status: AgentRuntimeStatus,
}

/// Runtime Capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeCapabilities {
    pub supports_streaming: bool,
    pub supports_parallel_execution: bool,
    pub supports_persistent_memory: bool,
    pub supports_tools: bool,
    pub max_concurrent_agents: usize,
    pub supported_models: Vec<String>,
    pub supported_tool_types: Vec<String>,
}

/// Runtime Health Status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeHealthStatus {
    pub healthy: bool,
    pub message: Option<String>,
    pub version: Option<String>,
    pub active_agents: usize,
    pub capacity_remaining: usize,
}

/// Runtime Metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeMetrics {
    pub total_agents_created: u64,
    pub total_agents_completed: u64,
    pub total_agents_failed: u64,
    pub active_agents: usize,
    pub total_tokens_used: u64,
    pub average_execution_time_ms: u64,
    pub uptime_seconds: u64,
}
