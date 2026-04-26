// Kinetal - Core library for Agent Orchestration Management System
//
// This library provides the core types, client, and utilities used across
// all Kinetal components (apiserver, kin-controller, kin-scheduler, kinlet, kinctl).

pub mod apis;
pub mod ari;
pub mod client;
pub mod constants;
pub mod error;

// Component modules
pub mod apiserver;
pub mod controller;
pub mod kinctl;
pub mod kinlet;
pub mod scheduler;

// Re-export commonly used types
pub use apis::{
    agent_config::{AgentConfig, ConfigValue},
    agent_deployment::{
        AgentDeployment, AgentDeploymentSpec, AgentDeploymentStatus, AgentPodTemplateSpec,
        RolloutConfig,
    },
    agent_pod::{
        AgentPhase, AgentPod, AgentPodPhase, AgentPodSpec, AgentPodStatus, AgentSpec, AgentStatus,
        CommunicationMode, NodeSelector, RestartPolicy,
    },
    agent_policy::{AgentPolicy, AgentPolicySpec, AgentPolicyStatus},
    agent_replica_set::{AgentReplicaSet, AgentReplicaSetSpec, AgentReplicaSetStatus},
    agent_secret::{AgentSecret, SecretValue},
    agent_service::{AgentService, AgentServiceSpec, AgentServiceStatus, ServicePort, ServiceType},
    agent_workflow::{
        AgentWorkflow, AgentWorkflowSpec, AgentWorkflowStatus, WorkflowPhase, WorkflowTaskPhase,
        WorkflowTaskSpec, WorkflowTaskStatus,
    },
    kin_node::{KinNode, KinNodePhase, KinNodeSpec, KinNodeStatus, NodeResources},
    meta::{LabelSelector, ObjectMeta, OwnerReference},
    namespace::Namespace,
};

pub use client::{Client, WatchEvent, WatchEventType, WatchStream};
pub use constants::*;
pub use error::{Error, Result};

// ARI (Agent Runtime Interface) exports
pub use ari::{
    ClaudeCodeRuntime, CodeRuntime, OpenClawRuntime, RuntimeService,
    traits::{AgentRuntime, AgentRuntimeFactory},
    types::*,
};
