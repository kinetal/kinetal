use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
    response::IntoResponse,
};
use std::sync::Arc;
use tracing::debug;

use crate::{AgentDeployment, Client};

use super::health::ApiState;

/// Get a single AgentDeployment
pub async fn get_agent_deployment(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting AgentDeployment: {}/{}", namespace, name);

    match state.etcd_client.get::<AgentDeployment>("agentdeployments", &namespace, &name).await {
        Ok(deployment) => (StatusCode::OK, Json(serde_json::to_value(deployment).unwrap_or_default())),
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentDeployment not found" }))
        ),
    }
}

/// List AgentDeployments in a namespace
pub async fn list_agent_deployments(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing AgentDeployments in namespace: {}", namespace);

    match state.etcd_client.list::<AgentDeployment>("agentdeployments", &namespace).await {
        Ok(deployments) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": deployments,
                "kind": "AgentDeploymentList"
            }))
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to list deployments" }))
        ),
    }
}