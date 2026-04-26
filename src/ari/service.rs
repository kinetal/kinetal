use anyhow::{Context, Result};
use async_trait::async_trait;
use futures::stream::BoxStream;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

use super::traits::{AgentRuntime, AgentRuntimeFactory};
use super::types::*;

/// Runtime Service manages multiple agent runtimes
///
/// This is the main entry point for interacting with agent runtimes,
/// similar to how kubelet interacts with the CRI service.
#[derive(Clone)]
pub struct RuntimeService {
    runtimes: Arc<RwLock<HashMap<RuntimeType, Arc<dyn AgentRuntime>>>>,
    factories: Arc<RwLock<HashMap<RuntimeType, Box<dyn AgentRuntimeFactory>>>>,
    default_runtime: RuntimeType,
}

impl RuntimeService {
    /// Create a new runtime service
    pub fn new(default_runtime: RuntimeType) -> Self {
        Self {
            runtimes: Arc::new(RwLock::new(HashMap::new())),
            factories: Arc::new(RwLock::new(HashMap::new())),
            default_runtime,
        }
    }

    /// Register a runtime factory
    pub async fn register_factory(&self, factory: Box<dyn AgentRuntimeFactory>) -> Result<()> {
        let runtime_type = factory.runtime_type();
        info!("Registering runtime factory: {:?}", runtime_type);

        let mut factories = self.factories.write().await;
        factories.insert(runtime_type, factory);

        Ok(())
    }

    /// Initialize a runtime
    pub async fn initialize_runtime(&self, runtime_type: RuntimeType) -> Result<()> {
        let factories = self.factories.read().await;
        let factory = factories.get(&runtime_type).context(format!(
            "No factory registered for runtime type: {:?}",
            runtime_type
        ))?;

        // Create default config for the runtime
        let config = RuntimeConfig {
            runtime_type,
            ..Default::default()
        };

        let runtime = factory.create(config).await.context(format!(
            "Failed to create runtime instance: {:?}",
            runtime_type
        ))?;

        // Initialize the runtime
        runtime
            .initialize()
            .await
            .context(format!("Failed to initialize runtime: {:?}", runtime_type))?;

        // Store the runtime
        let mut runtimes = self.runtimes.write().await;
        runtimes.insert(runtime_type, runtime.into());
        drop(runtimes);

        info!("Runtime {:?} initialized successfully", runtime_type);
        Ok(())
    }

    /// Initialize all registered runtimes
    pub async fn initialize_all(&self) -> Result<()> {
        let factories = self.factories.read().await;
        for runtime_type in factories.keys().copied() {
            if let Err(e) = self.initialize_runtime(runtime_type).await {
                warn!("Failed to initialize runtime {:?}: {:?}", runtime_type, e);
            }
        }
        Ok(())
    }

