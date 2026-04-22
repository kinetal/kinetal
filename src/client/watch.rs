use etcd_client::{Client as EtcdClient, Event, EventType};
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::sync::mpsc;
use tracing::{debug, warn};
use futures_util::StreamExt;

use crate::error::{Error, Result};

/// Represents the type of watch event
#[derive(Debug, Clone, PartialEq)]
pub enum WatchEventType {
    Added,
    Modified,
    Deleted,
}

impl From<EventType> for WatchEventType {
    fn from(et: EventType) -> Self {
        match et {
            EventType::Put => WatchEventType::Added,
            EventType::Delete => WatchEventType::Deleted,
        }
    }
}

/// A watch event containing the event type and resource data
#[derive(Debug)]
pub struct WatchEvent {
    pub event_type: WatchEventType,
    pub key: String,
    pub value: Option<Value>,
    pub resource_version: Option<i64>,
}

impl WatchEvent {
    /// Try to deserialize the value as a specific type
    pub fn try_into_resource<T: DeserializeOwned>(self) -> Result<(WatchEventType, T)> {
        let value = self.value.ok_or(Error::Internal("No value in watch event".into()))?;
        let resource: T = serde_json::from_value(value)?;
        Ok((self.event_type, resource))
    }
}

/// Stream of watch events
pub struct WatchStream {
    receiver: mpsc::UnboundedReceiver<WatchEvent>,
}

impl WatchStream {
    pub fn new(prefix: String, endpoints: Vec<String>) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            // Create a new client for the watch
            let mut client = match EtcdClient::connect(&endpoints, None).await {
                Ok(c) => c,
                Err(e) => {
                    warn!("Failed to connect to etcd: {:?}", e);
                    return;
                }
            };

            // Create watcher
            let (_watcher, mut stream) = match client.watch(prefix.clone(), None).await {
                Ok((w, s)) => (w, s),
                Err(e) => {
                    warn!("Failed to create watcher for {}: {:?}", prefix, e);
                    return;
                }
            };

            debug!("Watching prefix: {}", prefix);

            // Process stream
            while let Some(resp_result) = stream.next().await {
                match resp_result {
                    Ok(resp) => {
                        // Check if this is a cancel event
                        if resp.canceled() {
                            debug!("Watch canceled for prefix: {}", prefix);
                            return;
                        }

                        // Process each event in the response
                        for event in resp.events() {
                            let watch_event = match event {
                                Ok(e) => {
                                    let event_type = WatchEventType::from(e.event_type());
                                    let key = String::from_utf8_lossy(e.kv().key()).to_string();
                                    let value = e.kv().value().map(|v| {
                                        serde_json::from_slice::<Value>(v).ok()
                                    }).flatten();
                                    let resource_version = e.kv().version();

                                    WatchEvent {
                                        event_type,
                                        key,
                                        value,
                                        resource_version: Some(resource_version),
                                    }
                                }
                                Err(e) => {
                                    warn!("Failed to parse watch event: {:?}", e);
                                    continue;
                                }
                            };

                            if sender.send(watch_event).is_err() {
                                debug!("Watch stream receiver dropped, stopping watcher");
                                return;
                            }
                        }
                    }
                    Err(e) => {
                        warn!("Watch stream error for {}: {:?}", prefix, e);
                        break;
                    }
                }
            }
        });

        Self { receiver }
    }
}

impl futures_util::Stream for WatchStream {
    type Item = Result<WatchEvent>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        use std::task::Poll;

        match self.receiver.poll_recv(cx) {
            Poll::Ready(Some(event)) => Poll::Ready(Some(Ok(event))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}
