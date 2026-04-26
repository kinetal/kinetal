/// Kinetal API version
pub const API_VERSION: &str = "v1";

/// Default namespace
pub const DEFAULT_NAMESPACE: &str = "default";

/// System namespace
pub const SYSTEM_NAMESPACE: &str = "kin-system";

/// etcd key prefix for kinetal resources
pub const ETCD_PREFIX: &str = "/kinetal";

/// Resource type keys
pub mod resource_types {
    pub const AGENT_POD: &str = "agentpods";
    pub const AGENT_DEPLOYMENT: &str = "agentdeployments";
    pub const AGENT_REPLICA_SET: &str = "agentreplicasets";
    pub const AGENT_SERVICE: &str = "agentservices";
    pub const KIN_NODE: &str = "kinnodes";
    pub const AGENT_CONFIG: &str = "agentconfigs";
    pub const AGENT_SECRET: &str = "agentsecrets";
    pub const NAMESPACE: &str = "namespaces";
}

/// Default field selectors
pub mod field_selectors {
    pub const NAME: &str = "metadata.name";
    pub const NAMESPACE: &str = "metadata.namespace";
    pub const PHASE: &str = "status.phase";
    pub const NODE_NAME: &str = "spec.nodeName";
}

/// Default label selectors
pub mod label_selectors {
    pub const APP_NAME: &str = "app.kinetal.io/name";
    pub const APP_COMPONENT: &str = "app.kinetal.io/component";
    pub const APP_VERSION: &str = "app.kinetal.io/version";
    pub const MANAGED_BY: &str = "app.kinetal.io/managed-by";
    pub const INSTANCE: &str = "app.kinetal.io/instance";
}

/// Annotation keys
pub mod annotations {
    pub const LAST_APPLIED_CONFIG: &str = "kinetal.io/last-applied-config";
    pub const DEPLOYMENT_ID: &str = "deployment.kinetal.io/id";
    pub const REVISION: &str = "deployment.kinetal.io/revision";
}

/// Finalizer keys
pub mod finalizers {
    pub const KIN_POD_PROTECTION: &str = "kinetal.io/pod-protection";
}

/// Default resource limits
pub mod defaults {
    pub const DEFAULT_POD_GRACE_PERIOD_SECONDS: i64 = 30;
    pub const DEFAULT_TERMINATION_MESSAGE_PATH: &str = "/dev/termination-log";
    pub const DEFAULT_ACTIVE_DEADLINE_SECONDS: i64 = 86400;
    pub const DEFAULT_MAX_RESTART_COUNT: i32 = 5;
}

/// etcd configuration defaults
pub mod etcd {
    pub const DEFAULT_ENDPOINT: &str = "http://localhost:2379";
    pub const DEFAULT_CONNECTION_TIMEOUT_SECS: u64 = 5;
    pub const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 10;
}

/// gRPC configuration defaults
pub mod grpc {
    pub const DEFAULT_KINLET_PORT: u16 = 10500;
    pub const DEFAULT_MAX_MESSAGE_SIZE: usize = 4 * 1024 * 1024; // 4MB
    pub const DEFAULT_CONNECTION_TIMEOUT_SECS: u64 = 5;
}

/// API server configuration defaults
pub mod api {
    pub const DEFAULT_PORT: u16 = 8080;
    pub const DEFAULT_BIND_ADDRESS: &str = "0.0.0.0";
    pub const DEFAULT_SHUTDOWN_TIMEOUT_SECS: u64 = 30;
}

/// Controller configuration defaults
pub mod controller {
    pub const DEFAULT_RECONCILE_INTERVAL_SECS: u64 = 10;
    pub const DEFAULT_CONCURRENCY: usize = 10;
}

/// Scheduler configuration defaults
pub mod scheduler {
    pub const DEFAULT_SCHEDULING_TIMEOUT_SECS: u64 = 30;
    pub const DEFAULT_MAX_PODS_PER_NODE: i32 = 110;
}
