use anyhow::{Context, Result};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

use crate::constants::defaults;
use crate::{
    ObjectMeta,
    apis::agent_pod::{
        AgentPhase, AgentPod, AgentPodPhase, AgentPodStatus, AgentSpec, AgentStatus,
    },
    ari::{
        AgentCreateRequest, AgentExecuteRequest, AgentExecuteResponse, AgentInstanceId,
        AgentRuntimePhase, AgentStopRequest, AgentStreamEvent, LlmConfig, MemoryConfig,
        RuntimeConfig, RuntimeService, RuntimeType, ToolConfig,
    },
};

/// AgentManager manages the lifecycle of AI agents on a node using ARI
#[derive(Clone)]
pub struct AgentManager {
    max_agents: i32,
    runtime_service: Arc<RuntimeService>,
    agent_instances: Arc<RwLock<HashMap<String, AgentInstance>>>,
}

/// AgentInstance tracks a running agent
#[derive(Debug, Clone)]
struct AgentInstance {
    pod_name: String,
    agent_name: String,
    spec: AgentSpec,
    instance_id: AgentInstanceId,
    phase: AgentPhase,
    started_at: i64,
    last_activity: Option<i64>,
}

impl AgentManager {
    /// Create a new AgentManager with the given runtime service
    pub fn new(max_agents: i32, runtime_service: RuntimeService) -> Self {
        Self {
            max_agents,
            runtime_service: Arc::new(runtime_service),
            agent_instances: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Start a pod by creating all its agents using ARI
    pub async fn start_pod(&self, pod: &AgentPod) -> Result<()> {
        info!(
            "Starting pod with {} agents using ARI",
            pod.spec.agents.len()
        );

        let mut agent_instances = self.agent_instances.write().await;

        // Check if we have capacity
        let current_count = agent_instances.len() as i32;
        if current_count + pod.spec.agents.len() as i32 > self.max_agents {
            return Err(anyhow::anyhow!(
                "Not enough agent capacity. Current: {}, Required: {}, Max: {}",
                current_count,
                pod.spec.agents.len(),
                self.max_agents
            ));
        }

        // Start each agent in the pod using ARI
        for agent_spec in &pod.spec.agents {
            let agent_key = format!("{}/{}", pod.metadata.name, agent_spec.name);

            // Determine runtime type from image or use default
            let runtime_type = Self::parse_runtime_from_image(&agent_spec.image)
                .unwrap_or_else(|| self.runtime_service.default_runtime());

            // Create ARI request
            let runtime_config = self
                .build_runtime_config(runtime_type, agent_spec, pod)
                .await?;

            let create_request = AgentCreateRequest {
                pod_name: pod.metadata.name.clone(),
                agent_name: agent_spec.name.clone(),
                runtime_config,
                system_prompt: agent_spec.system_prompt.clone(),
                env: agent_spec.env.clone().into_iter().collect(),
                tools: self.build_tool_configs(agent_spec),
                memory_config: self.build_memory_config(agent_spec),
                llm_config: self.build_llm_config(agent_spec),
                user_data: None,
            };

            // Create agent via ARI
            match self.runtime_service.create_agent(create_request).await {
                Ok(response) => {
                    let instance_id = response.instance_id.clone();
                    debug!(
                        "Created ARI agent instance: {}",
                        response.instance_id.unique_id()
                    );

                    let agent_instance = AgentInstance {
                        pod_name: pod.metadata.name.clone(),
                        agent_name: agent_spec.name.clone(),
                        spec: agent_spec.clone(),
                        instance_id,
                        phase: Self::ari_phase_to_agent_phase(response.status.phase),
                        started_at: response
                            .status
                            .started_at
                            .unwrap_or(chrono::Utc::now().timestamp()),
                        last_activity: None,
                    };

                    agent_instances.insert(agent_key, agent_instance);
                    info!(
                        "Started agent {} in pod {} using ARI",
                        agent_spec.name, pod.metadata.name
                    );
                }
                Err(e) => {
                    error!(
                        "Failed to create agent {} via ARI: {:?}",
                        agent_spec.name, e
                    );
                    return Err(e.context(format!("Failed to create agent {}", agent_spec.name)));
                }
            }
        }

        Ok(())
    }

    /// Stop a pod by terminating all its agents via ARI
    pub async fn stop_pod(&self, pod: &AgentPod) -> Result<()> {
        info!("Stopping pod {} via ARI", pod.metadata.name);

        let mut agent_instances = self.agent_instances.write().await;

        // Stop and remove all agents belonging to this pod
        for agent_spec in &pod.spec.agents {
            let agent_key = format!("{}/{}", pod.metadata.name, agent_spec.name);

            if let Some(instance) = agent_instances.get(&agent_key) {
                let stop_request = AgentStopRequest {
                    instance_id: instance.instance_id.clone(),
                    timeout_secs: Some(defaults::DEFAULT_POD_GRACE_PERIOD_SECONDS as u64),
                    force: false,
                };

                // Stop agent via ARI
                if let Err(e) = self.runtime_service.stop_agent(stop_request).await {
                    warn!("Failed to stop agent {} via ARI: {:?}", agent_key, e);
                } else {
                    debug!("Stopped agent {} via ARI", agent_key);
                }

                // Delete agent via ARI
                if let Err(e) = self
                    .runtime_service
                    .delete_agent(&instance.instance_id)
                    .await
                {
                    warn!("Failed to delete agent {} via ARI: {:?}", agent_key, e);
                }
            }

            agent_instances.remove(&agent_key);
        }

        Ok(())
    }

    /// Execute a task on an agent
    pub async fn execute_agent(
        &self,
        pod_name: &str,
        agent_name: &str,
        input: &str,
    ) -> Result<AgentExecuteResponse> {
        let agent_key = format!("{}/{}", pod_name, agent_name);
        let agent_instances = self.agent_instances.read().await;

        let instance = agent_instances
            .get(&agent_key)
            .ok_or_else(|| anyhow::anyhow!("Agent {} not found", agent_key))?;

        let execute_request = AgentExecuteRequest {
            instance_id: instance.instance_id.clone(),
            input: input.to_string(),
            context: None,
            stream: false,
        };

        self.runtime_service.execute_agent(execute_request).await
    }

    /// Execute a task on an agent with streaming
    pub async fn execute_agent_stream(
        &self,
        pod_name: &str,
        agent_name: &str,
        input: &str,
    ) -> Result<impl futures::Stream<Item = Result<AgentStreamEvent>>> {
        let agent_key = format!("{}/{}", pod_name, agent_name);
        let agent_instances = self.agent_instances.read().await;

        let instance = agent_instances
            .get(&agent_key)
            .ok_or_else(|| anyhow::anyhow!("Agent {} not found", agent_key))?;

        let execute_request = AgentExecuteRequest {
            instance_id: instance.instance_id.clone(),
            input: input.to_string(),
            context: None,
            stream: true,
        };

        self.runtime_service
            .execute_agent_stream(execute_request)
            .await
    }

    /// Update agent status based on ARI runtime
    pub async fn update_agent_status(
        &self,
        pod_name: &str,
        agent_name: &str,
        phase: AgentPhase,
        message: Option<String>,
    ) -> Result<()> {
        let agent_key = format!("{}/{}", pod_name, agent_name);
        let mut agent_instances = self.agent_instances.write().await;

        if let Some(instance) = agent_instances.get_mut(&agent_key) {
            instance.phase = phase;
            instance.last_activity = Some(chrono::Utc::now().timestamp());
            debug!("Updated agent {} status to {:?}", agent_key, phase);
        }

        Ok(())
    }

    /// Sync agent status from ARI runtime
    pub async fn sync_agent_status(&self, pod_name: &str, agent_name: &str) -> Result<()> {
        let agent_key = format!("{}/{}", pod_name, agent_name);
        let agent_instances = self.agent_instances.read().await;

        if let Some(instance) = agent_instances.get(&agent_key) {
            match self
                .runtime_service
                .get_agent_status(&instance.instance_id)
                .await
            {
                Ok(status) => {
                    drop(agent_instances);
                    let mut agent_instances = self.agent_instances.write().await;
                    if let Some(instance) = agent_instances.get_mut(&agent_key) {
                        instance.phase = Self::ari_phase_to_agent_phase(status.status.phase);
                        instance.last_activity = Some(chrono::Utc::now().timestamp());
                    }
                }
                Err(e) => {
                    debug!("Failed to get agent status from ARI: {:?}", e);
                }
            }
        }

        Ok(())
    }

    /// Get status for all agents in a pod
    pub async fn get_pod_status(&self, pod: &AgentPod) -> AgentPodStatus {
        let agent_instances = self.agent_instances.read().await;

        let mut agent_statuses = Vec::new();
        let mut pod_phase = AgentPodPhase::Running;

        for agent_spec in &pod.spec.agents {
            let agent_key = format!("{}/{}", pod.metadata.name, agent_spec.name);
            let agent_instance = agent_instances.get(&agent_key);

            // Try to get fresh status from ARI
            let (phase, message, last_activity) = if let Some(instance) = agent_instance {
                if let Ok(status) = self
                    .runtime_service
                    .get_agent_status(&instance.instance_id)
                    .await
                {
                    (
                        Self::ari_phase_to_agent_phase(status.status.phase),
                        status.status.message,
                        status.status.finished_at.or(Some(instance.started_at)),
                    )
                } else {
                    (instance.phase, None, Some(instance.started_at))
                }
            } else {
                (
                    AgentPhase::Pending,
                    Some("Agent not started".to_string()),
                    None,
                )
            };

            let status = AgentStatus {
                name: agent_spec.name.clone(),
                phase,
                last_activity,
                message,
                ready: Some(matches!(phase, AgentPhase::Running)),
            };

            if status.ready != Some(true) {
                pod_phase = AgentPodPhase::Pending;
            }

            agent_statuses.push(status);
        }

        AgentPodStatus {
            phase: pod_phase,
            agent_statuses,
            pod_ip: None,
            node_name: Some(pod.spec.node_name.clone().unwrap_or_default()),
            start_time: Some(chrono::Utc::now().timestamp()),
            ..Default::default()
        }
    }

    /// Get the current number of running agents
    pub async fn agent_count(&self) -> i32 {
        self.agent_instances.read().await.len() as i32
    }

    /// Check if there's capacity for additional agents
    pub async fn has_capacity(&self, count: i32) -> bool {
        self.agent_count().await + count <= self.max_agents
    }

    /// Get the runtime service
    pub fn runtime_service(&self) -> &RuntimeService {
        &self.runtime_service
    }

    // Helper methods

    fn parse_runtime_from_image(image: &str) -> Option<RuntimeType> {
        // Parse runtime type from image format: runtime-name/image:tag
        if let Some(prefix) = image.split('/').next() {
            return RuntimeType::from_str(prefix);
        }
        None
    }

    async fn build_runtime_config(
        &self,
        runtime_type: RuntimeType,
        agent_spec: &AgentSpec,
        pod: &AgentPod,
    ) -> Result<RuntimeConfig> {
        let config = RuntimeConfig {
            runtime_type,
            binary_path: None,  // Use default binary paths
            api_endpoint: None, // Use default API endpoints
            api_key: None,      // Should be configured in secrets/env
            model: agent_spec.llm_config.as_ref().map(|c| c.model.clone()),
            max_concurrent_agents: self.max_agents as usize,
            operation_timeout_secs: defaults::DEFAULT_ACTIVE_DEADLINE_SECONDS as u64,
            runtime_specific: HashMap::new(),
            working_dir: Some(
                format!("/tmp/kinetal/{}/{}", pod.metadata.name, agent_spec.name).into(),
            ),
            memory_limit_mb: agent_spec
                .resources
                .as_ref()
                .and_then(|r| r.requests.as_ref())
                .and_then(|l| l.memory.as_ref())
                .and_then(|s| s.strip_suffix("Mi"))
                .and_then(|n| n.parse().ok()),
            debug: false,
        };

        Ok(config)
    }

    fn build_tool_configs(&self, agent_spec: &AgentSpec) -> Vec<ToolConfig> {
        agent_spec
            .tools
            .iter()
            .map(|t| ToolConfig {
                name: t.name.clone(),
                tool_type: format!("{:?}", t.tool_type).to_lowercase(),
                enabled: true,
                config: t.config.clone().unwrap_or_default().into_iter().collect(),
            })
            .collect()
    }

    fn build_memory_config(&self, agent_spec: &AgentSpec) -> Option<MemoryConfig> {
        agent_spec.memory.as_ref().map(|m| MemoryConfig {
            max_entries: m.max_entries,
            retention_seconds: m.retention_seconds,
            persist: matches!(
                m.memory_type,
                crate::apis::agent_pod::MemoryType::LongTerm
                    | crate::apis::agent_pod::MemoryType::VectorStore
            ),
        })
    }

    fn build_llm_config(&self, agent_spec: &AgentSpec) -> Option<LlmConfig> {
        agent_spec.llm_config.as_ref().map(|c| LlmConfig {
            model: c.model.clone(),
            api_base: c.api_base.clone(),
            temperature: c.temperature,
            max_tokens: c.max_tokens,
            top_p: None,
        })
    }

    fn ari_phase_to_agent_phase(phase: AgentRuntimePhase) -> AgentPhase {
        match phase {
            AgentRuntimePhase::Creating => AgentPhase::Pending,
            AgentRuntimePhase::Pending => AgentPhase::Pending,
            AgentRuntimePhase::Running => AgentPhase::Running,
            AgentRuntimePhase::Terminating => AgentPhase::Terminated,
            AgentRuntimePhase::Terminated => AgentPhase::Terminated,
            AgentRuntimePhase::Succeeded => AgentPhase::Succeeded,
            AgentRuntimePhase::Failed => AgentPhase::Failed,
            AgentRuntimePhase::Unknown => AgentPhase::Waiting,
        }
    }
}

/// AgentRuntime is now replaced by ARI
///
/// This type alias is kept for backward compatibility but will be deprecated.
#[deprecated(note = "Use RuntimeService from the ari module instead")]
pub type AgentRuntime = RuntimeService;
