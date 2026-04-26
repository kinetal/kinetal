use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;
use tracing::{debug, error};

use crate::{Error as KinetalError, KinNode};

use super::health::ApiState;

/// Get a single KinNode
pub async fn get_node(
    State(state): State<Arc<ApiState>>,
    Path(name): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting KinNode: {}", name);

    match state.etcd_client.list_all::<KinNode>("kinnodes").await {
        Ok(nodes) => {
            if let Some(node) = nodes.into_iter().find(|node| node.metadata.name == name) {
                (
                    StatusCode::OK,
                    Json(serde_json::to_value(node).unwrap_or_default()),
                )
            } else {
                (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "message": "KinNode not found" })),
                )
            }
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to get node" })),
        ),
    }
}

/// List all KinNodes
pub async fn list_nodes(
    State(state): State<Arc<ApiState>>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing KinNodes");

    match state.etcd_client.list_all::<KinNode>("kinnodes").await {
        Ok(nodes) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": nodes,
                "kind": "KinNodeList"
            })),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to list nodes" })),
        ),
    }
}

/// Create a KinNode
pub async fn create_node(
    State(state): State<Arc<ApiState>>,
    Json(node): Json<KinNode>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Creating KinNode: {}", node.metadata.name);

    let mut node_to_create = node.clone();
    if node_to_create.metadata.namespace.is_empty() {
        node_to_create.metadata.namespace = "default".to_string();
    }

    if node_to_create.metadata.name.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "message": "Node name cannot be empty" })),
        );
    }

    match state.etcd_client.create("kinnodes", &node_to_create).await {
        Ok(()) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(node_to_create).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to create KinNode: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to create node: {:?}", e) })),
            )
        }
    }
}

/// Delete a KinNode
pub async fn delete_node(
    State(state): State<Arc<ApiState>>,
    Path(name): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Deleting KinNode: {}", name);

    match state.etcd_client.list_all::<KinNode>("kinnodes").await {
        Ok(nodes) => {
            if let Some(node) = nodes.into_iter().find(|node| node.metadata.name == name) {
                match state
                    .etcd_client
                    .delete("kinnodes", &node.metadata.namespace, &name)
                    .await
                {
                    Ok(()) => (
                        StatusCode::OK,
                        Json(serde_json::json!({
                            "status": "Success",
                            "details": { "name": name, "kind": "kinnodes" }
                        })),
                    ),
                    Err(e) => {
                        error!("Failed to delete KinNode: {:?}", e);
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(
                                serde_json::json!({ "message": format!("Failed to delete node: {:?}", e) }),
                            ),
                        )
                    }
                }
            } else {
                (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "message": "KinNode not found" })),
                )
            }
        }
        Err(e) => {
            error!("Failed to list nodes: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "message": format!("Failed to delete node: {:?}", e) })),
            )
        }
    }
}
