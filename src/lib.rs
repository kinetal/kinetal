// Kinetal - Core library for Agent Orchestration Management System
//
// This library provides the core types, client, and utilities used across
// all Kinetal components (apiserver, kin-controller, kin-scheduler, kinlet, kinctl).

pub mod apis;
pub mod client;
pub mod constants;
pub mod error;
pub mod ari;

// Component modules
pub mod apiserver;
pub mod scheduler;
pub mod controller;
pub mod kinctl;
pub mod kinlet;

// Re-export commonly used types
pub use apis::{
    agent_config::{AgentConfig, ConfigValue},
    agent_deployment::{AgentDeployment, AgentDeploymentSpec, AgentDeploymentStatus, AgentPodTemplateSpec, RolloutConfig},
    agent_pod::{AgentPod, AgentPodPhase, AgentPodSpec, AgentPodStatus, AgentSpec, AgentPhase, AgentStatus, CommunicationMode, RestartPolicy, NodeSelector},
    agent_replica_set::{AgentReplicaSet, AgentReplicaSetSpec, AgentReplicaSetStatus},
    agent_secret::{AgentSecret, SecretValue},
    agent_service::{AgentService, AgentServiceSpec, AgentServiceStatus, ServicePort, ServiceType},
    kin_node::{KinNode, KinNodePhase, KinNodeSpec, KinNodeStatus, NodeResources},
    meta::{LabelSelector, ObjectMeta, OwnerReference},
    namespace::Namespace,
};

pub use client::{Client, WatchStream, WatchEvent, WatchEventType};
pub use error::{Error, Result};
pub use constants::*;

// ARI (Agent Runtime Interface) exports
pub use ari::{
    types::*,
    traits::{AgentRuntime, AgentRuntimeFactory},
    RuntimeService,
    ClaudeCodeRuntime,
    CodeRuntime,
    OpenClawRuntime,
};