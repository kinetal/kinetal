use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use super::meta::ObjectMeta;

/// AgentConfig holds configuration data for agents
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentConfig {
    pub metadata: ObjectMeta,
    pub data: BTreeMap<String, ConfigValue>,
}

impl AgentConfig {
    pub fn new(metadata: ObjectMeta, data: BTreeMap<String, ConfigValue>) -> Self {
        Self { metadata, data }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ConfigValue {
    String(String),
    Number(i64),
    Float(f64),
    Boolean(bool),
}
