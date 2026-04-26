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

/// OpenClaw Runtime
///
/// This runtime manages agents using OpenClaw, a custom claw-based agent runtime.
/// OpenClaw provides a flexible platform for building and running AI agents with
/// various tool integrations and persistent memory.
#[derive(Clone)]
pub struct OpenClawRuntime {
    config: RuntimeConfig,
    agents: Arc<RwLock<HashMap<String, OpenClawAgentInstance>>>,
    metrics: Arc<RwLock<RuntimeMetrics>>,
    start_time: chrono::DateTime<chrono::Utc>,
}

/// OpenClaw Agent Instance
#[derive(Debug, Clone)]
struct OpenClawAgentInstance {
    id: String,
    status: AgentRuntimeStatus,
    created_at: i64,
    workspace: String,
    claw_config: HashMap<String, String>,
}

impl OpenClawRuntime {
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
        self.config
            .binary_path
            .clone()
            .unwrap_or_else(|| "claw".to_string())
    }

    fn get_api_endpoint(&self) -> String {
        self.config
            .api_endpoint
            .clone()
            .unwrap_or_else(|| "http://localhost:8080".to_string())
    }

    fn generate_agent_id(&self, pod_name: &str, agent_name: &str) -> String {
        format!(
            "openclaw@{}@{}@{}",
            pod_name,
            agent_name,
            uuid::Uuid::new_v4()
        )
    }

    fn generate_workspace_path(&self, pod_name: &str, agent_name: &str) -> String {
        format!(
            "{}/workspaces/{}/{}",
            self.config
                .working_dir
                .as_ref()
                .and_then(|p| p.to_str())
                .unwrap_or("/tmp/openclaw"),
            pod_name,
            agent_name
        )
    }

    async fn update_metrics<F, R>(&self, update: F) -> R
    where
        F: FnOnce(&mut RuntimeMetrics) -> R,
    {
        let mut metrics = self.metrics.write().await;
        update(&mut metrics)
    }

    async fn verify_claw_binary(&self) -> bool {
        std::path::Path::new(&self.get_binary_path()).exists()
    }

    async fn verify_claw_api(&self) -> bool {
        let client = reqwest::Client::new();
        let endpoint = format!("{}/health", self.get_api_endpoint());

        match tokio::time::timeout(
            tokio::time::Duration::from_secs(5),
            client.get(&endpoint).send(),
        )
        .await
        {
            Ok(Ok(response)) => response.status().is_success(),
            _ => false,
        }
    }

    async fn execute_via_api(
        &self,
        agent: &OpenClawAgentInstance,
        request: &AgentExecuteRequest,
    ) -> Result<String> {
        let client = reqwest::Client::new();
        let endpoint = format!("{}/api/v1/execute", self.get_api_endpoint());

        let payload = json!({
            "agent_id": agent.id,
            "input": request.input,
            "context": request.context,
            "workspace": agent.workspace,
        });

        let response = tokio::time::timeout(
            tokio::time::Duration::from_secs(self.config.operation_timeout_secs),
            client.post(&endpoint).json(&payload).send(),
        )
        .await
        .map_err(|_| anyhow::anyhow!("OpenClaw API request timed out"))?
        .context("Failed to execute via OpenClaw API")?;

        let result: serde_json::Value = response
            .json()
            .await
            .context("Failed to parse OpenClaw API response")?;

        Ok(result["output"].as_str().unwrap_or("No output").to_string())
    }

    async fn execute_via_binary(
        &self,
        agent: &OpenClawAgentInstance,
        request: &AgentExecuteRequest,
    ) -> Result<String> {
        use std::process::Command;

        let config_path = format!("{}/agent.yaml", agent.workspace);

        let output = Command::new(&self.get_binary_path())
            .arg("execute")
            .arg("--config")
            .arg(&config_path)
            .arg("--input")
            .arg(&request.input)
            .current_dir(&agent.workspace)
            .output()
            .context("Failed to execute OpenClaw binary")?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(anyhow::anyhow!("OpenClaw execution failed: {}", stderr))
        }
    }
}

#[async_trait]
impl AgentRuntime for OpenClawRuntime {
    fn runtime_type(&self) -> RuntimeType {
        RuntimeType::OpenClaw
    }

