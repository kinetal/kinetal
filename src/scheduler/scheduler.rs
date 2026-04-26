use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{Duration, interval};
use tracing::{debug, error, info, warn};

use super::config::SchedulerConfig;
use crate::{AgentPod, AgentPodPhase, Client, KinNode, KinNodePhase, ObjectMeta};

/// Scheduler manages the scheduling of AgentPods to KinNodes
pub struct Scheduler {
    config: SchedulerConfig,
    client: Client,
    pending_queue: Arc<RwLock<Vec<String>>>,
}

impl Scheduler {
    pub async fn new(config: SchedulerConfig) -> Result<Self> {
        let client = Client::with_endpoints(config.etcd_endpoints.clone()).await?;

        Ok(Self {
            config,
            client,
            pending_queue: Arc::new(RwLock::new(Vec::new())),
        })
    }

    pub async fn run(&self) -> Result<()> {
        info!(
            "Starting scheduler with scheduling interval: {}s",
            self.config.scheduling_interval_secs
        );

        let client = self.client.clone();
        let mut ticker = interval(Duration::from_secs(self.config.scheduling_interval_secs));

        loop {
            ticker.tick().await;
            if let Err(e) = Self::schedule_pending_pods(&client).await {
                error!("Failed to schedule pending pods: {:?}", e);
            }
        }
    }

    async fn schedule_pending_pods(client: &Client) -> Result<()> {
        debug!("Scheduling pending pods");

        // Get all pending pods
        let pods: Vec<AgentPod> = client.list_all("agentpods").await?;
        let pending_pods: Vec<&AgentPod> = pods
            .iter()
            .filter(|p| {
                p.status
                    .as_ref()
                    .map(|s| s.phase == AgentPodPhase::Pending)
                    .unwrap_or(true)
            })
            .filter(|p| p.spec.node_name.is_none())
            .collect();

        if pending_pods.is_empty() {
            debug!("No pending pods to schedule");
            return Ok(());
        }

        debug!("Found {} pending pods to schedule", pending_pods.len());

        // Get all healthy nodes
        let nodes: Vec<KinNode> = client.list_all("kinnodes").await?;
        let healthy_nodes: Vec<&KinNode> = nodes
            .iter()
            .filter(|n| {
                n.status
                    .as_ref()
                    .map(|s| s.phase == KinNodePhase::Running && !n.spec.unschedulable)
                    .unwrap_or(false)
            })
            .collect();

        if healthy_nodes.is_empty() {
            warn!("No healthy nodes available for scheduling");
            return Ok(());
        }

        debug!("Found {} healthy nodes for scheduling", healthy_nodes.len());

        // Schedule each pending pod
        for pod in pending_pods {
            match Self::bind_pod_to_node(client, pod, &healthy_nodes).await {
                Ok(node_name) => {
                    info!(
                        "Successfully scheduled pod {} to node {}",
                        pod.metadata.name, node_name
                    );
                }
                Err(e) => {
                    warn!("Failed to schedule pod {}: {:?}", pod.metadata.name, e);
                }
            }
        }

        Ok(())
    }

    /// Bind a pod to a suitable node using predicates and priorities
    async fn bind_pod_to_node(
        client: &Client,
        pod: &AgentPod,
        nodes: &[&KinNode],
    ) -> Result<String> {
        // Step 1: Filter nodes using predicates
        let filtered_nodes: Vec<&KinNode> = nodes
            .iter()
            .copied()
            .filter(|node| Self::predicates(pod, node))
            .collect();

        if filtered_nodes.is_empty() {
            return Err(anyhow::anyhow!("No nodes satisfy predicates for pod"));
        }

        // Step 2: Score nodes using priorities
        let mut scored_nodes: Vec<(&KinNode, i64)> = filtered_nodes
            .iter()
            .map(|node| (*node, Self::priorities(pod, node)))
            .collect();

        // Sort by score (highest first)
        scored_nodes.sort_by(|a, b| b.1.cmp(&a.1));

        // Select the best node
        let selected_node = scored_nodes[0].0;

        // Step 3: Update pod with node assignment
        let mut scheduled_pod = pod.clone();
        scheduled_pod.spec.node_name = Some(selected_node.metadata.name.clone());
        scheduled_pod.status = Some(pod.status.clone().unwrap_or_default());

        client.update("agentpods", &scheduled_pod).await?;

        Ok(selected_node.metadata.name.clone())
    }

    /// Predicates: Filter out nodes that don't satisfy requirements
    fn predicates(pod: &AgentPod, node: &KinNode) -> bool {
        // Check node selector
        for (key, value) in &pod.spec.node_selector {
            match node.spec.labels.get(key) {
                Some(node_value) if node_value == value => continue,
                _ => return false,
            }
        }

        // Check taints and tolerations
        for taint in &node.spec.taints {
            let tolerates = pod.spec.tolerations.iter().any(|toleration| {
                toleration.key == taint.key
                    && (toleration.value.is_none()
                        || toleration.value.as_deref() == Some(&taint.value))
            });
            if !tolerates {
                return false;
            }
        }

        // Check node affinity
        if let Some(ref affinity) = pod.spec.affinity {
            if let Some(ref node_affinity) = affinity.node_affinity {
                if let Some(ref required) = node_affinity.required {
                    if !Self::match_node_selector(node, required) {
                        return false;
                    }
                }
            }
        }

        // Check if node has capacity for the pod
        if let Some(ref node_status) = node.status {
            if let Some(ref capacity) = node_status.capacity {
                // Check max agents limit
                if let Some(ref pod_resources) = pod.spec.resources {
                    if let Some(ref requests) = pod_resources.requests {
                        if let Some(ref gpu_request) = requests.gpu {
                            if capacity.gpu.is_none() {
                                return false;
                            }
                        }
                    }
                }
            }
        }

        true
    }

    /// Priorities: Score each node (higher is better)
    fn priorities(pod: &AgentPod, node: &KinNode) -> i64 {
        let mut score: i64 = 100;

        // Prefer nodes with fewer pods (load balancing)
        if let Some(ref status) = node.status {
            let pod_count = status.pods.len() as i64;
            score -= pod_count;
        }

        // Prefer nodes that match specific labels
        for (key, value) in &pod.spec.node_selector {
            if node.spec.labels.get(key) == Some(value) {
                score += 10;
            }
        }

        // Prefer nodes with GPU if the pod requests it
        if let Some(ref resources) = pod.spec.resources {
            if let Some(ref requests) = resources.requests {
                if requests.gpu.is_some() {
                    if let Some(ref status) = node.status {
                        if status
                            .capacity
                            .as_ref()
                            .and_then(|c| c.gpu.as_ref())
                            .is_some()
                        {
                            score += 20;
                        }
                    }
                }
            }
        }

        score
    }

    /// Check if node matches the selector requirements
    fn match_node_selector(node: &KinNode, selector: &crate::NodeSelector) -> bool {
        if selector.node_selector_terms.is_empty() {
            return true;
        }

        selector.node_selector_terms.iter().any(|term| {
            term.match_expressions.iter().all(|req| {
                let label_value = node.spec.labels.get(&req.key);
                match req.operator.as_str() {
                    "In" => label_value.map(|v| req.values.contains(v)).unwrap_or(false),
                    "NotIn" => label_value.map(|v| !req.values.contains(v)).unwrap_or(true),
                    "Exists" => label_value.is_some(),
                    "DoesNotExist" => label_value.is_none(),
                    _ => false,
                }
            })
        })
    }
}
