use anyhow::{Context, Result};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn, error};

use crate::{AgentPod, AgentPodPhase, AgentSpec, AgentPhase, AgentPodStatus, AgentStatus, ObjectMeta};
use crate::constants::defaults;

/// AgentManager manages the lifecycle of AI agents on a node
#[derive(Clone)]
pub struct AgentManager {
    max_agents: i32,
    agents: Arc<RwLock<HashMap<String, RunningAgent>>>,
}

impl AgentManager {
    pub fn new(max_agents: i32) -> Self {
        Self {
            max_agents,
            agents: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Start a pod by creating all its agents
    pub async fn start_pod(&self, pod: &AgentPod) -> Result<()> {
        info!("Starting pod with {} agents", pod.spec.agents.len());

        let mut agents = self.agents.write().await;

        // Check if we have capacity
        let current_count = agents.len() as i32;
        if current_count + pod.spec.agents.len() as i32 > self.max_agents {
            return Err(anyhow::anyhow!(
                "Not enough agent capacity. Current: {}, Required: {}, Max: {}",
                current_count, pod.spec.agents.len(), self.max_agents
            ));
        }

        // Start each agent in the pod
        for agent_spec in &pod.spec.agents {
            let running_agent = RunningAgent {
                pod_name: pod.metadata.name.clone(),
                agent_name: agent_spec.name.clone(),
                spec: agent_spec.clone(),
                phase: AgentPhase::Pending,
                started_at: chrono::Utc::now().timestamp(),
                last_activity: None,
            };

            let agent_id = format!("{}/{}", pod.metadata.name, agent_spec.name);
            agents.insert(agent_id, running_agent);

            info!("Started agent {} in pod {}", agent_spec.name, pod.metadata.name);
        }

        Ok(())
    }

    /// Stop a pod by terminating all its agents
    pub async fn stop_pod(&self, pod: &AgentPod) -> Result<()> {
        info!("Stopping pod {}", pod.metadata.name);

        let mut agents = self.agents.write().await;

        // Remove all agents belonging to this pod
        let keys_to_remove: Vec<String> = agents.keys()
            .filter(|k| k.starts_with(&format!("{}/", pod.metadata.name)))
            .cloned()
            .collect();

        for key in keys_to_remove {
            agents.remove(&key);
            info!("Stopped agent for pod {}", pod.metadata.name);
        }

        Ok(())
    }

    /// Update agent status based on activity
    pub async fn update_agent_status(&self, pod_name: &str, agent_name: &str, phase: AgentPhase, message: Option<String>) -> Result<()> {
        let agent_id = format!("{}/{}", pod_name, agent_name);
        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.get_mut(&agent_id) {
            agent.phase = phase;
            agent.last_activity = Some(chrono::Utc::now().timestamp());
            debug!("Updated agent {} status to {:?}", agent_id, phase);
        }

        Ok(())
    }

    /// Get status for all agents in a pod
    pub async fn get_pod_status(&self, pod: &AgentPod) -> AgentPodStatus {
        let agents = self.agents.read().await;

        let mut agent_statuses = Vec::new();
        let mut pod_phase = AgentPodPhase::Running;

        for agent_spec in &pod.spec.agents {
            let agent_id = format!("{}/{}", pod.metadata.name, agent_spec.name);
            let agent_status = agents.get(&agent_id);

            let status = match agent_status {
                Some(running) => AgentStatus {
                    name: agent_spec.name.clone(),
                    phase: running.phase,
                    last_activity: running.last_activity,
                    message: None,
                    ready: Some(matches!(running.phase, AgentPhase::Running)),
                },
                None => AgentStatus {
                    name: agent_spec.name.clone(),
                    phase: AgentPhase::Pending,
                    last_activity: None,
                    message: Some("Agent not started".to_string()),
                    ready: Some(false),
                },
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
        self.agents.read().await.len() as i32
    }

    /// Check if there's capacity for additional agents
    pub async fn has_capacity(&self, count: i32) -> bool {
        self.agent_count().await + count <= self.max_agents
    }
}

/// Represents a running agent instance
#[derive(Debug, Clone)]
struct RunningAgent {
    pod_name: String,
    agent_name: String,
    spec: AgentSpec,
    phase: AgentPhase,
    started_at: i64,
    last_activity: Option<i64>,
}

/// AgentRuntime handles the actual execution of agents
pub struct AgentRuntime {
    max_concurrent: usize,
}

impl AgentRuntime {
    pub fn new(max_concurrent: usize) -> Self {
        Self { max_concurrent }
    }

    /// Execute an agent with the given configuration
    pub async fn execute(&self, agent_spec: &AgentSpec) -> Result<AgentPhase> {
        info!("Executing agent: {} with image: {}", agent_spec.name, agent_spec.image);

        // Parse agent image and configuration
        // In a real implementation, this would:
        // 1. Load the agent from the specified image/module
        // 2. Initialize memory based on spec.memory configuration
        // 3. Setup tools as specified in spec.tools
        // 4. Connect to LLM as configured in spec.llm_config
        // 5. Start the agent execution loop

        // Simulate agent startup
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        debug!("Agent {} execution started", agent_spec.name);

        Ok(AgentPhase::Running)
    }

    /// Stop an executing agent
    pub async fn stop(&self, pod_name: &str, agent_name: &str) -> Result<()> {
        info!("Stopping agent {}/{}", pod_name, agent_name);

        // Send termination signal to the agent
        // Wait for graceful shutdown

        Ok(())
    }
}

impl Default for AgentRuntime {
    fn default() -> Self {
        Self::new(10)
    }
}