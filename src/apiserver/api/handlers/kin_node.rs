use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
    response::IntoResponse,
};
use std::sync::Arc;
use tracing::debug;

use crate::{KinNode, Client};

use super::health::ApiState;

/// Get a single KinNode
pub async fn get_node(
    State(state): State<Arc<ApiState>>,
    Path(name): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting KinNode: {}", name);

    match state.etcd_client.get::<KinNode>("kinnodes", "default", &name).await {
        Ok(node) => (StatusCode::OK, Json(serde_json::to_value(node).unwrap_or_default())),
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "KinNode not found" }))
        ),
    }
}

/// List all KinNodes
pub async fn list_nodes(
    State(state): State<Arc<ApiState>>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing KinNodes");

    match state.etcd_client.list::<KinNode>("kinnodes", "default").await {
        Ok(nodes) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": nodes,
                "kind": "KinNodeList"
            }))
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to list nodes" }))
        ),
    }
}