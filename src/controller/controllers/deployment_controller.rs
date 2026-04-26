use anyhow::{Context, Result};
use chrono::Utc;
use tracing::{debug, error, info, warn};

use crate::{
    AgentDeployment, AgentDeploymentSpec, AgentDeploymentStatus, AgentPodSpec,
    AgentPodTemplateSpec, AgentReplicaSet, AgentReplicaSetSpec, Client, LabelSelector, ObjectMeta,
};

/// DeploymentController manages the lifecycle of AgentDeployments
pub struct DeploymentController {
    client: Client,
}

impl DeploymentController {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Reconcile all deployments
    pub async fn reconcile_all(&self) -> Result<()> {
        let deployments: Vec<AgentDeployment> = self.client.list_all("agentdeployments").await?;

        for deployment in deployments {
            if let Err(e) = self.reconcile_one(&deployment).await {
                warn!(
                    "Failed to reconcile deployment {}: {:?}",
                    deployment.metadata.name, e
                );
            }
        }

        Ok(())
    }

    /// Reconcile a single deployment
    async fn reconcile_one(&self, deployment: &AgentDeployment) -> Result<()> {
        debug!("Reconciling deployment {}", deployment.metadata.name);

        // Skip if deployment is paused
        if deployment.spec.paused {
            debug!(
                "Deployment {} is paused, skipping",
                deployment.metadata.name
            );
            return Ok(());
        }

        // Get or create replica set for this deployment
        let rs = self.get_or_create_replica_set(deployment).await?;

        // Update deployment status
        self.update_deployment_status(deployment, &rs).await?;

        Ok(())
    }

    /// Get the current replica set or create a new one
    async fn get_or_create_replica_set(
        &self,
        deployment: &AgentDeployment,
    ) -> Result<AgentReplicaSet> {
        let selector = &deployment.spec.selector;

        // Find existing replica sets matching the selector
        let replica_sets: Vec<AgentReplicaSet> = self.client.list_all("agentreplicasets").await?;

        let matching_rs: Vec<&AgentReplicaSet> = replica_sets
            .iter()
            .filter(|rs| self.matches_selector(&rs.metadata.labels, selector))
            .filter(|rs| {
                rs.metadata.owner_references.iter().any(|owner| {
                    deployment
                        .metadata
                        .uid
                        .as_ref()
                        .map(|uid| owner.uid == *uid)
                        .unwrap_or(false)
                })
            })
            .collect();

        // If we have a matching replica set, return it
        if let Some(rs) = matching_rs.first() {
            return Ok((*rs).clone());
        }

        // Otherwise, create a new replica set
        self.create_replica_set(deployment).await
    }

    /// Create a new replica set for the deployment
    async fn create_replica_set(&self, deployment: &AgentDeployment) -> Result<AgentReplicaSet> {
        let rs_name = format!("{}-{}", deployment.metadata.name, self.generate_revision());
        let uid = uuid::Uuid::new_v4().to_string();

        let rs = AgentReplicaSet::new(
            ObjectMeta {
                name: rs_name.clone(),
                namespace: deployment.metadata.namespace.clone(),
                uid: Some(uid),
                labels: deployment.spec.selector.match_labels.clone(),
                owner_references: vec![crate::OwnerReference {
                    api_version: "kinetal.io/v1".to_string(),
                    kind: "AgentDeployment".to_string(),
                    name: deployment.metadata.name.clone(),
                    uid: deployment.metadata.uid.clone().unwrap_or_default(),
                    controller: true,
                    block_owner_deletion: true,
                }],
                ..Default::default()
            },
            AgentReplicaSetSpec {
                replicas: deployment.spec.replicas,
                min_ready_seconds: deployment.spec.min_ready_seconds,
                selector: deployment.spec.selector.clone(),
                template: deployment.spec.template.clone(),
            },
        );

        self.client
            .create("agentreplicasets", &rs)
            .await
            .context("Failed to create replica set")?;

        info!(
            "Created replica set {} for deployment {}",
            rs_name, deployment.metadata.name
        );

        Ok(rs)
    }

    /// Update deployment status based on replica set status
    async fn update_deployment_status(
        &self,
        deployment: &AgentDeployment,
        rs: &AgentReplicaSet,
    ) -> Result<()> {
        let current_status = deployment.status.clone().unwrap_or_default();

        let new_status = AgentDeploymentStatus {
            observed_generation: current_status.observed_generation + 1,
            replicas: rs.status.as_ref().map(|s| s.replicas).unwrap_or(0),
            updated_replicas: rs
                .status
                .as_ref()
                .map(|s| s.fully_labeled_replicas)
                .unwrap_or(0),
            ready_replicas: rs.status.as_ref().map(|s| s.ready_replicas).unwrap_or(0),
            available_replicas: rs
                .status
                .as_ref()
                .map(|s| s.available_replicas)
                .unwrap_or(0),
            unavailable_replicas: rs
                .status
                .as_ref()
                .map(|s| s.replicas - s.available_replicas)
                .unwrap_or(0),
            current_revision: Some(format!(
                "{}-{}",
                deployment.metadata.name,
                current_status.observed_generation + 1
            )),
            ..current_status
        };

        let mut updated_deployment = deployment.clone();
        updated_deployment.status = Some(new_status);

        self.client
            .update("agentdeployments", &updated_deployment)
            .await
            .context("Failed to update deployment status")?;

        Ok(())
    }

    /// Check if labels match the selector
    fn matches_selector(
        &self,
        labels: &std::collections::BTreeMap<String, String>,
        selector: &LabelSelector,
    ) -> bool {
        selector.matches(labels)
    }

    /// Generate a revision number
    fn generate_revision(&self) -> i64 {
        Utc::now().timestamp()
    }
}
