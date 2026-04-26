use anyhow::{Context, Result};
use chrono::Utc;
use std::collections::HashMap;
use tracing::{debug, info, warn};

use crate::{
    AgentPod, AgentPodPhase, AgentPolicy, AgentWorkflow, AgentWorkflowStatus, Client, ObjectMeta,
    OwnerReference, WorkflowPhase, WorkflowTaskPhase, WorkflowTaskSpec, WorkflowTaskStatus,
};

/// WorkflowController manages AgentWorkflow reconciliation.
pub struct WorkflowController {
    client: Client,
}

impl WorkflowController {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn reconcile_all(&self) -> Result<()> {
        let workflows: Vec<AgentWorkflow> = self.client.list_all("agentworkflows").await?;

        for workflow in workflows {
            if let Err(e) = self.reconcile_one(&workflow).await {
                warn!(
                    "Failed to reconcile workflow {}: {:?}",
                    workflow.metadata.name, e
                );
            }
        }

        Ok(())
    }

    async fn reconcile_one(&self, workflow: &AgentWorkflow) -> Result<()> {
        debug!("Reconciling workflow {}", workflow.metadata.name);

        if workflow.spec.suspend {
            self.update_workflow_status(
                workflow,
                WorkflowPhase::Suspended,
                vec![],
                Some("workflow is suspended".to_string()),
            )
            .await?;
            return Ok(());
        }

        if let Err(e) = workflow.validate() {
            self.update_workflow_status(workflow, WorkflowPhase::Failed, vec![], Some(e))
                .await?;
            return Ok(());
        }

        let policies: Vec<AgentPolicy> = self.client.list_all("agentpolicies").await?;
        let pods: Vec<AgentPod> = self.client.list_all("agentpods").await?;
        let policy = self.resolve_policy(workflow, &policies);
        let retry_limit = policy.map(|p| p.spec.retry_limit).unwrap_or(3).max(0) as u32;
        let retry_backoff_seconds = policy.map(|p| p.spec.retry_backoff_seconds).unwrap_or(10);
        let max_parallelism = workflow
            .spec
            .max_parallelism
            .or(policy.as_ref().and_then(|p| p.spec.max_parallelism));
        let now = Utc::now().timestamp();

        let mut task_statuses = self.current_task_statuses(workflow);
        let mut active_count = task_statuses
            .values()
            .filter(|status| {
                matches!(
                    status.phase,
                    WorkflowTaskPhase::Running | WorkflowTaskPhase::Pending
                )
            })
            .count() as i32;

        for task in &workflow.spec.tasks {
            let deps_ready = self.dependencies_ready(task, &task_statuses);
            let mut status =
                task_statuses
                    .get(&task.name)
                    .cloned()
                    .unwrap_or_else(|| WorkflowTaskStatus {
                        name: task.name.clone(),
                        phase: WorkflowTaskPhase::Pending,
                        pod_name: None,
                        message: None,
                        retry_count: 0,
                        last_attempt_time: None,
                        next_retry_at: None,
                    });

            if matches!(
                status.phase,
                WorkflowTaskPhase::Succeeded | WorkflowTaskPhase::Failed
            ) {
                task_statuses.insert(task.name.clone(), status);
                continue;
            }

            if !deps_ready {
                status.phase = WorkflowTaskPhase::Blocked;
                status.message = Some("waiting for dependencies".to_string());
                task_statuses.insert(task.name.clone(), status);
                continue;
            }

            if let Some(next_retry_at) = status.next_retry_at {
                if now < next_retry_at {
                    status.phase = WorkflowTaskPhase::Pending;
                    status.message = Some(format!("retry backoff active until {}", next_retry_at));
                    task_statuses.insert(task.name.clone(), status);
                    continue;
                }
            }

            let pod_name = status
                .pod_name
                .clone()
                .unwrap_or_else(|| self.task_pod_name(workflow, task));
            let pod = pods.iter().find(|pod| pod.metadata.name == pod_name);

            if pod.is_none()
                && max_parallelism
                    .map(|limit| active_count < limit)
                    .unwrap_or(true)
            {
                self.ensure_task_pod(workflow, task, policy, &pod_name)
                    .await?;
                active_count += 1;
                status.pod_name = Some(pod_name.clone());
                status.phase = WorkflowTaskPhase::Pending;
                status.message = Some("task pod created".to_string());
                status.last_attempt_time = Some(now);
                status.next_retry_at = None;
                task_statuses.insert(task.name.clone(), status);
                continue;
            }

            if pod.is_none() {
                status.phase = WorkflowTaskPhase::Pending;
                status.message = Some("waiting for workflow parallelism slot".to_string());
                task_statuses.insert(task.name.clone(), status);
                continue;
            }

            let pod = pod.expect("checked is_some above");
            let pod_phase = pod
                .status
                .as_ref()
                .map(|s| s.phase)
                .unwrap_or(AgentPodPhase::Pending);
            let (phase, message) = match pod_phase {
                AgentPodPhase::Pending => (
                    WorkflowTaskPhase::Pending,
                    Some("task pod pending".to_string()),
                ),
                AgentPodPhase::Running => (
                    WorkflowTaskPhase::Running,
                    Some("task pod running".to_string()),
                ),
                AgentPodPhase::Succeeded => (
                    WorkflowTaskPhase::Succeeded,
                    Some("task completed".to_string()),
                ),
                AgentPodPhase::Failed | AgentPodPhase::Terminated => (
                    WorkflowTaskPhase::Failed,
                    Some(format!("task pod ended in {:?}", pod_phase)),
                ),
                AgentPodPhase::Unknown => (
                    WorkflowTaskPhase::Pending,
                    Some("task pod unknown".to_string()),
                ),
            };

            match phase {
                WorkflowTaskPhase::Failed => {
                    if status.retry_count < retry_limit {
                        self.client
                            .delete("agentpods", &pod.metadata.namespace, &pod.metadata.name)
                            .await
                            .ok();
                        status.retry_count += 1;
                        status.last_attempt_time = Some(now);
                        status.next_retry_at = Some(now + retry_backoff_seconds as i64);
                        status.phase = WorkflowTaskPhase::Pending;
                        status.pod_name = Some(pod.metadata.name.clone());
                        status.message = Some(format!(
                            "task failed, retry {}/{} scheduled",
                            status.retry_count, retry_limit
                        ));
                    } else {
                        status.phase = WorkflowTaskPhase::Failed;
                        status.pod_name = Some(pod.metadata.name.clone());
                        status.message = message;
                    }
                }
                _ => {
                    status.phase = phase;
                    status.pod_name = Some(pod.metadata.name.clone());
                    status.message = message;
                }
            }

            status.last_attempt_time = Some(now);
            task_statuses.insert(task.name.clone(), status);
        }

        let phase = if task_statuses
            .values()
            .any(|s| s.phase == WorkflowTaskPhase::Failed)
        {
            WorkflowPhase::Failed
        } else if task_statuses
            .values()
            .all(|s| s.phase == WorkflowTaskPhase::Succeeded)
        {
            WorkflowPhase::Succeeded
        } else if task_statuses
            .values()
            .any(|s| s.phase == WorkflowTaskPhase::Running)
        {
            WorkflowPhase::Running
        } else {
            WorkflowPhase::Pending
        };

        let mut statuses: Vec<WorkflowTaskStatus> = task_statuses.into_values().collect();
        statuses.sort_by(|a, b| a.name.cmp(&b.name));

        let mut message = None;
        if phase == WorkflowPhase::Failed {
            if let Some(policy) = policy {
                if policy.spec.rollback_on_failure {
                    self.rollback_workflow(workflow, &statuses).await?;
                    message = Some("workflow failed and rollback completed".to_string());
                }
            }
        }

        self.update_workflow_status(workflow, phase, statuses, message)
            .await
    }

