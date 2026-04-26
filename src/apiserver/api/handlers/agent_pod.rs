use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use std::sync::Arc;
use tracing::{debug, error, info};

use crate::{AgentPod, Client, Error as KinetalError, ObjectMeta};

use super::health::ApiState;

#[derive(Debug, Deserialize)]
pub struct ListParams {
    pub label_selector: Option<String>,
    pub field_selector: Option<String>,
    pub limit: Option<usize>,
    pub continue_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAgentPodRequest {
    pub dry_run: Option<bool>,
}

/// Get a single AgentPod
pub async fn get_agent_pod(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting AgentPod: {}/{}", namespace, name);

    match state
        .etcd_client
        .get::<AgentPod>("agentpods", &namespace, &name)
        .await
    {
        Ok(pod) => (
            StatusCode::OK,
            Json(serde_json::to_value(pod).unwrap_or_default()),
        ),
        Err(KinetalError::NotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentPod not found" })),
        ),
        Err(e) => {
            error!("Failed to get AgentPod: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            )
        }
    }
}

/// List AgentPods in a namespace
pub async fn list_agent_pods(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
    Query(_params): Query<ListParams>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing AgentPods in namespace: {}", namespace);

    match state
        .etcd_client
        .list::<AgentPod>("agentpods", &namespace)
        .await
    {
        Ok(pods) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "apiVersion": "kinetal.io/v1",
                "kind": "AgentPodList",
                "metadata": {
                    "resourceVersion": "1"
                },
                "items": pods
            })),
        ),
        Err(e) => {
            error!("Failed to list AgentPods: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            )
        }
    }
}

/// Create a new AgentPod
pub async fn create_agent_pod(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
    Query(params): Query<CreateAgentPodRequest>,
    Json(pod): Json<AgentPod>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Creating AgentPod in namespace: {}", namespace);

    // Validate pod spec
    if let Err(e) = validate_pod_spec(&pod) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "message": format!("Validation error: {}", e) })),
        );
    }

    // Dry run check
    if params.dry_run.unwrap_or(false) {
        return (
            StatusCode::ACCEPTED,
            Json(serde_json::json!({ "message": "Dry run successful" })),
        );
    }

    // Ensure namespace matches
    let mut pod_to_create = pod.clone();
    if pod_to_create.metadata.namespace.is_empty() {
        pod_to_create.metadata.namespace = namespace.clone();
    }

    match state.etcd_client.create("agentpods", &pod_to_create).await {
        Ok(()) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(pod_to_create).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to create AgentPod: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to create pod: {:?}", e) })),
            )
        }
    }
}

/// Update an existing AgentPod
pub async fn update_agent_pod(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
    Json(pod): Json<AgentPod>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Updating AgentPod: {}/{}", namespace, name);

    // Verify pod exists
    match state
        .etcd_client
        .get::<AgentPod>("agentpods", &namespace, &name)
        .await
    {
        Ok(_) => {}
        Err(KinetalError::NotFound(_)) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "message": "AgentPod not found" })),
            );
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            );
        }
    }

    // Validate pod spec
    if let Err(e) = validate_pod_spec(&pod) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "message": format!("Validation error: {}", e) })),
        );
    }

    match state.etcd_client.update("agentpods", &pod).await {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::to_value(pod).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to update AgentPod: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to update pod: {:?}", e) })),
            )
        }
    }
}

/// Delete an AgentPod
pub async fn delete_agent_pod(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Deleting AgentPod: {}/{}", namespace, name);

    match state
        .etcd_client
        .delete("agentpods", &namespace, &name)
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "apiVersion": "kinetal.io/v1",
                "kind": "Status",
                "metadata": {},
                "status": "Success",
                "details": { "name": name, "kind": "agentpods" }
            })),
        ),
        Err(KinetalError::NotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentPod not found" })),
        ),
        Err(e) => {
            error!("Failed to delete AgentPod: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to delete pod: {:?}", e) })),
            )
        }
    }
}

/// Validate AgentPod specification
fn validate_pod_spec(pod: &AgentPod) -> Result<(), String> {
    // Check name
    if pod.metadata.name.is_empty() {
        return Err("Pod name cannot be empty".to_string());
    }

    // Check agents
    if pod.spec.agents.is_empty() {
        return Err("Pod must contain at least one agent".to_string());
    }

    // Validate each agent
    for (i, agent) in pod.spec.agents.iter().enumerate() {
        if agent.name.is_empty() {
            return Err(format!("Agent at index {} must have a name", i));
        }
        if agent.image.is_empty() {
            return Err(format!("Agent {} must have an image", agent.name));
        }
    }

    Ok(())
}
