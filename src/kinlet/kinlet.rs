use anyhow::{Context, Result};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{Duration, interval};
use tracing::{debug, error, info, warn};

use super::agent::AgentManager;
use super::config::KinletConfig;
use crate::{
    AgentPod, Client, KinNode, KinNodePhase, KinNodeSpec, KinNodeStatus, NodeResources, ObjectMeta,
    WatchEventType,
    ari::{
        RuntimeService, claude_code::ClaudeCodeRuntimeFactory, code::CodeRuntimeFactory,
        openclaw::OpenClawRuntimeFactory,
    },
};

pub struct Kinlet {
    config: KinletConfig,
    node_name: String,
    api_client: Client,
    agent_manager: AgentManager,
    runtime_service: Arc<RuntimeService>,
    running: Arc<RwLock<bool>>,
}

impl Kinlet {
    pub async fn new(config: KinletConfig) -> Result<Self> {
        let node_name = config.node_name.clone();
        let api_client = Client::with_endpoints(config.etcd_endpoints.clone()).await?;

        // Initialize ARI Runtime Service
        let runtime_service = if config.enable_ari {
            Self::initialize_runtime_service(&config).await?
        } else {
            // Fallback to non-ARI mode for backward compatibility
            Arc::new(RuntimeService::new(config.default_runtime_type))
        };

        let agent_manager = AgentManager::new(config.max_agents, (*runtime_service).clone());

        info!(
            "Initialized Kinlet for node: {} with ARI support",
            node_name
        );

        Ok(Self {
            config,
            node_name,
            api_client,
            agent_manager,
            runtime_service,
            running: Arc::new(RwLock::new(false)),
        })
    }

    /// Initialize the ARI Runtime Service with all registered runtimes
    async fn initialize_runtime_service(config: &KinletConfig) -> Result<Arc<RuntimeService>> {
        info!("Initializing ARI Runtime Service");

        let runtime_service = RuntimeService::new(config.default_runtime_type);

        // Register all runtime factories
        runtime_service
            .register_factory(Box::new(ClaudeCodeRuntimeFactory))
            .await?;
        runtime_service
            .register_factory(Box::new(CodeRuntimeFactory))
            .await?;
        runtime_service
            .register_factory(Box::new(OpenClawRuntimeFactory))
            .await?;

        // Initialize configured runtimes
        runtime_service
            .initialize_all()
            .await
            .context("Failed to initialize ARI runtimes")?;

        info!(
            "ARI Runtime Service initialized with {} runtimes",
            runtime_service.registered_runtimes().await.len()
        );
        let health_status = runtime_service.health_check_all().await;
        for (runtime_type, health) in health_status {
            match health {
                Ok(status) => {
                    info!(
                        "Runtime {:?}: healthy={}, active_agents={}",
                        runtime_type, status.healthy, status.active_agents
                    );
                }
                Err(e) => {
                    warn!("Runtime {:?}: health check failed: {:?}", runtime_type, e);
                }
            }
        }

        Ok(Arc::new(runtime_service))
    }

    pub async fn run(&mut self) -> Result<()> {
        *self.running.write().await = true;

        // Register node
        self.register_node().await?;

        // Start heartbeat task
        let running = self.running.clone();
        let node_name = self.node_name.clone();
        let api_client = self.api_client.clone();
        let heartbeat_interval = Duration::from_secs(self.config.heartbeat_interval_secs);
        let runtime_service = self.runtime_service.clone();

        tokio::spawn(async move {
            let mut ticker = interval(heartbeat_interval);
            loop {
                ticker.tick().await;
                if !*running.read().await {
                    break;
                }

                if let Err(e) =
                    Self::send_heartbeat(&api_client, &node_name, &runtime_service).await
                {
                    warn!("Failed to send heartbeat: {:?}", e);
                }
            }
        });

        // Watch for pods assigned to this node
        self.watch_pods().await?;

        Ok(())
    }

    async fn register_node(&self) -> Result<()> {
        info!("Registering node: {}", self.node_name);

        // Get runtime info for node status
        let runtime_types = self.runtime_service.registered_runtimes().await;
        let runtimes_info: Vec<String> = runtime_types.iter().map(|t| format!("{:?}", t)).collect();

        let mut node = KinNode::new(
            ObjectMeta::new(self.node_name.clone(), "default"),
            KinNodeSpec::default(),
        );

        // Set node status with runtime information
        node.status = Some(KinNodeStatus {
            phase: KinNodePhase::Running,
            capacity: Some(NodeResources {
                cpu: "4".to_string(),
                memory: "16Gi".to_string(),
                gpu: None,
                max_agents: self.config.max_agents,
            }),
            allocatable: Some(NodeResources {
                cpu: "4".to_string(),
                memory: "16Gi".to_string(),
                gpu: None,
                max_agents: self.config.max_agents,
            }),
            ..Default::default()
        });

        // Add runtime information to node labels
        for runtime in &runtime_types {
            let label_key = format!(
                "kinetal.io/runtime-{}",
                format!("{:?}", runtime).to_lowercase()
            );
            node.metadata.labels.insert(label_key, "true".to_string());
        }

        self.api_client
            .create("kinnodes", &node)
            .await
            .context("Failed to register node")?;

        info!(
            "Node registered successfully with runtimes: {:?}",
            runtimes_info
        );
        Ok(())
    }

