use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;
use tracing::{debug, error};

use crate::{AgentWorkflow, Error as KinetalError};

use super::health::ApiState;

pub async fn get_agent_workflow(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting AgentWorkflow: {}/{}", namespace, name);

    match state
        .etcd_client
        .get::<AgentWorkflow>("agentworkflows", &namespace, &name)
        .await
    {
        Ok(workflow) => (
            StatusCode::OK,
            Json(serde_json::to_value(workflow).unwrap_or_default()),
        ),
        Err(KinetalError::NotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentWorkflow not found" })),
        ),
        Err(e) => {
            error!("Failed to get AgentWorkflow: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            )
        }
    }
}

pub async fn list_agent_workflows(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing AgentWorkflows in namespace: {}", namespace);

    match state
        .etcd_client
        .list::<AgentWorkflow>("agentworkflows", &namespace)
        .await
    {
        Ok(workflows) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": workflows,
                "kind": "AgentWorkflowList"
            })),
        ),
        Err(e) => {
            error!("Failed to list AgentWorkflows: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            )
        }
    }
}

pub async fn create_agent_workflow(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
    Json(workflow): Json<AgentWorkflow>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Creating AgentWorkflow in namespace: {}", namespace);

    let mut workflow_to_create = workflow.clone();
    if workflow_to_create.metadata.namespace.is_empty() {
        workflow_to_create.metadata.namespace = namespace.clone();
    }

    if let Err(e) = workflow_to_create.validate() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "message": e })),
        );
    }

    match state
        .etcd_client
        .create("agentworkflows", &workflow_to_create)
        .await
    {
        Ok(()) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(workflow_to_create).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to create AgentWorkflow: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to create workflow: {:?}", e) }),
                ),
            )
        }
    }
}

pub async fn update_agent_workflow(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
    Json(workflow): Json<AgentWorkflow>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Updating AgentWorkflow: {}/{}", namespace, name);

    if let Err(e) = workflow.validate() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "message": e })),
        );
    }

    match state
        .etcd_client
        .get::<AgentWorkflow>("agentworkflows", &namespace, &name)
        .await
    {
        Ok(_) => {}
        Err(KinetalError::NotFound(_)) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "message": "AgentWorkflow not found" })),
            );
        }
        Err(e) => {
            error!("Failed to get AgentWorkflow: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            );
        }
    }

    match state.etcd_client.update("agentworkflows", &workflow).await {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::to_value(workflow).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to update AgentWorkflow: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to update workflow: {:?}", e) }),
                ),
            )
        }
    }
}

pub async fn delete_agent_workflow(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Deleting AgentWorkflow: {}/{}", namespace, name);

    match state
        .etcd_client
        .delete("agentworkflows", &namespace, &name)
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": "Success",
                "details": { "name": name, "kind": "agentworkflows" }
            })),
        ),
        Err(KinetalError::NotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentWorkflow not found" })),
        ),
        Err(e) => {
            error!("Failed to delete AgentWorkflow: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to delete workflow: {:?}", e) }),
                ),
            )
        }
    }
}
