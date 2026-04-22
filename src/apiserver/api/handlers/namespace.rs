use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
    response::IntoResponse,
};
use std::sync::Arc;
use tracing::debug;

use crate::{Namespace, Client};

use super::health::ApiState;

/// Get a single Namespace
pub async fn get_namespace(
    State(state): State<Arc<ApiState>>,
    Path(name): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting Namespace: {}", name);

    match state.etcd_client.get::<Namespace>("namespaces", "default", &name).await {
        Ok(ns) => (StatusCode::OK, Json(serde_json::to_value(ns).unwrap_or_default())),
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "message": "Namespace not found" }))
        ),
    }
}

/// List all Namespaces
pub async fn list_namespaces(
    State(state): State<Arc<ApiState>>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing Namespaces");

    match state.etcd_client.list::<Namespace>("namespaces", "default").await {
        Ok(namespaces) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": namespaces,
                "kind": "NamespaceList"
            }))
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to list namespaces" }))
        ),
    }
}