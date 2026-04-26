use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;
use tracing::{debug, error};

use crate::{AgentDeployment, Error as KinetalError};

use super::health::ApiState;

/// Get a single AgentDeployment
pub async fn get_agent_deployment(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting AgentDeployment: {}/{}", namespace, name);

    match state
        .etcd_client
        .get::<AgentDeployment>("agentdeployments", &namespace, &name)
        .await
    {
        Ok(deployment) => (
            StatusCode::OK,
            Json(serde_json::to_value(deployment).unwrap_or_default()),
        ),
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentDeployment not found" })),
        ),
    }
}

/// List AgentDeployments in a namespace
pub async fn list_agent_deployments(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing AgentDeployments in namespace: {}", namespace);

    match state
        .etcd_client
        .list::<AgentDeployment>("agentdeployments", &namespace)
        .await
    {
        Ok(deployments) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": deployments,
                "kind": "AgentDeploymentList"
            })),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to list deployments" })),
        ),
    }
}

/// Create an AgentDeployment
pub async fn create_agent_deployment(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
    Json(deployment): Json<AgentDeployment>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Creating AgentDeployment in namespace: {}", namespace);

    let mut deployment_to_create = deployment.clone();
    if deployment_to_create.metadata.namespace.is_empty() {
        deployment_to_create.metadata.namespace = namespace.clone();
    }

    match state
        .etcd_client
        .create("agentdeployments", &deployment_to_create)
        .await
    {
        Ok(()) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(deployment_to_create).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to create AgentDeployment: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to create deployment: {:?}", e) }),
                ),
            )
        }
    }
}

/// Update an AgentDeployment
pub async fn update_agent_deployment(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
    Json(deployment): Json<AgentDeployment>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Updating AgentDeployment: {}/{}", namespace, name);

    match state
        .etcd_client
        .get::<AgentDeployment>("agentdeployments", &namespace, &name)
        .await
    {
        Ok(_) => {}
        Err(KinetalError::NotFound(_)) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "message": "AgentDeployment not found" })),
            );
        }
        Err(e) => {
            error!("Failed to get AgentDeployment: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            );
        }
    }

    match state
        .etcd_client
        .update("agentdeployments", &deployment)
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::to_value(deployment).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to update AgentDeployment: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to update deployment: {:?}", e) }),
                ),
            )
        }
    }
}

/// Delete an AgentDeployment
pub async fn delete_agent_deployment(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Deleting AgentDeployment: {}/{}", namespace, name);

    match state
        .etcd_client
        .delete("agentdeployments", &namespace, &name)
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": "Success",
                "details": { "name": name, "kind": "agentdeployments" }
            })),
        ),
        Err(KinetalError::NotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentDeployment not found" })),
        ),
        Err(e) => {
            error!("Failed to delete AgentDeployment: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to delete deployment: {:?}", e) }),
                ),
            )
        }
    }
}