    async fn ensure_task_pod(
        &self,
        workflow: &AgentWorkflow,
        task: &WorkflowTaskSpec,
        policy: Option<&AgentPolicy>,
        pod_name: &str,
    ) -> Result<()> {
        let mut pod_spec = task.template.clone();

        if let Some(policy) = policy {
            for (k, v) in &policy.spec.default_node_selector {
                pod_spec
                    .node_selector
                    .entry(k.clone())
                    .or_insert_with(|| v.clone());
            }
            pod_spec
                .tolerations
                .extend(policy.spec.default_tolerations.clone());
        }

        let mut metadata =
            ObjectMeta::new(pod_name.to_string(), workflow.metadata.namespace.clone());
        metadata = metadata
            .with_label("kinetal.io/workflow", workflow.metadata.name.clone())
            .with_label("kinetal.io/task", task.name.clone());

        if let Some(uid) = workflow.metadata.uid.clone() {
            metadata.owner_references.push(
                OwnerReference::new(
                    "kinetal.io/v1",
                    "AgentWorkflow",
                    workflow.metadata.name.clone(),
                    uid,
                )
                .as_controller()
                .blocking(),
            );
        }

        let pod = AgentPod::new(metadata, pod_spec);
        self.client
            .create("agentpods", &pod)
            .await
            .context("failed to create workflow task pod")?;

        info!(
            "Created task pod {} for workflow {}",
            pod_name, workflow.metadata.name
        );
        Ok(())
    }

