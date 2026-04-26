use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::info;

use crate::{Client, Result as KinetalResult};

#[derive(Debug, Clone)]
pub struct ApiState {
    pub etcd_client: Arc<Client>,
}

/// Health check response
#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub etcd_connected: bool,
}

/// GET /health - Health check endpoint
pub async fn health_check(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let etcd_connected = state
        .etcd_client
        .get::<serde_json::Value>("health", "default", "check")
        .await
        .is_ok();

    let response = HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        etcd_connected,
    };

    (StatusCode::OK, Json(response))
}

/// GET /healthz - Kubernetes-style health check
pub async fn healthz() -> impl IntoResponse {
    StatusCode::OK
}
