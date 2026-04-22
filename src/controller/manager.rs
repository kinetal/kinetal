use anyhow::{Context, Result};
use tokio::time::{interval, Duration};
use tracing::{info, debug, warn, error};

use super::config::ControllerConfig;
use super::controllers::{deployment_controller::DeploymentController, replicaset_controller::ReplicaSetController};
use crate::Client;

/// ControllerManager manages all controllers and runs reconciliation loops
pub struct ControllerManager {
    config: ControllerConfig,
    client: Client,
    deployment_controller: DeploymentController,
    replicaset_controller: ReplicaSetController,
}

impl ControllerManager {
    pub async fn new(config: ControllerConfig) -> Result<Self> {
        let client = Client::with_endpoints(config.etcd_endpoints.clone()).await?;

        Ok(Self {
            config,
            client: client.clone(),
            deployment_controller: DeploymentController::new(client.clone()),
            replicaset_controller: ReplicaSetController::new(client.clone()),
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        info!("Starting controller reconciliation loop (interval: {}s)", self.config.reconcile_interval_secs);

        let mut ticker = interval(Duration::from_secs(self.config.reconcile_interval_secs));

        loop {
            ticker.tick().await;
            if let Err(e) = self.reconcile().await {
                error!("Reconciliation error: {:?}", e);
            }
        }
    }

    async fn reconcile(&self) -> Result<()> {
        debug!("Reconciling resources");

        // Reconcile deployments
        if let Err(e) = self.deployment_controller.reconcile_all().await {
            warn!("Failed to reconcile deployments: {:?}", e);
        }

        // Reconcile replica sets
        if let Err(e) = self.replicaset_controller.reconcile_all().await {
            warn!("Failed to reconcile replica sets: {:?}", e);
        }

        // Reconcile pods
        self.reconcile_pods().await?;

        Ok(())
    }

    /// Reconcile pod states
    async fn reconcile_pods(&self) -> Result<()> {
        use crate::{AgentPod, AgentPodPhase};

        let pods: Vec<AgentPod> = self.client.list("agentpods", "default").await?;

        for pod in pods {
            // Update pod status based on conditions
            if let Some(ref status) = pod.status {
                // Check if all agents are ready
                let all_agents_ready = status.agent_statuses.iter()
                    .all(|a| a.ready.unwrap_or(false));

                let new_phase = if all_agents_ready {
                    AgentPodPhase::Running
                } else {
                    AgentPodPhase::Pending
                };

                // Update phase if changed
                if status.phase != new_phase {
                    let mut updated_pod = pod.clone();
                    updated_pod.status = Some(status.clone());
                    updated_pod.status.as_mut().unwrap().phase = new_phase;

                    if let Err(e) = self.client.update("agentpods", &updated_pod).await {
                        warn!("Failed to update pod {} status: {:?}", pod.metadata.name, e);
                    }
                }
            }
        }

        Ok(())
    }
}