    fn name(&self) -> &'static str {
        "openclaw"
    }

    fn version(&self) -> String {
        "1.0.0".to_string()
    }

    async fn initialize(&self) -> Result<()> {
        info!("Initializing OpenClaw Runtime");

        let has_binary = self.verify_claw_binary().await;
        let has_api = self.verify_claw_api().await;

        if !has_binary && !has_api {
            warn!("OpenClaw Runtime: Neither binary nor API endpoint available");
        } else if has_api {
            info!("OpenClaw Runtime initialized successfully (API mode)");
        } else {
            info!("OpenClaw Runtime initialized successfully (binary mode)");
        }

        Ok(())
    }

    async fn shutdown(&self) -> Result<()> {
        info!("Shutting down OpenClaw Runtime");

        let mut agents = self.agents.write().await;

        for (id, agent) in agents.iter_mut() {
            info!("Stopping agent {}", id);

            // Clean up workspace
            let workspace = agent.workspace.clone();
            tokio::spawn(async move {
                if std::path::Path::new(&workspace).exists() {
                    let _ = tokio::fs::remove_dir_all(workspace).await;
                }
            });

            agent.status.phase = AgentRuntimePhase::Terminated;
            agent.status.finished_at = Some(chrono::Utc::now().timestamp());
        }

        agents.clear();
        info!("OpenClaw Runtime shut down");
        Ok(())
    }

    async fn create_agent(&self, request: AgentCreateRequest) -> Result<AgentCreateResponse> {
        debug!(
            "Creating OpenClaw agent: {}/{}",
            request.pod_name, request.agent_name
        );

        let instance_id = self.generate_agent_id(&request.pod_name, &request.agent_name);
        let workspace = self.generate_workspace_path(&request.pod_name, &request.agent_name);
        let now = chrono::Utc::now().timestamp();

        // Create workspace directory
        tokio::fs::create_dir_all(&workspace)
            .await
            .context(format!("Failed to create workspace: {}", workspace))?;

        // Prepare claw config from runtime_specific and request
        let mut claw_config = HashMap::new();

        // Add LLM config
        if let Some(llm) = &request.llm_config {
            claw_config.insert("model".to_string(), llm.model.clone());
            if let Some(temperature) = llm.temperature {
                claw_config.insert("temperature".to_string(), temperature.to_string());
            }
            if let Some(max_tokens) = llm.max_tokens {
                claw_config.insert("max_tokens".to_string(), max_tokens.to_string());
            }
        }

        // Add memory config
        if let Some(memory) = &request.memory_config {
            claw_config.insert("memory_type".to_string(), "short_term".to_string());
            if let Some(max_entries) = memory.max_entries {
                claw_config.insert("memory_max_entries".to_string(), max_entries.to_string());
            }
        }

        // Add tool configs
        for tool in &request.tools {
            claw_config.insert(format!("tool_{}", tool.name), tool.enabled.to_string());
        }

        // Write config file
        let config_path = format!("{}/agent.yaml", workspace);
        let config_content = format!(
            r#"
name: {}
model: {}
tools: {}
memory: {}
"#,
            request.agent_name,
            request
                .llm_config
                .as_ref()
                .map(|l| l.model.as_str())
                .unwrap_or("default"),
            request
                .tools
                .iter()
                .map(|t| t.name.as_str())
                .collect::<Vec<_>>()
                .join(","),
            request.memory_config.is_some()
        );

        tokio::fs::write(&config_path, config_content)
            .await
            .context(format!("Failed to write config: {}", config_path))?;

        // Create agent instance
        let instance = OpenClawAgentInstance {
            id: instance_id.clone(),
            status: AgentRuntimeStatus {
                phase: AgentRuntimePhase::Pending,
                message: Some("Agent created, initializing claw environment".to_string()),
                started_at: Some(now),
                finished_at: None,
                exit_code: None,
                resource_usage: None,
            },
            created_at: now,
            workspace,
            claw_config,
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

        let instance_id_clone = instance_id.clone();
        debug!("OpenClaw agent created: {}", instance_id);

        Ok(AgentCreateResponse {
            instance_id: AgentInstanceId {
                pod_name: request.pod_name,
                agent_name: request.agent_name,
                runtime_instance_id: instance_id,
            },
            status: self
                .agents
                .read()
                .await
                .get(&instance_id_clone)
                .unwrap()
                .status
                .clone(),
        })
    }

    async fn execute_agent(&self, request: AgentExecuteRequest) -> Result<AgentExecuteResponse> {
        debug!(
            "Executing OpenClaw agent: {}",
            request.instance_id.unique_id()
        );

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

        // Determine execution mode: API or binary
        let has_api = self.verify_claw_api().await;
        let has_binary = self.verify_claw_binary().await;

        let output = if has_api {
            self.execute_via_api(&agent, &request).await?
        } else if has_binary {
            self.execute_via_binary(&agent, &request).await?
        } else {
            return Err(anyhow::anyhow!("No OpenClaw execution method available"));
        };

        // Update agent status
        let mut agents = self.agents.write().await;
        if let Some(agent) = agents.get_mut(&instance_id) {
            agent.status.message = Some("Execution completed".to_string());
            agent.status.resource_usage = Some(ResourceUsage {
                cpu_percent: Some(30.0),
                memory_mb: Some(256),
                tokens_used: Some(200),
                tokens_limit: Some(4000),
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
        // OpenClaw supports streaming via API
        let instance_id = request.instance_id.runtime_instance_id.clone();

        // Get the agent
        let agent = {
            let agents = self.agents.read().await;
            agents
                .get(&instance_id)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Agent {} not found", instance_id))?
        };

        if !self.verify_claw_api().await {
            // Fall back to non-streaming
            let response = self.execute_agent(request).await?;
            return Ok(stream::once(
                async move { Ok(AgentStreamEvent::Finished { result: response }) },
            )
            .boxed());
        }

        // Stream via OpenClaw API
        let client = reqwest::Client::new();
        let endpoint = format!("{}/api/v1/execute/stream", self.get_api_endpoint());
        let workspace = agent.workspace.clone();
        let agents = self.agents.clone();
        let instance_id_for_status = instance_id.clone();

        let stream = async_stream::try_stream! {
            let payload = json!({
                "agent_id": agent.id,
                "input": request.input,
                "context": request.context,
                "workspace": workspace,
            });

            let response = client
                .post(&endpoint)
                .json(&payload)
                .send()
                .await
                .context("Failed to start stream")?;

            let mut reader = response.bytes_stream();

            use futures::StreamExt;
            while let Some(chunk) = reader.next().await {
                let chunk = chunk.context("Stream error")?;
                let text = String::from_utf8_lossy(&chunk);
                yield AgentStreamEvent::OutputChunk { content: text.to_string() };
            }

            // Get final status
            let agents = agents.read().await;
            if let Some(agent) = agents.get(&instance_id_for_status) {
                yield AgentStreamEvent::StatusUpdate { status: agent.status.clone() };
            }
        };

        Ok(stream.boxed())
    }

    async fn get_agent_status(&self, instance_id: &AgentInstanceId) -> Result<AgentStatusResponse> {
        let agents = self.agents.read().await;

        let agent = agents
            .get(&instance_id.runtime_instance_id)
            .ok_or_else(|| anyhow::anyhow!("Agent {} not found", instance_id.unique_id()))?;

        let mut metadata = HashMap::new();
        metadata.insert("workspace".to_string(), agent.workspace.clone());
        metadata.insert("runtime".to_string(), "openclaw".to_string());
        metadata.insert("created_at".to_string(), agent.created_at.to_string());

        Ok(AgentStatusResponse {
            instance_id: instance_id.clone(),
            status: agent.status.clone(),
            metadata,
        })
    }

    async fn stop_agent(&self, request: AgentStopRequest) -> Result<AgentStopResponse> {
        debug!(
            "Stopping OpenClaw agent: {}",
            request.instance_id.unique_id()
        );

        let instance_id = request.instance_id.runtime_instance_id.clone();
        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.get_mut(&instance_id) {
            // Try to stop via API if available
            if self.verify_claw_api().await {
                let client = reqwest::Client::new();
                let endpoint = format!("{}/api/v1/agents/{}", self.get_api_endpoint(), agent.id);
                let _ = tokio::spawn(async move {
                    let _ = client.post(&endpoint).send().await;
                });
            }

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
        debug!("Deleting OpenClaw agent: {}", instance_id.unique_id());

        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.get(&instance_id.runtime_instance_id) {
            if agent.status.phase == AgentRuntimePhase::Running {
                return Err(anyhow::anyhow!(
                    "Cannot delete running agent. Stop it first."
                ));
            }

            // Clean up workspace
            let workspace = agent.workspace.clone();
            tokio::spawn(async move {
                if std::path::Path::new(&workspace).exists() {
                    let _ = tokio::fs::remove_dir_all(workspace).await;
                }
            });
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

        let has_binary = self.verify_claw_binary().await;
        let has_api = self.verify_claw_api().await;
        let healthy = has_binary || has_api;

        Ok(RuntimeHealthStatus {
            healthy,
            message: Some(format!(
                "Binary: {}, API: {}",
                if has_binary { "available" } else { "not found" },
                if has_api {
                    "available"
                } else {
                    "not reachable"
                }
            )),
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
                "default".to_string(),
                "claude-3-5-sonnet".to_string(),
                "gpt-4o".to_string(),
                "llama-3".to_string(),
            ],
            supported_tool_types: vec![
                "file".to_string(),
                "shell".to_string(),
                "http".to_string(),
                "memory".to_string(),
                "custom".to_string(),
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
                    if let Some(str_val) = value.as_str() {
                        agent.claw_config.insert(key.clone(), str_val.to_string());
                    }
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

/// OpenClaw Runtime Factory
pub struct OpenClawRuntimeFactory;

#[async_trait]
impl AgentRuntimeFactory for OpenClawRuntimeFactory {
    async fn create(&self, config: RuntimeConfig) -> Result<Box<dyn AgentRuntime>> {
        Ok(Box::new(OpenClawRuntime::new(config)))
    }

    fn runtime_type(&self) -> RuntimeType {
        RuntimeType::OpenClaw
    }

    fn validate_config(&self, config: &RuntimeConfig) -> Result<()> {
        if config.runtime_type != RuntimeType::OpenClaw {
            return Err(anyhow::anyhow!(
                "Invalid runtime type for OpenClaw Runtime Factory"
            ));
        }
        Ok(())
    }
}
