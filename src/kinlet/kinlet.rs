use anyhow::{Context, Result};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use tracing::{info, debug, warn, error};

use super::config::KinletConfig;
use super::agent::AgentManager;
use crate::{Client, KinNode, KinNodeSpec, KinNodeStatus, KinNodePhase, NodeResources, ObjectMeta, AgentPod, WatchEventType};

pub struct Kinlet {
    config: KinletConfig,
    node_name: String,
    api_client: Client,
    agent_manager: AgentManager,
    running: Arc<RwLock<bool>>,
}

impl Kinlet {
    pub async fn new(config: KinletConfig) -> Result<Self> {
        let node_name = config.node_name.clone();
        let api_client = Client::with_endpoints(config.etcd_endpoints.clone()).await?;
        let agent_manager = AgentManager::new(config.max_agents);

        info!("Initialized Kinlet for node: {}", node_name);

        Ok(Self {
            config,
            node_name,
            api_client,
            agent_manager,
            running: Arc::new(RwLock::new(false)),
        })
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

        tokio::spawn(async move {
            let mut ticker = interval(heartbeat_interval);
            loop {
                ticker.tick().await;
                if !*running.read().await {
                    break;
                }

                if let Err(e) = Self::send_heartbeat(&api_client, &node_name).await {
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

        let mut node = KinNode::new(
            ObjectMeta::new(self.node_name.clone(), "default"),
            KinNodeSpec::default(),
        );

        // Set node status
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

        self.api_client.create("kinnodes", &node).await
            .context("Failed to register node")?;

        info!("Node registered successfully");
        Ok(())
    }

    async fn send_heartbeat(client: &Client, node_name: &str) -> Result<()> {
        debug!("Sending heartbeat for node: {}", node_name);

        let mut node = match client.get::<KinNode>("kinnodes", "default", node_name).await {
            Ok(n) => n,
            Err(_) => return Ok(()), // Node doesn't exist yet
        };

        // Update last heartbeat
        if let Some(ref mut status) = node.status {
            status.last_heartbeat = Some(chrono::Utc::now().timestamp());
        }

        client.update("kinnodes", &node).await
            .context("Failed to update node heartbeat")?;

        Ok(())
    }

    async fn watch_pods(&self) -> Result<()> {
        info!("Watching pods for node: {}", self.node_name);

        let endpoints = self.api_client.endpoints();
        let mut stream = self.api_client.watch("agentpods", "default").await;

        use futures_util::StreamExt;
        while let Some(event_result) = stream.next().await {
            match event_result {
                Ok(event) => {
                    debug!("Received watch event: {:?} for {}", event.event_type, event.key);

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
            // For delete events, we don't have a value, fetch the pod to get metadata
            // or return None and handle deletion differently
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
                // Pod was created or modified
                info!("Processing pod {} (assigned to this node)", pod.metadata.name);
                self.sync_pod(&mut pod).await?;
            }
            WatchEventType::Deleted => {
                // Pod was deleted - handle via key instead of full pod
                // Note: For delete events, pod might not have full spec
                info!("Pod {} deleted", pod.metadata.name);
                if let Err(e) = self.agent_manager.stop_pod(&pod).await {
                    warn!("Failed to stop pod {}: {:?}", pod.metadata.name, e);
                }
            }
        }
        Ok(())
    }

    /// Sync a pod's state
    async fn sync_pod(&mut self, pod: &mut AgentPod) -> Result<()> {
        // Start the pod's agents
        if let Err(e) = self.agent_manager.start_pod(pod).await {
            warn!("Failed to start pod {}: {:?}", pod.metadata.name, e);
            pod.status = Some(pod.status.clone().unwrap_or_default());
            pod.status.as_mut().unwrap().message = Some(e.to_string());
        } else {
            // Get and update pod status
            pod.status = Some(self.agent_manager.get_pod_status(pod).await);
        }

        // Update pod status in etcd
        self.api_client.update("agentpods", pod).await
            .context("Failed to update pod status")?;

        Ok(())
    }

    pub async fn shutdown(&self) {
        info!("Shutting down kinlet");
        *self.running.write().await = false;
    }
}