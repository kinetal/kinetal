use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

use super::agent_pod::AgentPodSpec;
use super::meta::ObjectMeta;

/// AgentWorkflow defines a directed graph of Agent tasks.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentWorkflow {
    pub metadata: ObjectMeta,
    pub spec: AgentWorkflowSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentWorkflowStatus>,
}

impl AgentWorkflow {
    pub fn new(metadata: ObjectMeta, spec: AgentWorkflowSpec) -> Self {
        Self {
            metadata,
            spec,
            status: None,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.spec.tasks.is_empty() {
            return Err("workflow must contain at least one task".to_string());
        }

        let mut seen = BTreeMap::new();
        for task in &self.spec.tasks {
            if task.name.is_empty() {
                return Err("task name cannot be empty".to_string());
            }
            if seen.insert(task.name.clone(), ()).is_some() {
                return Err(format!("duplicate task name: {}", task.name));
            }
        }

        for task in &self.spec.tasks {
            for dep in &task.depends_on {
                if !seen.contains_key(dep) {
                    return Err(format!(
                        "task {} depends on unknown task {}",
                        task.name, dep
                    ));
                }
            }
        }

        // Detect dependency cycles with a DFS over the task graph.
        let graph: HashMap<&str, Vec<&str>> = self
            .spec
            .tasks
            .iter()
            .map(|task| {
                (
                    task.name.as_str(),
                    task.depends_on.iter().map(|s| s.as_str()).collect(),
                )
            })
            .collect();
        let mut visiting = BTreeMap::new();
        let mut visited = BTreeMap::new();

        for task in &self.spec.tasks {
            if Self::has_cycle(task.name.as_str(), &graph, &mut visiting, &mut visited) {
                return Err(format!(
                    "workflow contains a dependency cycle at task {}",
                    task.name
                ));
            }
        }

        Ok(())
    }

    fn has_cycle<'a>(
        node: &'a str,
        graph: &HashMap<&'a str, Vec<&'a str>>,
        visiting: &mut BTreeMap<&'a str, bool>,
        visited: &mut BTreeMap<&'a str, bool>,
    ) -> bool {
        if visited.get(node).copied().unwrap_or(false) {
            return false;
        }
        if visiting.get(node).copied().unwrap_or(false) {
            return true;
        }

        visiting.insert(node, true);
        for dep in graph.get(node).into_iter().flatten() {
            if Self::has_cycle(dep, graph, visiting, visited) {
                return true;
            }
        }
        visiting.remove(node);
        visited.insert(node, true);
        false
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentWorkflowSpec {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<WorkflowTaskSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    #[serde(default)]
    pub suspend: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_parallelism: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowTaskSpec {
    pub name: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    pub template: AgentPodSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentWorkflowStatus {
    #[serde(default)]
    pub phase: WorkflowPhase,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub task_statuses: Vec<WorkflowTaskStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowTaskStatus {
    pub name: String,
    #[serde(default)]
    pub phase: WorkflowTaskPhase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default)]
    pub retry_count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_attempt_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_retry_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowPhase {
    #[default]
    Pending,
    Running,
    Succeeded,
    Failed,
    Suspended,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowTaskPhase {
    #[default]
    Pending,
    Running,
    Succeeded,
    Failed,
    Blocked,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apis::agent_pod::{AgentPodSpec, CommunicationMode, RestartPolicy};

    fn base_task(name: &str, depends_on: Vec<&str>) -> WorkflowTaskSpec {
        WorkflowTaskSpec {
            name: name.to_string(),
            depends_on: depends_on.into_iter().map(|s| s.to_string()).collect(),
            template: AgentPodSpec {
                communication: CommunicationMode::SharedMemory,
                restart_policy: RestartPolicy::Always,
                ..Default::default()
            },
            policy: None,
        }
    }

    #[test]
    fn validates_linear_workflow() {
        let workflow = AgentWorkflow::new(
            ObjectMeta::new("wf", "default"),
            AgentWorkflowSpec {
                tasks: vec![base_task("a", vec![]), base_task("b", vec!["a"])],
                ..Default::default()
            },
        );

        assert!(workflow.validate().is_ok());
    }

    #[test]
    fn rejects_duplicate_tasks() {
        let workflow = AgentWorkflow::new(
            ObjectMeta::new("wf", "default"),
            AgentWorkflowSpec {
                tasks: vec![base_task("a", vec![]), base_task("a", vec![])],
                ..Default::default()
            },
        );

        assert!(workflow.validate().is_err());
    }

    #[test]
    fn rejects_cycles() {
        let workflow = AgentWorkflow::new(
            ObjectMeta::new("wf", "default"),
            AgentWorkflowSpec {
                tasks: vec![base_task("a", vec!["b"]), base_task("b", vec!["a"])],
                ..Default::default()
            },
        );

        assert!(workflow.validate().is_err());
    }

    #[test]
    fn workflow_task_status_defaults_are_stable() {
        let status = WorkflowTaskStatus {
            name: "task".to_string(),
            phase: WorkflowTaskPhase::Pending,
            pod_name: None,
            message: None,
            retry_count: 0,
            last_attempt_time: None,
            next_retry_at: None,
        };

        assert_eq!(status.retry_count, 0);
        assert!(status.last_attempt_time.is_none());
        assert!(status.next_retry_at.is_none());
    }
}