    async fn update_workflow_status(
        &self,
        workflow: &AgentWorkflow,
        phase: WorkflowPhase,
        task_statuses: Vec<WorkflowTaskStatus>,
        message: Option<String>,
    ) -> Result<()> {
        let mut updated = workflow.clone();
        updated.status = Some(AgentWorkflowStatus {
            phase,
            task_statuses,
            message,
        });

        self.client
            .update("agentworkflows", &updated)
            .await
            .context("failed to update workflow status")?;

        Ok(())
    }

    async fn rollback_workflow(
        &self,
        workflow: &AgentWorkflow,
        statuses: &[WorkflowTaskStatus],
    ) -> Result<()> {
        let pods: Vec<AgentPod> = self.client.list_all("agentpods").await?;

        for status in statuses {
            if matches!(status.phase, WorkflowTaskPhase::Succeeded) {
                continue;
            }

            if let Some(pod_name) = &status.pod_name {
                if let Some(pod) = pods.iter().find(|pod| pod.metadata.name == *pod_name) {
                    self.client
                        .delete("agentpods", &pod.metadata.namespace, &pod.metadata.name)
                        .await
                        .ok();
                    warn!(
                        "Rolled back task pod {} for workflow {}",
                        pod.metadata.name, workflow.metadata.name
                    );
                }
            }
        }

        Ok(())
    }

    fn resolve_policy<'a>(
        &self,
        workflow: &AgentWorkflow,
        policies: &'a [AgentPolicy],
    ) -> Option<&'a AgentPolicy> {
        let policy_name = workflow.spec.policy.as_ref()?;
        policies.iter().find(|policy| {
            policy.metadata.namespace == workflow.metadata.namespace
                && policy.metadata.name == *policy_name
        })
    }

    fn current_task_statuses(
        &self,
        workflow: &AgentWorkflow,
    ) -> HashMap<String, WorkflowTaskStatus> {
        workflow
            .status
            .as_ref()
            .map(|status| {
                status
                    .task_statuses
                    .iter()
                    .cloned()
                    .map(|task| (task.name.clone(), task))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn dependencies_ready(
        &self,
        task: &WorkflowTaskSpec,
        statuses: &HashMap<String, WorkflowTaskStatus>,
    ) -> bool {
        task.depends_on.iter().all(|dep| {
            statuses
                .get(dep)
                .map(|status| status.phase == WorkflowTaskPhase::Succeeded)
                .unwrap_or(false)
        })
    }

    fn task_pod_name(&self, workflow: &AgentWorkflow, task: &WorkflowTaskSpec) -> String {
        format!("{}-{}", workflow.metadata.name, task.name)
    }
}
