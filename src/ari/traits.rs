use anyhow::Result;
use async_trait::async_trait;
use futures::stream::BoxStream;
use std::pin::Pin;

use super::types::*;

/// Stream type for agent execution
pub type AgentStream = BoxStream<'static, Result<AgentStreamEvent>>;

/// Agent Runtime Trait
///
/// This trait defines the interface that all agent runtimes must implement.
/// It's similar to Kubernetes CRI's RuntimeService interface.
#[async_trait]
pub trait AgentRuntime: Send + Sync {
    /// Get the runtime type identifier
    fn runtime_type(&self) -> RuntimeType;

    /// Get the runtime name (human-readable)
    fn name(&self) -> &'static str;

    /// Get the runtime version
    fn version(&self) -> String;

    /// Initialize the runtime
    async fn initialize(&self) -> Result<()>;

    /// Shutdown the runtime gracefully
    async fn shutdown(&self) -> Result<()>;

    /// Create a new agent instance
    async fn create_agent(&self, request: AgentCreateRequest) -> Result<AgentCreateResponse>;

    /// Execute a task on an agent
    async fn execute_agent(&self, request: AgentExecuteRequest) -> Result<AgentExecuteResponse>;

    /// Execute a task on an agent with streaming output
    async fn execute_agent_stream(&self, request: AgentExecuteRequest) -> Result<AgentStream>;

    /// Get the status of an agent
    async fn get_agent_status(&self, instance_id: &AgentInstanceId) -> Result<AgentStatusResponse>;

    /// Stop an agent
    async fn stop_agent(&self, request: AgentStopRequest) -> Result<AgentStopResponse>;

    /// Delete an agent and clean up resources
    async fn delete_agent(&self, instance_id: &AgentInstanceId) -> Result<()>;

    /// Get runtime health status
    async fn health_check(&self) -> Result<RuntimeHealthStatus>;

    /// Get runtime metrics
    async fn get_metrics(&self) -> Result<RuntimeMetrics>;

    /// Get runtime capabilities
    fn capabilities(&self) -> RuntimeCapabilities;

    /// List all active agent instances
    async fn list_agents(&self) -> Result<Vec<AgentInstanceId>>;

    /// Update agent configuration
    async fn update_agent_config(
        &self,
        instance_id: &AgentInstanceId,
        config_update: serde_json::Value,
    ) -> Result<()>;
}

/// Agent Runtime Factory Trait
///
/// This trait allows for dynamic runtime registration and instantiation.
#[async_trait]
pub trait AgentRuntimeFactory: Send + Sync {
    /// Create a new runtime instance with the given configuration
    async fn create(&self, config: RuntimeConfig) -> Result<Box<dyn AgentRuntime>>;

    /// Get the runtime type this factory creates
    fn runtime_type(&self) -> RuntimeType;

    /// Validate runtime configuration
    fn validate_config(&self, config: &RuntimeConfig) -> Result<()>;
}
