use anyhow::{Context, Result};
use async_trait::async_trait;
use futures::stream::{self, StreamExt};
use serde_json::json;
use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{Duration, timeout};
use tracing::{debug, error, info, warn};

use super::traits::{AgentRuntime, AgentRuntimeFactory, AgentStream};
use super::types::*;

/// Claude Code Runtime
///
/// This runtime manages agents using Anthropic's Claude Code CLI.
#[derive(Clone)]
pub struct ClaudeCodeRuntime {
    config: RuntimeConfig,
    agents: Arc<RwLock<HashMap<String, ClaudeAgentInstance>>>,
    metrics: Arc<RwLock<RuntimeMetrics>>,
    start_time: chrono::DateTime<chrono::Utc>,
}

/// Claude Code Agent Instance
#[derive(Debug, Clone)]
struct ClaudeAgentInstance {
    id: String,
    status: AgentRuntimeStatus,
    created_at: i64,
    process: Option<String>, // PID as string
    workspace: String,
}

impl ClaudeCodeRuntime {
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

    fn get_binary_path(&self) -> String {
        self.config.binary_path.clone().unwrap_or_else(|| {
            // Try to find claude code in PATH
            if cfg!(target_os = "macos") {
                "/opt/homebrew/bin/claude".to_string()
            } else if cfg!(target_os = "linux") {
                "/usr/local/bin/claude".to_string()
            } else {
                "claude".to_string()
            }
        })
    }

    fn get_claude_version(&self) -> Result<String> {
        let output = Command::new(&self.get_binary_path())
            .args(["--version"])
            .output()
            .context("Failed to get Claude Code version")?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(anyhow::anyhow!("Claude Code binary returned error"))
        }
    }

    fn generate_agent_id(&self, pod_name: &str, agent_name: &str) -> String {
        format!(
            "claude-code@{}@{}@{}",
            pod_name,
            agent_name,
            uuid::Uuid::new_v4()
        )
    }

    async fn update_metrics<F, R>(&self, update: F) -> R
    where
        F: FnOnce(&mut RuntimeMetrics) -> R,
    {
        let mut metrics = self.metrics.write().await;
        update(&mut metrics)
    }

    async fn increment_created(&self) {
        self.update_metrics(|m| {
            m.total_agents_created += 1;
            m.active_agents += 1;
        })
        .await;
    }

    async fn increment_completed(&self) {
        self.update_metrics(|m| {
            m.total_agents_completed += 1;
            if m.active_agents > 0 {
                m.active_agents -= 1;
            }
        })
        .await;
    }

    async fn increment_failed(&self) {
        self.update_metrics(|m| {
            m.total_agents_failed += 1;
            if m.active_agents > 0 {
                m.active_agents -= 1;
            }
        })
        .await;
    }
}

#[async_trait]
impl AgentRuntime for ClaudeCodeRuntime {
    fn runtime_type(&self) -> RuntimeType {
        RuntimeType::ClaudeCode
    }

