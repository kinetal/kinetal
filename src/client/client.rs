use etcd_client::{Client as EtcdClient, ConnectOptions};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info};

use crate::constants::*;
use crate::error::{Error, Result};

use super::watch::WatchStream;

/// Kinetal API client for interacting with control plane.
/// This client maintains a single etcd connection pool and provides
/// CRUD operations for all Kinetal resource types.
#[derive(Clone)]
pub struct Client {
    endpoints: Vec<String>,
    etcd: Arc<RwLock<Option<EtcdClient>>>,
    cache: Arc<RwLock<ResourceCache>>,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("endpoints", &self.endpoints)
            .field("cache", &"<resource cache>")
            .finish()
    }
}

impl Client {
    /// Create a new client with default etcd endpoint
    pub async fn new() -> Result<Self> {
        Self::with_endpoints(vec![etcd::DEFAULT_ENDPOINT.to_string()]).await
    }

    /// Create a new client with specified endpoints
    pub async fn with_endpoints(endpoints: Vec<String>) -> Result<Self> {
        let client_opts = ConnectOptions::new().with_connect_timeout(
            std::time::Duration::from_secs(etcd::DEFAULT_CONNECTION_TIMEOUT_SECS),
        );

        let etcd = EtcdClient::connect(&endpoints, Some(client_opts))
            .await
            .map_err(Error::Etcd)?;

        info!("Connected to etcd at {:?}", endpoints);

        Ok(Self {
            endpoints,
            etcd: Arc::new(RwLock::new(Some(etcd))),
            cache: Arc::new(RwLock::new(ResourceCache::default())),
        })
    }

    /// Get or reconnect to etcd
    async fn get_client(&self) -> Result<EtcdClient> {
        // Try to get existing connection
        {
            let guard = self.etcd.read().await;
            if let Some(client) = guard.as_ref() {
                return Ok(client.clone());
            }
        }

        // Reconnect if no connection
        self.reconnect().await?;

        let guard = self.etcd.read().await;
        guard
            .clone()
            .ok_or_else(|| Error::Internal("Failed to establish etcd connection".into()))
    }

    /// Reconnect to etcd
    async fn reconnect(&self) -> Result<()> {
        let mut guard = self.etcd.write().await;

        let client_opts = ConnectOptions::new().with_connect_timeout(
            std::time::Duration::from_secs(etcd::DEFAULT_CONNECTION_TIMEOUT_SECS),
        );

        let etcd = EtcdClient::connect(&self.endpoints, Some(client_opts))
            .await
            .map_err(Error::Etcd)?;

        *guard = Some(etcd);
        debug!("Reconnected to etcd");
        Ok(())
    }

    /// Get a single resource by name
    pub async fn get<T: for<'de> Deserialize<'de> + Serialize>(
        &self,
        resource_type: &str,
        namespace: &str,
        name: &str,
    ) -> Result<T> {
        let key = format!("{}/{}/{}/{}", ETCD_PREFIX, resource_type, namespace, name);
        let mut client = self.get_client().await?;
        let resp = client.get(key.clone(), None).await.map_err(Error::Etcd)?;

        let kv = resp.kvs().first().ok_or_else(|| Error::NotFound(key))?;
        serde_json::from_slice(kv.value()).map_err(Error::Serde)
    }

    /// List all resources of a type in a namespace
    pub async fn list<T: for<'de> Deserialize<'de> + Serialize>(
        &self,
        resource_type: &str,
        namespace: &str,
    ) -> Result<Vec<T>> {
        let prefix = format!("{}/{}/{}", ETCD_PREFIX, resource_type, namespace);
        let mut client = self.get_client().await?;
        let resp = client
            .get(prefix, Some(etcd_client::GetOptions::new().with_prefix()))
            .await
            .map_err(Error::Etcd)?;

        let mut resources = Vec::new();
        for kv in resp.kvs() {
            if let Ok(value) = serde_json::from_slice::<T>(kv.value()) {
                resources.push(value);
            }
        }

        Ok(resources)
    }

    /// List all resources of a type across all namespaces
    pub async fn list_all<T: for<'de> Deserialize<'de> + Serialize>(
        &self,
        resource_type: &str,
    ) -> Result<Vec<T>> {
        let prefix = format!("{}/{}", ETCD_PREFIX, resource_type);
        let mut client = self.get_client().await?;
        let resp = client
            .get(prefix, Some(etcd_client::GetOptions::new().with_prefix()))
            .await
            .map_err(Error::Etcd)?;

        let mut resources = Vec::new();
        for kv in resp.kvs() {
            if let Ok(value) = serde_json::from_slice::<T>(kv.value()) {
                resources.push(value);
            }
        }

        Ok(resources)
    }

    /// Create a new resource
    pub async fn create<T: Serialize>(&self, resource_type: &str, resource: &T) -> Result<()> {
        let key = self.get_resource_key(resource_type, resource)?;
        let value = serde_json::to_vec(resource).map_err(Error::Serde)?;
        let mut client = self.get_client().await?;

        client.put(key, value, None).await.map_err(Error::Etcd)?;

        Ok(())
    }

    /// Update an existing resource
    pub async fn update<T: Serialize>(&self, resource_type: &str, resource: &T) -> Result<()> {
        let key = self.get_resource_key(resource_type, resource)?;
        let value = serde_json::to_vec(resource).map_err(Error::Serde)?;
        let mut client = self.get_client().await?;

        client.put(key, value, None).await.map_err(Error::Etcd)?;

        Ok(())
    }

    /// Delete a resource by name
    pub async fn delete(&self, resource_type: &str, namespace: &str, name: &str) -> Result<()> {
        let key = format!("{}/{}/{}/{}", ETCD_PREFIX, resource_type, namespace, name);
        let mut client = self.get_client().await?;

        client.delete(key, None).await.map_err(Error::Etcd)?;

        Ok(())
    }

    /// Create a watch stream for resources in a namespace
    pub async fn watch(&self, resource_type: &str, namespace: &str) -> WatchStream {
        let prefix = format!("{}/{}/{}", ETCD_PREFIX, resource_type, namespace);
        WatchStream::new(prefix, self.endpoints.clone())
    }

    /// Create a watch stream across all namespaces for a resource type
    pub async fn watch_all(&self, resource_type: &str) -> WatchStream {
        let prefix = format!("{}/{}", ETCD_PREFIX, resource_type);
        WatchStream::new(prefix, self.endpoints.clone())
    }

    /// Get the etcd endpoints this client is configured with
    pub fn endpoints(&self) -> Vec<String> {
        self.endpoints.clone()
    }

    fn get_resource_key<T: Serialize>(&self, resource_type: &str, resource: &T) -> Result<String> {
        let value = serde_json::to_value(resource)?;
        let meta = value
            .get("metadata")
            .ok_or_else(|| Error::Internal("Missing metadata".into()))?;

        let name = meta
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::Internal("Missing metadata.name".into()))?;

        let namespace = meta
            .get("namespace")
            .and_then(|v| v.as_str())
            .unwrap_or(DEFAULT_NAMESPACE);

        Ok(format!(
            "{}/{}/{}/{}",
            ETCD_PREFIX, resource_type, namespace, name
        ))
    }
}

#[derive(Debug, Default)]
struct ResourceCache {
    agent_pods: std::collections::BTreeMap<String, String>,
    agent_deployments: std::collections::BTreeMap<String, String>,
}
