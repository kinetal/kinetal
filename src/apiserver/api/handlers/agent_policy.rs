use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;
use tracing::{debug, error};

use crate::{AgentPolicy, Error as KinetalError};

use super::health::ApiState;

pub async fn get_agent_policy(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting AgentPolicy: {}/{}", namespace, name);

    match state
        .etcd_client
        .get::<AgentPolicy>("agentpolicies", &namespace, &name)
        .await
    {
        Ok(policy) => (
            StatusCode::OK,
            Json(serde_json::to_value(policy).unwrap_or_default()),
        ),
        Err(KinetalError::NotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentPolicy not found" })),
        ),
        Err(e) => {
            error!("Failed to get AgentPolicy: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            )
        }
    }
}

pub async fn list_agent_policies(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing AgentPolicies in namespace: {}", namespace);

    match state
        .etcd_client
        .list::<AgentPolicy>("agentpolicies", &namespace)
        .await
    {
        Ok(policies) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": policies,
                "kind": "AgentPolicyList"
            })),
        ),
        Err(e) => {
            error!("Failed to list AgentPolicies: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            )
        }
    }
}

pub async fn create_agent_policy(
    State(state): State<Arc<ApiState>>,
    Path(namespace): Path<String>,
    Json(policy): Json<AgentPolicy>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Creating AgentPolicy in namespace: {}", namespace);

    let mut policy_to_create = policy.clone();
    if policy_to_create.metadata.namespace.is_empty() {
        policy_to_create.metadata.namespace = namespace.clone();
    }

    match state
        .etcd_client
        .create("agentpolicies", &policy_to_create)
        .await
    {
        Ok(()) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(policy_to_create).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to create AgentPolicy: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to create policy: {:?}", e) })),
            )
        }
    }
}

pub async fn update_agent_policy(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
    Json(policy): Json<AgentPolicy>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Updating AgentPolicy: {}/{}", namespace, name);

    match state
        .etcd_client
        .get::<AgentPolicy>("agentpolicies", &namespace, &name)
        .await
    {
        Ok(_) => {}
        Err(KinetalError::NotFound(_)) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "message": "AgentPolicy not found" })),
            );
        }
        Err(e) => {
            error!("Failed to get AgentPolicy: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Internal error: {:?}", e) })),
            );
        }
    }

    match state.etcd_client.update("agentpolicies", &policy).await {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::to_value(policy).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to update AgentPolicy: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to update policy: {:?}", e) })),
            )
        }
    }
}

pub async fn delete_agent_policy(
    State(state): State<Arc<ApiState>>,
    Path((namespace, name)): Path<(String, String)>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Deleting AgentPolicy: {}/{}", namespace, name);

    match state
        .etcd_client
        .delete("agentpolicies", &namespace, &name)
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": "Success",
                "details": { "name": name, "kind": "agentpolicies" }
            })),
        ),
        Err(KinetalError::NotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "AgentPolicy not found" })),
        ),
        Err(e) => {
            error!("Failed to delete AgentPolicy: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to delete policy: {:?}", e) })),
            )
        }
    }
}
