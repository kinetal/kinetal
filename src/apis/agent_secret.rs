use super::meta::ObjectMeta;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// AgentSecret holds sensitive configuration data for agents
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentSecret {
    pub metadata: ObjectMeta,
    pub data: BTreeMap<String, SecretValue>,
    #[serde(default)]
    pub string_data: BTreeMap<String, String>,
}

impl AgentSecret {
    pub fn new(metadata: ObjectMeta, data: BTreeMap<String, SecretValue>) -> Self {
        Self {
            metadata,
            data,
            string_data: BTreeMap::new(),
        }
    }
}

/// SecretValue stores secret data encoded as base64
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SecretValue {
    /// Base64 encoded data
    pub data: String,
}

impl SecretValue {
    pub fn from_bytes(data: Vec<u8>) -> Self {
        use base64::{Engine as _, engine::general_purpose};
        Self {
            data: general_purpose::STANDARD.encode(&data),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        use base64::{Engine as _, engine::general_purpose};
        general_purpose::STANDARD
            .decode(&self.data)
            .unwrap_or_default()
    }
}
