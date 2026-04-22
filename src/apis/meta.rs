use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;
use crate::constants::*;

/// ObjectMeta contains metadata for all Kinetal resources
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ObjectMeta {
    /// Name of the resource
    pub name: String,

    /// Namespace of the resource
    pub namespace: String,

    /// Unique identifier for the resource (UID)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,

    /// Resource version for optimistic concurrency
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_version: Option<String>,

    /// Generation - increases on spec changes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation: Option<i64>,

    /// Creation timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_timestamp: Option<i64>,

    /// Deletion timestamp - set when deletion is initiated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deletion_timestamp: Option<i64>,

    /// Labels - key-value pairs for identification
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, String>,

    /// Annotations - key-value pairs for arbitrary metadata
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub annotations: BTreeMap<String, String>,

    /// Owner references - for garbage collection
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owner_references: Vec<OwnerReference>,

    /// Finalizers - prevent deletion until cleared
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub finalizers: Vec<String>,

    /// Deletion grace period in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deletion_grace_period_seconds: Option<i64>,
}

impl ObjectMeta {
    /// Create new ObjectMeta with required fields
    pub fn new(name: impl Into<String>, namespace: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            namespace: namespace.into(),
            uid: Some(Uuid::new_v4().to_string()),
            resource_version: None,
            generation: None,
            creation_timestamp: Some(chrono::Utc::now().timestamp()),
            deletion_timestamp: None,
            labels: BTreeMap::new(),
            annotations: BTreeMap::new(),
            owner_references: Vec::new(),
            finalizers: Vec::new(),
            deletion_grace_period_seconds: None,
        }
    }

    /// Add a label
    pub fn with_label(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.labels.insert(key.into(), value.into());
        self
    }

    /// Add an annotation
    pub fn with_annotation(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.annotations.insert(key.into(), value.into());
        self
    }

    /// Add an owner reference
    pub fn with_owner(mut self, owner: OwnerReference) -> Self {
        self.owner_references.push(owner);
        self
    }

    /// Add a finalizer
    pub fn with_finalizer(mut self, finalizer: impl Into<String>) -> Self {
        self.finalizers.push(finalizer.into());
        self
    }

    /// Check if resource is being deleted
    pub fn is_deleting(&self) -> bool {
        self.deletion_timestamp.is_some()
    }

    /// Get label value
    pub fn get_label(&self, key: &str) -> Option<&String> {
        self.labels.get(key)
    }

    /// Get annotation value
    pub fn get_annotation(&self, key: &str) -> Option<&String> {
        self.annotations.get(key)
    }
}

/// OwnerReference contains enough information to identify the referred object
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OwnerReference {
    /// API version of the referent
    pub api_version: String,

    /// Kind of the referent
    pub kind: String,

    /// Name of the referent
    pub name: String,

    /// UID of the referent
    pub uid: String,

    /// If true, AND if the owner has the "foregroundDeletion" finalizer, then
    /// the owner cannot be deleted from the key-value store until this reference is removed.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub controller: bool,

    /// If true, this reference points to the managing controller
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub block_owner_deletion: bool,
}

impl OwnerReference {
    /// Create new OwnerReference
    pub fn new(
        api_version: impl Into<String>,
        kind: impl Into<String>,
        name: impl Into<String>,
        uid: impl Into<String>,
    ) -> Self {
        Self {
            api_version: api_version.into(),
            kind: kind.into(),
            name: name.into(),
            uid: uid.into(),
            controller: false,
            block_owner_deletion: false,
        }
    }

    /// Create controller owner reference
    pub fn as_controller(mut self) -> Self {
        self.controller = true;
        self
    }

    /// Create blocking owner reference
    pub fn blocking(mut self) -> Self {
        self.block_owner_deletion = true;
        self
    }
}

/// LabelSelector is a label query over a set of resources
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct LabelSelector {
    /// matchLabels is a map of {key,value} pairs
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub match_labels: BTreeMap<String, String>,

    /// matchExpressions is a list of label selector requirements
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub match_expressions: Vec<LabelSelectorRequirement>,
}

impl LabelSelector {
    /// Create new LabelSelector
    pub fn new() -> Self {
        Self::default()
    }

    /// Add match label
    pub fn with_label(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.match_labels.insert(key.into(), value.into());
        self
    }

    /// Check if labels match this selector
    pub fn matches(&self, labels: &BTreeMap<String, String>) -> bool {
        // Check matchLabels
        for (key, value) in &self.match_labels {
            if labels.get(key) != Some(value) {
                return false;
            }
        }

        // Check matchExpressions
        for expr in &self.match_expressions {
            if !expr.matches(labels) {
                return false;
            }
        }

        true
    }
}

/// LabelSelectorRequirement is a selector that contains values, a key, and an operator
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LabelSelectorRequirement {
    pub key: String,
    pub operator: LabelSelectorOperator,
    pub values: Vec<String>,
}

impl LabelSelectorRequirement {
    fn matches(&self, labels: &BTreeMap<String, String>) -> bool {
        let label_value = labels.get(&self.key);

        match self.operator {
            LabelSelectorOperator::Exists => label_value.is_some(),
            LabelSelectorOperator::DoesNotExist => label_value.is_none(),
            LabelSelectorOperator::In => {
                label_value.map_or(false, |v| self.values.contains(v))
            }
            LabelSelectorOperator::NotIn => {
                label_value.map_or(true, |v| !self.values.contains(v))
            }
        }
    }
}

/// LabelSelectorOperator represents a key's relationship to a set of values
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LabelSelectorOperator {
    In,
    NotIn,
    Exists,
    DoesNotExist,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_selector_matches() {
        let mut labels = BTreeMap::new();
        labels.insert("app".to_string(), "web".to_string());
        labels.insert("env".to_string(), "prod".to_string());

        let selector = LabelSelector::new()
            .with_label("app", "web");

        assert!(selector.matches(&labels));

        let selector = LabelSelector::new()
            .with_label("app", "api");

        assert!(!selector.matches(&labels));
    }
}