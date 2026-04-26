use anyhow::{Context, Result};
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::{
    AgentPod, AgentPodPhase, AgentPodStatus, AgentReplicaSet, AgentReplicaSetSpec,
    AgentReplicaSetStatus, Client, LabelSelector, ObjectMeta,
};

/// ReplicaSetController manages the lifecycle of AgentReplicaSets
pub struct ReplicaSetController {
    client: Client,
}

impl ReplicaSetController {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Reconcile all replica sets
    pub async fn reconcile_all(&self) -> Result<()> {
        let replica_sets: Vec<AgentReplicaSet> = self.client.list_all("agentreplicasets").await?;

        for rs in replica_sets {
            if let Err(e) = self.reconcile_one(&rs).await {
                warn!(
                    "Failed to reconcile replica set {}: {:?}",
                    rs.metadata.name, e
                );
            }
        }

        Ok(())
    }

    /// Reconcile a single replica set
    async fn reconcile_one(&self, rs: &AgentReplicaSet) -> Result<()> {
        debug!("Reconciling replica set {}", rs.metadata.name);

        // Get all pods matching the selector
        let pods = self.get_matching_pods(rs).await?;

        // Calculate desired and actual replica counts
        let desired_replicas = rs.spec.replicas;
        let actual_replicas = pods.len() as i32;
        let ready_replicas = pods
            .iter()
            .filter(|p| {
                p.status
                    .as_ref()
                    .map(|s| s.phase == AgentPodPhase::Running)
                    .unwrap_or(false)
            })
            .count() as i32;

        debug!(
            "ReplicaSet {} - Desired: {}, Actual: {}, Ready: {}",
            rs.metadata.name, desired_replicas, actual_replicas, ready_replicas
        );

        // Scale up or down as needed
        if actual_replicas < desired_replicas {
            self.scale_up(rs, desired_replicas - actual_replicas)
                .await?;
        } else if actual_replicas > desired_replicas {
            self.scale_down(&pods, actual_replicas - desired_replicas)
                .await?;
        }

        // Update replica set status
        self.update_replica_set_status(rs, actual_replicas, ready_replicas)
            .await?;

        Ok(())
    }

    /// Get all pods matching the replica set's selector
    async fn get_matching_pods(&self, rs: &AgentReplicaSet) -> Result<Vec<AgentPod>> {
        let all_pods: Vec<AgentPod> = self.client.list_all("agentpods").await?;

        let matching_pods: Vec<AgentPod> = all_pods
            .into_iter()
            .filter(|pod| {
                // Check if pod belongs to this replica set via owner reference
                pod.metadata.owner_references.iter().any(|owner| {
                    owner.kind == "AgentReplicaSet"
                        && rs
                            .metadata
                            .uid
                            .as_ref()
                            .map(|uid| owner.uid == *uid)
                            .unwrap_or(false)
                })
            })
            .collect();

        Ok(matching_pods)
    }

    /// Scale up by creating new pods
    async fn scale_up(&self, rs: &AgentReplicaSet, count: i32) -> Result<()> {
        info!(
            "Scaling up replica set {} by {} pods",
            rs.metadata.name, count
        );

        for i in 0..count {
            let uid = Uuid::new_v4().simple().to_string();
            let pod_name = format!("{}-{}-{}", rs.metadata.name, &uid[..8], i);

            let pod = AgentPod::new(
                ObjectMeta {
                    name: pod_name.clone(),
                    namespace: rs.metadata.namespace.clone(),
                    uid: Some(Uuid::new_v4().to_string()),
                    labels: rs.metadata.labels.clone(),
                    owner_references: vec![crate::OwnerReference {
                        api_version: "kinetal.io/v1".to_string(),
                        kind: "AgentReplicaSet".to_string(),
                        name: rs.metadata.name.clone(),
                        uid: rs.metadata.uid.clone().unwrap_or_default(),
                        controller: true,
                        block_owner_deletion: true,
                    }],
                    ..Default::default()
                },
                rs.spec.template.spec.clone(),
            );

            self.client
                .create("agentpods", &pod)
                .await
                .context(format!("Failed to create pod {}", pod_name))?;

            info!(
                "Created pod {} for replica set {}",
                pod_name, rs.metadata.name
            );
        }

        Ok(())
    }

    /// Scale down by deleting excess pods
    async fn scale_down(&self, pods: &[AgentPod], count: i32) -> Result<()> {
        info!("Scaling down by deleting {} pods", count);

        // Sort pods by creation time, delete oldest first
        let mut sorted_pods = pods.to_vec();
        sorted_pods.sort_by(|a, b| {
            a.metadata
                .creation_timestamp
                .cmp(&b.metadata.creation_timestamp)
        });

        for pod in sorted_pods.iter().take(count as usize) {
            self.client
                .delete("agentpods", &pod.metadata.namespace, &pod.metadata.name)
                .await
                .context(format!("Failed to delete pod {}", pod.metadata.name))?;

            info!("Deleted pod {} during scale down", pod.metadata.name);
        }

        Ok(())
    }

    /// Update replica set status
    async fn update_replica_set_status(
        &self,
        rs: &AgentReplicaSet,
        replicas: i32,
        ready_replicas: i32,
    ) -> Result<()> {
        let current_status = rs.status.clone().unwrap_or_default();

        let new_status = AgentReplicaSetStatus {
            replicas,
            fully_labeled_replicas: replicas,
            ready_replicas,
            available_replicas: ready_replicas,
            observed_generation: current_status.observed_generation + 1,
            ..current_status
        };

        let mut updated_rs = rs.clone();
        updated_rs.status = Some(new_status);

        self.client
            .update("agentreplicasets", &updated_rs)
            .await
            .context("Failed to update replica set status")?;

        Ok(())
    }
}