    async fn send_heartbeat(
        client: &Client,
        node_name: &str,
        runtime_service: &RuntimeService,
    ) -> Result<()> {
        debug!("Sending heartbeat for node: {}", node_name);

        let mut node = match client
            .get::<KinNode>("kinnodes", "default", node_name)
            .await
        {
            Ok(n) => n,
            Err(_) => return Ok(()), // Node doesn't exist yet
        };

        // Update last heartbeat
        if let Some(ref mut status) = node.status {
            status.last_heartbeat = Some(chrono::Utc::now().timestamp());

            // Update agent count from runtime service
            let all_agents = runtime_service.list_all_agents().await.unwrap_or_default();
            let active_count = all_agents.len() as i32;

            // Update allocatable resources
            if let Some(ref mut allocatable) = status.allocatable {
                allocatable.max_agents = 110_i32.saturating_sub(active_count);
            }
        }

        client
            .update("kinnodes", &node)
            .await
            .context("Failed to update node heartbeat")?;

        Ok(())
    }

    async fn watch_pods(&self) -> Result<()> {
        info!("Watching pods for node: {}", self.node_name);

        let mut stream = self.api_client.watch_all("agentpods").await;

        use futures_util::StreamExt;
        while let Some(event_result) = stream.next().await {
            match event_result {
                Ok(event) => {
                    debug!(
                        "Received watch event: {:?} for {}",
                        event.event_type, event.key
                    );

                    // Process pod event if it's assigned to this node
                    if let Some(pod) = self.get_pod_from_event(&event).await {
                        if pod.spec.node_name.as_ref() == Some(&self.node_name) {
                            self.handle_pod_event(&event.event_type, pod).await?;
                        }
                    }
                }
                Err(e) => {
                    error!("Watch error: {:?}", e);
                    // Try to reconnect after error
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            }
        }

        Ok(())
    }

    /// Extract pod from watch event
    async fn get_pod_from_event(&self, event: &crate::WatchEvent) -> Option<AgentPod> {
        if event.event_type == crate::WatchEventType::Deleted {
            return None;
        }

        match &event.value {
            Some(value) => match serde_json::from_value::<AgentPod>(value.clone()) {
                Ok(pod) => Some(pod),
                Err(e) => {
                    debug!("Failed to parse pod from event: {:?}", e);
                    None
                }
            },
            None => None,
        }
    }

    /// Handle a pod event
    async fn handle_pod_event(&self, event_type: &WatchEventType, mut pod: AgentPod) -> Result<()> {
        match event_type {
            WatchEventType::Added | WatchEventType::Modified => {
                info!(
                    "Processing pod {} (assigned to this node)",
                    pod.metadata.name
                );
                self.sync_pod(&mut pod).await?;
            }
            WatchEventType::Deleted => {
                info!("Pod {} deleted", pod.metadata.name);
                if let Err(e) = self.agent_manager.stop_pod(&pod).await {
                    warn!("Failed to stop pod {}: {:?}", pod.metadata.name, e);
                }
            }
        }
        Ok(())
    }

    /// Sync a pod's state
    async fn sync_pod(&self, pod: &mut AgentPod) -> Result<()> {
        // Start the pod's agents via ARI
        if let Err(e) = self.agent_manager.start_pod(pod).await {
            warn!("Failed to start pod {}: {:?}", pod.metadata.name, e);
            pod.status = Some(pod.status.clone().unwrap_or_default());
            pod.status.as_mut().unwrap().message = Some(e.to_string());
        } else {
            // Sync status from ARI runtimes
            for agent_spec in &pod.spec.agents {
                let _ = self
                    .agent_manager
                    .sync_agent_status(&pod.metadata.name, &agent_spec.name)
                    .await;
            }

            // Get and update pod status
            pod.status = Some(self.agent_manager.get_pod_status(pod).await);
        }

        // Update pod status in etcd
        self.api_client
            .update("agentpods", pod)
            .await
            .context("Failed to update pod status")?;

        Ok(())
    }

    /// Get runtime metrics for monitoring
    pub async fn get_runtime_metrics(&self) -> Result<serde_json::Value> {
        let runtime_types = self.runtime_service.registered_runtimes().await;
        let mut metrics = serde_json::Map::new();

        for runtime_type in runtime_types {
            if let Ok(runtime_metrics) = self.runtime_service.get_metrics(Some(runtime_type)).await
            {
                metrics.insert(
                    format!("{:?}", runtime_type).to_lowercase(),
                    serde_json::to_value(runtime_metrics)?,
                );
            }
        }

        Ok(serde_json::Value::Object(metrics))
    }

    /// Get runtime health status
    pub async fn get_runtime_health(&self) -> Result<serde_json::Value> {
        let health_status = self.runtime_service.health_check_all().await;
        let mut health = serde_json::Map::new();

        for (runtime_type, status) in health_status {
            let status_value = match status {
                Ok(s) => serde_json::json!({
                    "healthy": s.healthy,
                    "message": s.message,
                    "version": s.version,
                    "active_agents": s.active_agents,
                    "capacity_remaining": s.capacity_remaining,
                }),
                Err(e) => serde_json::json!({
                    "healthy": false,
                    "error": e.to_string(),
                }),
            };
            health.insert(format!("{:?}", runtime_type).to_lowercase(), status_value);
        }

        Ok(serde_json::Value::Object(health))
    }

    pub async fn shutdown(&self) {
        info!("Shutting down kinlet");
        *self.running.write().await = false;

        // Shutdown all runtimes
        if let Err(e) = self.runtime_service.shutdown_all().await {
            error!("Error shutting down runtimes: {:?}", e);
        }

        info!("Kinlet shutdown complete");
    }

    /// Get the runtime service reference
    pub fn runtime_service(&self) -> &RuntimeService {
        &self.runtime_service
    }
}