    fn name(&self) -> &'static str {
        "claude-code"
    }

    fn version(&self) -> String {
        self.get_claude_version()
            .unwrap_or_else(|_| "unknown".to_string())
    }

    async fn initialize(&self) -> Result<()> {
        info!("Initializing Claude Code Runtime");

        // Check if claude binary exists and is executable
        let binary_path = self.get_binary_path();

        // Try to get version to verify binary works
        match self.get_claude_version() {
            Ok(version) => {
                info!(
                    "Claude Code Runtime initialized successfully (version: {})",
                    version
                );
                Ok(())
            }
            Err(e) => {
                error!("Failed to initialize Claude Code Runtime: {:?}", e);
                Err(anyhow::anyhow!(
                    "Claude Code binary not found or not working: {}",
                    e
                ))
                .context(format!(
                    "Ensure Claude Code is installed at {}",
                    binary_path
                ))
            }
        }
    }

    async fn shutdown(&self) -> Result<()> {
        info!("Shutting down Claude Code Runtime");

        let mut agents = self.agents.write().await;

        for (id, agent) in agents.iter_mut() {
            info!("Stopping agent {}", id);

            // Kill the process if it's running
            if let Some(pid_str) = &agent.process {
                if let Ok(pid) = pid_str.parse::<u32>() {
                    unsafe {
                        libc::kill(pid as i32, libc::SIGTERM);
                    }
                }
            }

            agent.status.phase = AgentRuntimePhase::Terminated;
            agent.status.finished_at = Some(chrono::Utc::now().timestamp());
        }

        agents.clear();
        info!("Claude Code Runtime shut down");
        Ok(())
    }

    async fn create_agent(&self, request: AgentCreateRequest) -> Result<AgentCreateResponse> {
        debug!(
            "Creating Claude Code agent: {}/{}",
            request.pod_name, request.agent_name
        );

        let instance_id = self.generate_agent_id(&request.pod_name, &request.agent_name);
        let now = chrono::Utc::now().timestamp();

        // Create agent instance
        let instance = ClaudeAgentInstance {
            id: instance_id.clone(),
            status: AgentRuntimeStatus {
                phase: AgentRuntimePhase::Pending,
                message: Some("Agent created, initializing".to_string()),
                started_at: Some(now),
                finished_at: None,
                exit_code: None,
                resource_usage: None,
            },
            created_at: now,
            process: None,
            workspace: request
                .runtime_config
                .working_dir
                .as_ref()
                .and_then(|p| p.to_str())
                .unwrap_or("/tmp")
                .to_string(),
        };

        // Store the agent
        self.agents
            .write()
            .await
            .insert(instance_id.clone(), instance);
        self.increment_created().await;

        // Update status to running
        self.agents.write().await.get_mut(&instance_id).map(|a| {
            a.status.phase = AgentRuntimePhase::Running;
            a.status.message = Some("Agent is ready".to_string());
        });

        debug!("Claude Code agent created: {}", instance_id);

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
        debug!("Executing agent: {}", request.instance_id.unique_id());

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

        // Build the claude command
        let mut cmd = Command::new(&self.get_binary_path());

        // Add model if specified
        if let Some(model) = self.config.model.as_ref() {
            cmd.arg("--model").arg(model);
        }

        // Add system prompt if provided
        if let Some(prompt) = request
            .context
            .as_ref()
            .and_then(|c| c.get("system_prompt"))
        {
            if let Some(prompt_str) = prompt.as_str() {
                cmd.arg("--system-prompt").arg(prompt_str);
            }
        }

        // Add the input as a command
        cmd.arg(&request.input);

        // Set working directory
        cmd.current_dir(&agent.workspace);

        // Set environment variables
        for (key, value) in self.config.runtime_specific.iter() {
            if key.starts_with("env_") {
                let env_key = key.strip_prefix("env_").unwrap();
                if let Some(env_value) = value.as_str() {
                    cmd.env(env_key, env_value);
                }
            }
        }

        let timeout_duration = Duration::from_secs(self.config.operation_timeout_secs);

        // Execute with timeout
        let output = timeout(
            timeout_duration,
            tokio::task::spawn_blocking(move || cmd.output()),
        )
        .await
        .map_err(|_| {
            anyhow::anyhow!(
                "Agent execution timed out after {:?} seconds",
                timeout_duration.as_secs()
            )
        })?
        .map_err(|e| anyhow::anyhow!("Failed to spawn claude process: {}", e))?
        .context("Failed to execute claude command")?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        // Update agent status based on result
        let mut agents = self.agents.write().await;
        if let Some(agent) = agents.get_mut(&instance_id) {
            agent.status.exit_code = Some(output.status.code().unwrap_or(-1));

            if output.status.success() {
                agent.status.message = Some("Execution completed successfully".to_string());
            } else {
                agent.status.message = Some(format!("Execution failed: {}", stderr));
            }
        }
        drop(agents);

        let response = AgentExecuteResponse {
            output: if stdout.is_empty() { stderr } else { stdout },
            finished: true,
            status: self
                .agents
                .read()
                .await
                .get(&instance_id)
                .unwrap()
                .status
                .clone(),
        };

        Ok(response)
    }

    async fn execute_agent_stream(&self, request: AgentExecuteRequest) -> Result<AgentStream> {
        // For Claude Code CLI, true streaming is limited, but we can simulate it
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
        metadata.insert("workspace".to_string(), agent.workspace.clone());
        metadata.insert("runtime".to_string(), "claude-code".to_string());
        metadata.insert("created_at".to_string(), agent.created_at.to_string());

        Ok(AgentStatusResponse {
            instance_id: instance_id.clone(),
            status: agent.status.clone(),
            metadata,
        })
    }

    async fn stop_agent(&self, request: AgentStopRequest) -> Result<AgentStopResponse> {
        debug!("Stopping agent: {}", request.instance_id.unique_id());

        let instance_id = request.instance_id.runtime_instance_id.clone();
        let timeout_secs = request.timeout_secs.unwrap_or(30);

        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.get_mut(&instance_id) {
            // Kill process if running
            if let Some(pid_str) = &agent.process {
                if let Ok(pid) = pid_str.parse::<u32>() {
                    unsafe {
                        if request.force {
                            libc::kill(pid as i32, libc::SIGKILL);
                        } else {
                            libc::kill(pid as i32, libc::SIGTERM);
                        }
                    }
                }
            }

            agent.status.phase = AgentRuntimePhase::Terminated;
            agent.status.finished_at = Some(chrono::Utc::now().timestamp());
            agent.status.message = Some("Agent stopped by request".to_string());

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
        debug!("Deleting agent: {}", instance_id.unique_id());

        let mut agents = self.agents.write().await;

        // Ensure agent is stopped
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

        // Check if claude binary is still available
        let binary_exists = std::path::Path::new(&self.get_binary_path()).exists();

        Ok(RuntimeHealthStatus {
            healthy: binary_exists,
            message: if binary_exists {
                Some("Runtime is healthy".to_string())
            } else {
                Some("Claude Code binary not found".to_string())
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
            supports_streaming: false,
            supports_parallel_execution: true,
            supports_persistent_memory: false,
            supports_tools: true,
            max_concurrent_agents: self.config.max_concurrent_agents,
            supported_models: vec![
                "claude-sonnet-4-6".to_string(),
                "claude-opus-4-6".to_string(),
                "claude-haiku-4-5-20251001".to_string(),
            ],
            supported_tool_types: vec![
                "bash".to_string(),
                "file".to_string(),
                "editor".to_string(),
                "browser".to_string(),
                "mcp".to_string(),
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
            // Update config is stored in runtime_specific
            if let Some(obj) = config_update.as_object() {
                for (key, value) in obj {
                    // Store as string in agent's status message for now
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

/// Claude Code Runtime Factory
pub struct ClaudeCodeRuntimeFactory;

#[async_trait]
impl AgentRuntimeFactory for ClaudeCodeRuntimeFactory {
    async fn create(&self, config: RuntimeConfig) -> Result<Box<dyn AgentRuntime>> {
        Ok(Box::new(ClaudeCodeRuntime::new(config)))
    }

    fn runtime_type(&self) -> RuntimeType {
        RuntimeType::ClaudeCode
    }

    fn validate_config(&self, config: &RuntimeConfig) -> Result<()> {
        if config.runtime_type != RuntimeType::ClaudeCode {
            return Err(anyhow::anyhow!(
                "Invalid runtime type for Claude Code Runtime Factory"
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runtime_type_from_str() {
        assert_eq!(
            RuntimeType::from_str("claude-code"),
            Some(RuntimeType::ClaudeCode)
        );
        assert_eq!(
            RuntimeType::from_str("claudecode"),
            Some(RuntimeType::ClaudeCode)
        );
        assert_eq!(RuntimeType::from_str("unknown"), None);
    }

    #[test]
    fn test_agent_instance_id() {
        let id = AgentInstanceId::new(
            "pod1".to_string(),
            "agent1".to_string(),
            "runtime1".to_string(),
        );
        assert_eq!(id.unique_id(), "pod1/agent1@runtime1");
    }
}