    /// Get a runtime by type
    async fn get_runtime(
        &self,
        runtime_type: Option<RuntimeType>,
    ) -> Result<Arc<dyn AgentRuntime>> {
        let runtime_type = runtime_type.unwrap_or(self.default_runtime);
        let runtimes = self.runtimes.read().await;

        runtimes
            .get(&runtime_type)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("Runtime {:?} not initialized", runtime_type))
    }

    /// Create an agent
    pub async fn create_agent(&self, request: AgentCreateRequest) -> Result<AgentCreateResponse> {
        debug!("Creating agent {}/{}", request.pod_name, request.agent_name);

        let runtime = self
            .get_runtime(Some(request.runtime_config.runtime_type))
            .await?;
        runtime.create_agent(request).await
    }

    /// Execute an agent
    pub async fn execute_agent(
        &self,
        request: AgentExecuteRequest,
    ) -> Result<AgentExecuteResponse> {
        let factories = self.factories.read().await;
        let runtime_type = request
            .instance_id
            .runtime_instance_id
            .split('@')
            .next()
            .and_then(|t| RuntimeType::from_str(t))
            .or_else(|| {
                factories
                    .keys()
                    .find(|&&k| k == self.default_runtime)
                    .copied()
            });

        let runtime = self.get_runtime(runtime_type).await?;
        runtime.execute_agent(request).await
    }

    /// Execute an agent with streaming
    pub async fn execute_agent_stream(
        &self,
        request: AgentExecuteRequest,
    ) -> Result<BoxStream<'static, Result<AgentStreamEvent>>> {
        let factories = self.factories.read().await;
        let runtime_type = request
            .instance_id
            .runtime_instance_id
            .split('@')
            .next()
            .and_then(|t| RuntimeType::from_str(t))
            .or_else(|| {
                factories
                    .keys()
                    .find(|&&k| k == self.default_runtime)
                    .copied()
            });

        let runtime = self.get_runtime(runtime_type).await?;
        runtime.execute_agent_stream(request).await
    }

    /// Get agent status
    pub async fn get_agent_status(
        &self,
        instance_id: &AgentInstanceId,
    ) -> Result<AgentStatusResponse> {
        let factories = self.factories.read().await;
        let runtime_type = instance_id
            .runtime_instance_id
            .split('@')
            .next()
            .and_then(|t| RuntimeType::from_str(t))
            .or_else(|| {
                factories
                    .keys()
                    .find(|&&k| k == self.default_runtime)
                    .copied()
            });

        let runtime = self.get_runtime(runtime_type).await?;
        runtime.get_agent_status(instance_id).await
    }

    /// Stop an agent
    pub async fn stop_agent(&self, request: AgentStopRequest) -> Result<AgentStopResponse> {
        let factories = self.factories.read().await;
        let runtime_type = request
            .instance_id
            .runtime_instance_id
            .split('@')
            .next()
            .and_then(|t| RuntimeType::from_str(t))
            .or_else(|| {
                factories
                    .keys()
                    .find(|&&k| k == self.default_runtime)
                    .copied()
            });

        let runtime = self.get_runtime(runtime_type).await?;
        runtime.stop_agent(request).await
    }

    /// Delete an agent
    pub async fn delete_agent(&self, instance_id: &AgentInstanceId) -> Result<()> {
        let factories = self.factories.read().await;
        let runtime_type = instance_id
            .runtime_instance_id
            .split('@')
            .next()
            .and_then(|t| RuntimeType::from_str(t))
            .or_else(|| {
                factories
                    .keys()
                    .find(|&&k| k == self.default_runtime)
                    .copied()
            });

        let runtime = self.get_runtime(runtime_type).await?;
        runtime.delete_agent(instance_id).await
    }

    /// Get runtime health status
    pub async fn health_check(
        &self,
        runtime_type: Option<RuntimeType>,
    ) -> Result<RuntimeHealthStatus> {
        let runtime = self.get_runtime(runtime_type).await?;
        runtime.health_check().await
    }

    /// Get runtime metrics
    pub async fn get_metrics(&self, runtime_type: Option<RuntimeType>) -> Result<RuntimeMetrics> {
        let runtime = self.get_runtime(runtime_type).await?;
        runtime.get_metrics().await
    }

    /// Get runtime capabilities
    pub async fn get_capabilities(
        &self,
        runtime_type: Option<RuntimeType>,
    ) -> Result<RuntimeCapabilities> {
        let runtime = self.get_runtime(runtime_type).await?;
        Ok(runtime.capabilities())
    }

    /// List all active agents across all runtimes
    pub async fn list_all_agents(&self) -> Result<Vec<AgentInstanceId>> {
        let mut all_agents = Vec::new();
        let runtimes = self.runtimes.read().await;

        for runtime in runtimes.values() {
            match runtime.list_agents().await {
                Ok(mut agents) => all_agents.append(&mut agents),
                Err(e) => warn!(
                    "Failed to list agents for runtime {}: {:?}",
                    runtime.name(),
                    e
                ),
            }
        }

        Ok(all_agents)
    }

    /// Get health status for all runtimes
    pub async fn health_check_all(&self) -> HashMap<RuntimeType, Result<RuntimeHealthStatus>> {
        let mut results = HashMap::new();
        let runtimes = self.runtimes.read().await;

        for (runtime_type, runtime) in runtimes.iter() {
            let result = runtime.health_check().await;
            results.insert(*runtime_type, result);
        }

        results
    }

    /// Shutdown all runtimes
    pub async fn shutdown_all(&self) -> Result<()> {
        info!("Shutting down all runtimes");

        let runtimes = self.runtimes.read().await;

        for (runtime_type, runtime) in runtimes.iter() {
            if let Err(e) = runtime.shutdown().await {
                error!("Failed to shutdown runtime {:?}: {:?}", runtime_type, e);
            }
        }

        info!("All runtimes shut down");
        Ok(())
    }

    /// Get the default runtime type
    pub fn default_runtime(&self) -> RuntimeType {
        self.default_runtime
    }

    /// Get list of registered runtime types
    pub async fn registered_runtimes(&self) -> Vec<RuntimeType> {
        let runtimes = self.runtimes.read().await;
        runtimes.keys().copied().collect()
    }

    /// Get list of registered but uninitialized runtime types
    pub async fn registered_factories(&self) -> Vec<RuntimeType> {
        let factories = self.factories.read().await;
        factories.keys().copied().collect()
    }
}

impl Default for RuntimeService {
    fn default() -> Self {
        Self::new(RuntimeType::ClaudeCode)
    }
}
