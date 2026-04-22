use axum::{Router, routing::{get, post, put, delete}};
use std::sync::Arc;

use crate::apiserver::api::handlers::{
    health::{health_check, healthz, ApiState},
    agent_pod,
    agent_deployment,
    kin_node,
    namespace,
};
use crate::Client;

pub async fn create_router() -> anyhow::Result<Router> {
    let etcd_client = Client::new().await?;

    let state = Arc::new(ApiState {
        etcd_client: Arc::new(etcd_client),
    });

    let app = Router::new()
        // Health check endpoints
        .route("/health", get(health_check))
        .route("/healthz", get(healthz))

        // AgentPod endpoints
        .route("/api/v1/namespaces/:namespace/agentpods/:name",
            get(agent_pod::get_agent_pod))
        .route("/api/v1/namespaces/:namespace/agentpods/:name",
            put(agent_pod::update_agent_pod))
        .route("/api/v1/namespaces/:namespace/agentpods/:name",
            delete(agent_pod::delete_agent_pod))
        .route("/api/v1/namespaces/:namespace/agentpods",
            get(agent_pod::list_agent_pods))
        .route("/api/v1/namespaces/:namespace/agentpods",
            post(agent_pod::create_agent_pod))

        // AgentDeployment endpoints
        .route("/api/v1/namespaces/:namespace/agentdeployments/:name",
            get(agent_deployment::get_agent_deployment))
        .route("/api/v1/namespaces/:namespace/agentdeployments/:name",
            put(agent_deployment::update_agent_deployment))
        .route("/api/v1/namespaces/:namespace/agentdeployments/:name",
            delete(agent_deployment::delete_agent_deployment))
        .route("/api/v1/namespaces/:namespace/agentdeployments",
            get(agent_deployment::list_agent_deployments))
        .route("/api/v1/namespaces/:namespace/agentdeployments",
            post(agent_deployment::create_agent_deployment))

        // KinNode endpoints
        .route("/api/v1/nodes/:name",
            get(kin_node::get_node))
        .route("/api/v1/nodes/:name",
            delete(kin_node::delete_node))
        .route("/api/v1/nodes",
            get(kin_node::list_nodes))
        .route("/api/v1/nodes",
            post(kin_node::create_node))

        // Namespace endpoints
        .route("/api/v1/namespaces/:name",
            get(namespace::get_namespace))
        .route("/api/v1/namespaces/:name",
            delete(namespace::delete_namespace))
        .route("/api/v1/namespaces",
            get(namespace::list_namespaces))
        .route("/api/v1/namespaces",
            post(namespace::create_namespace))
        .with_state(state);

    Ok(app)
}