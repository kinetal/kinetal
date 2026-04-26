use anyhow::{Context, Result};
use async_trait::async_trait;
use futures::stream::{self, StreamExt};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use super::traits::{AgentRuntime, AgentRuntimeFactory, AgentStream};
use super::types::*;

/// Code Runtime
///
/// This runtime manages agents using OpenAI's Code Interpreter capability.
#[derive(Clone)]
pub struct CodeRuntime {
    config: RuntimeConfig,
    agents: Arc<RwLock<HashMap<String, CodeAgentInstance>>>,
    metrics: Arc<RwLock<RuntimeMetrics>>,
    start_time: chrono::DateTime<chrono::Utc>,
}

/// Code Agent Instance
#[derive(Debug, Clone)]
struct CodeAgentInstance {
    id: String,
    status: AgentRuntimeStatus,
    created_at: i64,
    session_id: String,
}

impl CodeRuntime {
    pub fn new(config: RuntimeConfig) -> Self {
        Self {
            config,
            agents: Arc::new(RwLock::new(HashMap::new())),
            metrics: Arc::new(RwLock::new(RuntimeMetrics {
                total_agents_created: 0,
                total_agents_completed: 0,
                total_agents_failed: 0,
                active_agents: 0,
                total_tokens_used: 0,
                average_execution_time_ms: 0,
                uptime_seconds: 0,
            })),
            start_time: chrono::Utc::now(),
        }
    }

    fn generate_agent_id(&self, pod_name: &str, agent_name: &str) -> String {
        format!("code@{}@{}@{}", pod_name, agent_name, uuid::Uuid::new_v4())
    }

    fn generate_session_id(&self) -> String {
        uuid::Uuid::new_v4().to_string()
    }

    async fn update_metrics<F, R>(&self, update: F) -> R
    where
        F: FnOnce(&mut RuntimeMetrics) -> R,
    {
        let mut metrics = self.metrics.write().await;
        update(&mut metrics)
    }
}

#[async_trait]
impl AgentRuntime for CodeRuntime {
    fn runtime_type(&self) -> RuntimeType {
        RuntimeType::Code
    }

