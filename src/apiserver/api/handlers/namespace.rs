use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;
use tracing::{debug, error};

use crate::{Error as KinetalError, Namespace, ObjectMeta};

use super::health::ApiState;

/// Get a single Namespace
pub async fn get_namespace(
    State(state): State<Arc<ApiState>>,
    Path(name): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Getting Namespace: {}", name);

    match state.etcd_client.list_all::<Namespace>("namespaces").await {
        Ok(namespaces) => {
            if let Some(ns) = namespaces.into_iter().find(|ns| ns.metadata.name == name) {
                (
                    StatusCode::OK,
                    Json(serde_json::to_value(ns).unwrap_or_default()),
                )
            } else {
                (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "message": "Namespace not found" })),
                )
            }
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to get namespace" })),
        ),
    }
}

/// List all Namespaces
pub async fn list_namespaces(
    State(state): State<Arc<ApiState>>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Listing Namespaces");

    match state.etcd_client.list_all::<Namespace>("namespaces").await {
        Ok(namespaces) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "items": namespaces,
                "kind": "NamespaceList"
            })),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "message": "Failed to list namespaces" })),
        ),
    }
}

/// Create a Namespace
pub async fn create_namespace(
    State(state): State<Arc<ApiState>>,
    Json(namespace): Json<Namespace>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Creating Namespace: {}", namespace.metadata.name);

    let mut namespace_to_create = namespace.clone();
    if namespace_to_create.metadata.namespace.is_empty() {
        namespace_to_create.metadata.namespace = "default".to_string();
    }

    if namespace_to_create.metadata.name.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "message": "Namespace name cannot be empty" })),
        );
    }

    match state
        .etcd_client
        .create("namespaces", &namespace_to_create)
        .await
    {
        Ok(()) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(namespace_to_create).unwrap_or_default()),
        ),
        Err(e) => {
            error!("Failed to create Namespace: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to create namespace: {:?}", e) }),
                ),
            )
        }
    }
}

/// Delete a Namespace
pub async fn delete_namespace(
    State(state): State<Arc<ApiState>>,
    Path(name): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    debug!("Deleting Namespace: {}", name);

    match state.etcd_client.list_all::<Namespace>("namespaces").await {
        Ok(namespaces) => {
            if let Some(namespace) = namespaces.into_iter().find(|ns| ns.metadata.name == name) {
                match state
                    .etcd_client
                    .delete("namespaces", &namespace.metadata.namespace, &name)
                    .await
                {
                    Ok(()) => (
                        StatusCode::OK,
                        Json(serde_json::json!({
                            "status": "Success",
                            "details": { "name": name, "kind": "namespaces" }
                        })),
                    ),
                    Err(e) => {
                        error!("Failed to delete Namespace: {:?}", e);
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(
                                serde_json::json!({ "message": format!("Failed to delete namespace: {:?}", e) }),
                            ),
                        )
                    }
                }
            } else {
                (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "message": "Namespace not found" })),
                )
            }
        }
        Err(e) => {
            error!("Failed to list namespaces: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({ "message": format!("Failed to delete namespace: {:?}", e) }),
                ),
            )
        }
    }
}