    fn name(&self) -> &'static str {
        "code"
    }

    fn version(&self) -> String {
        "1.0.0".to_string()
    }

    async fn initialize(&self) -> Result<()> {
        info!("Initializing Code Runtime");

        // Check for required configuration
        if self.config.api_key.is_none() && self.config.api_endpoint.is_none() {
            warn!("Code Runtime: No API key configured. Agents may fail to execute.");
        }

        info!("Code Runtime initialized successfully");
        Ok(())
    }

    async fn shutdown(&self) -> Result<()> {
        info!("Shutting down Code Runtime");

        let mut agents = self.agents.write().await;

        for (id, agent) in agents.iter_mut() {
            info!("Stopping agent {}", id);
            agent.status.phase = AgentRuntimePhase::Terminated;
            agent.status.finished_at = Some(chrono::Utc::now().timestamp());
        }

        agents.clear();
        info!("Code Runtime shut down");
        Ok(())
    }

    async fn create_agent(&self, request: AgentCreateRequest) -> Result<AgentCreateResponse> {
        debug!(
            "Creating Code agent: {}/{}",
            request.pod_name, request.agent_name
        );

        let instance_id = self.generate_agent_id(&request.pod_name, &request.agent_name);
        let session_id = self.generate_session_id();
        let now = chrono::Utc::now().timestamp();

        // Create agent instance
        let instance = CodeAgentInstance {
            id: instance_id.clone(),
            status: AgentRuntimeStatus {
                phase: AgentRuntimePhase::Pending,
                message: Some("Agent created, initializing session".to_string()),
                started_at: Some(now),
                finished_at: None,
                exit_code: None,
                resource_usage: None,
            },
            created_at: now,
            session_id,
        };

        // Store the agent
        self.agents
            .write()
            .await
            .insert(instance_id.clone(), instance);

        self.update_metrics(|m| {
            m.total_agents_created += 1;
            m.active_agents += 1;
        })
        .await;

        // Update status to running
        self.agents.write().await.get_mut(&instance_id).map(|a| {
            a.status.phase = AgentRuntimePhase::Running;
            a.status.message = Some("Agent is ready".to_string());
        });

        debug!("Code agent created: {}", instance_id);

        let status = self
            .agents
            .read()
            .await
            .get(&instance_id)
            .unwrap()
            .status
            .clone();

        Ok(AgentCreateResponse {
            instance_id: AgentInstanceId {
                pod_name: request.pod_name,
                agent_name: request.agent_name,
                runtime_instance_id: instance_id,
            },
            status,
        })
    }

    async fn execute_agent(&self, request: AgentExecuteRequest) -> Result<AgentExecuteResponse> {
        debug!("Executing Code agent: {}", request.instance_id.unique_id());

        let instance_id = request.instance_id.runtime_instance_id.clone();

        // Get the agent
        let agent = {
            let agents = self.agents.read().await;
            agents
                .get(&instance_id)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Agent {} not found", instance_id))?
        };

        if agent.status.phase != AgentRuntimePhase::Running {
            return Err(anyhow::anyhow!("Agent {} is not running", instance_id));
        }

        // In a real implementation, this would make an API call to OpenAI's Code Interpreter
        // For now, we simulate the response

        // Check if we have an API endpoint configured
        let api_endpoint = self
            .config
            .api_endpoint
            .clone()
            .unwrap_or_else(|| "https://api.openai.com/v1/chat/completions".to_string());

        // Build the request payload
        let payload = json!({
            "model": self.config.model.as_deref().unwrap_or("gpt-4o"),
            "messages": [
                {
                    "role": "system",
                    "content": "You are a code execution assistant with access to a Python interpreter."
                },
                {
                    "role": "user",
                    "content": request.input
                }
            ],
            "tools": [{
                "type": "function",
                "function": {
                    "name": "execute_code",
                    "description": "Execute Python code and return the result",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "code": {"type": "string", "description": "The Python code to execute"}
                        },
                        "required": ["code"]
                    }
                }
            }],
            "stream": false
        });

        // Simulate execution response
        let output = format!(
            "Code execution result for session {}:\n\nInput: {}\n\nResult: Executed successfully.",
            agent.session_id, request.input
        );

        // Update agent status
        let mut agents = self.agents.write().await;
        if let Some(agent) = agents.get_mut(&instance_id) {
            agent.status.message = Some("Execution completed".to_string());
            agent.status.resource_usage = Some(ResourceUsage {
                cpu_percent: Some(50.0),
                memory_mb: Some(512),
                tokens_used: Some(150),
                tokens_limit: Some(128000),
            });
        }
        drop(agents);

        Ok(AgentExecuteResponse {
            output,
            finished: true,
            status: self
                .agents
                .read()
                .await
                .get(&instance_id)
                .unwrap()
                .status
                .clone(),
        })
    }

    async fn execute_agent_stream(&self, request: AgentExecuteRequest) -> Result<AgentStream> {
        // For Code Runtime, we simulate streaming
        let response = self.execute_agent(request.clone()).await?;

        Ok(
            stream::once(async move { Ok(AgentStreamEvent::Finished { result: response }) })
                .boxed(),
        )
    }

    async fn get_agent_status(&self, instance_id: &AgentInstanceId) -> Result<AgentStatusResponse> {
        let agents = self.agents.read().await;

        let agent = agents
            .get(&instance_id.runtime_instance_id)
            .ok_or_else(|| anyhow::anyhow!("Agent {} not found", instance_id.unique_id()))?;

        let mut metadata = HashMap::new();
        metadata.insert("session_id".to_string(), agent.session_id.clone());
        metadata.insert("runtime".to_string(), "code".to_string());
        metadata.insert("created_at".to_string(), agent.created_at.to_string());

        Ok(AgentStatusResponse {
            instance_id: instance_id.clone(),
            status: agent.status.clone(),
            metadata,
        })
    }

    async fn stop_agent(&self, request: AgentStopRequest) -> Result<AgentStopResponse> {
        debug!("Stopping Code agent: {}", request.instance_id.unique_id());

        let instance_id = request.instance_id.runtime_instance_id.clone();
        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.get_mut(&instance_id) {
            agent.status.phase = AgentRuntimePhase::Terminated;
            agent.status.finished_at = Some(chrono::Utc::now().timestamp());
            agent.status.message = Some("Agent stopped by request".to_string());

            self.update_metrics(|m| {
                if m.active_agents > 0 {
                    m.active_agents -= 1;
                }
            })
            .await;

            Ok(AgentStopResponse {
                success: true,
                message: Some("Agent stopped successfully".to_string()),
                final_status: agent.status.clone(),
            })
        } else {
            Err(anyhow::anyhow!("Agent {} not found", instance_id))
        }
    }

    async fn delete_agent(&self, instance_id: &AgentInstanceId) -> Result<()> {
        debug!("Deleting Code agent: {}", instance_id.unique_id());

        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.get(&instance_id.runtime_instance_id) {
            if agent.status.phase == AgentRuntimePhase::Running {
                return Err(anyhow::anyhow!(
                    "Cannot delete running agent. Stop it first."
                ));
            }
        }

        if agents.remove(&instance_id.runtime_instance_id).is_some() {
            Ok(())
        } else {
            Err(anyhow::anyhow!(
                "Agent {} not found",
                instance_id.unique_id()
            ))
        }
    }

    async fn health_check(&self) -> Result<RuntimeHealthStatus> {
        let active_count = self.agents.read().await.len();

        // Check if API key or endpoint is configured
        let has_config = self.config.api_key.is_some() || self.config.api_endpoint.is_some();

        Ok(RuntimeHealthStatus {
            healthy: has_config,
            message: if has_config {
                Some("Runtime is healthy".to_string())
            } else {
                Some("Runtime has no API configuration".to_string())
            },
            version: Some(self.version()),
            active_agents: active_count,
            capacity_remaining: self
                .config
                .max_concurrent_agents
                .saturating_sub(active_count),
        })
    }

    async fn get_metrics(&self) -> Result<RuntimeMetrics> {
        let mut metrics = self.metrics.read().await.clone();
        metrics.uptime_seconds = (chrono::Utc::now() - self.start_time).num_seconds() as u64;
        metrics.active_agents = self.agents.read().await.len();
        Ok(metrics)
    }

    fn capabilities(&self) -> RuntimeCapabilities {
        RuntimeCapabilities {
            supports_streaming: true,
            supports_parallel_execution: true,
            supports_persistent_memory: true,
            supports_tools: true,
            max_concurrent_agents: self.config.max_concurrent_agents,
            supported_models: vec![
                "gpt-4o".to_string(),
                "gpt-4o-mini".to_string(),
                "gpt-4-turbo".to_string(),
                "o1".to_string(),
            ],
            supported_tool_types: vec![
                "code_interpreter".to_string(),
                "retrieval".to_string(),
                "function_calling".to_string(),
            ],
        }
    }

    async fn list_agents(&self) -> Result<Vec<AgentInstanceId>> {
        let agents = self.agents.read().await;
        Ok(agents
            .iter()
            .map(|(id, agent)| AgentInstanceId {
                pod_name: agent.id.split('@').nth(1).unwrap_or("unknown").to_string(),
                agent_name: agent.id.split('@').nth(2).unwrap_or("unknown").to_string(),
                runtime_instance_id: id.clone(),
            })
            .collect())
    }

    async fn update_agent_config(
        &self,
        instance_id: &AgentInstanceId,
        config_update: serde_json::Value,
    ) -> Result<()> {
        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.get_mut(&instance_id.runtime_instance_id) {
            if let Some(obj) = config_update.as_object() {
                for (key, value) in obj {
                    if let Some(msg) = &mut agent.status.message {
                        *msg = format!("Config updated: {} = {}", key, value);
                    }
                }
            }
            Ok(())
        } else {
            Err(anyhow::anyhow!(
                "Agent {} not found",
                instance_id.unique_id()
            ))
        }
    }
}

/// Code Runtime Factory
pub struct CodeRuntimeFactory;

#[async_trait]
impl AgentRuntimeFactory for CodeRuntimeFactory {
    async fn create(&self, config: RuntimeConfig) -> Result<Box<dyn AgentRuntime>> {
        Ok(Box::new(CodeRuntime::new(config)))
    }

    fn runtime_type(&self) -> RuntimeType {
        RuntimeType::Code
    }

    fn validate_config(&self, config: &RuntimeConfig) -> Result<()> {
        if config.runtime_type != RuntimeType::Code {
            return Err(anyhow::anyhow!(
                "Invalid runtime type for Code Runtime Factory"
            ));
        }
        Ok(())
    }
}
