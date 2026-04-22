# 架构设计

本文档详细描述 Kinetal 的系统架构和设计理念。

## 设计理念

Kinetal 的设计深受 Kubernetes 启发，将 AI Agent 视为一等公民。核心理念包括：

1. **声明式 API**：用户声明期望状态，系统负责达成
2. **控制器模式**：持续调谐实际状态向期望状态收敛
3. **微服务架构**：各组件松耦合，通过 etcd 通信
4. **可扩展性**：支持自定义调度策略和控制器

## 系统架构

```
┌─────────────────────────────────────────────────────────────────────┐
│                           用户层                                     │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                  │
│  │   kinctl    │  │  Dashboard  │  │   SDK/API   │                  │
│  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘                  │
└─────────┼────────────────┼────────────────┼──────────────────────────┘
          │                │                │
          └────────────────┴────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────────┐
│                        控制平面 (Control Plane)                       │
│                                                                      │
│  ┌───────────────────────────────────────────────────────────────┐  │
│  │                      kin-apiserver                             │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐            │  │
│  │  │   REST API  │  │ 验证/准入   │  │  Webhooks   │            │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘            │  │
│  └───────────────────────────────────────────────────────────────┘  │
│                                                                      │
│  ┌──────────────────────┐  ┌────────────────────────────────────┐   │
│  │    kin-scheduler     │  │        kin-controller              │   │
│  │                      │  │                                    │   │
│  │  ┌────────────────┐  │  │  ┌─────────────────────────────┐  │   │
│  │  │ Predicate 检查 │  │  │  │  DeploymentController       │  │   │
│  │  ├────────────────┤  │  │  ├─────────────────────────────┤  │   │
│  │  │ Priority 评分  │  │  │  │  ReplicaSetController       │  │   │
│  │  ├────────────────┤  │  │  ├─────────────────────────────┤  │   │
│  │  │ 绑定决策      │  │  │  │  NodeController (规划中)    │  │   │
│  │  └────────────────┘  │  │  └─────────────────────────────┘  │   │
│  └──────────────────────┘  └────────────────────────────────────┘   │
│                                                                      │
│  ┌───────────────────────────────────────────────────────────────┐  │
│  │                         etcd                                   │  │
│  │              (分布式键值存储 / 状态一致性)                       │  │
│  └───────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────────┐
│                        数据平面 (Data Plane)                          │
│                                                                      │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │                          kinlet                               │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │    │
│  │  │ gRPC Server │  │ Agent Manager│  │Memory Manager│          │    │
│  │  └─────────────┘  └─────────────┘  └─────────────┘          │    │
│  │                                                               │    │
│  │  ┌─────────────────────────────────────────────────────────┐ │    │
│  │  │                    Agent Runtime                         │ │    │
│  │  │  ┌────────┐  ┌────────┐  ┌────────┐  ┌────────┐        │ │    │
│  │  │  │Agent 1 │  │Agent 2 │  │Agent 3 │  │Agent N │        │ │    │
│  │  │  └────────┘  └────────┘  └────────┘  └────────┘        │ │    │
│  │  └─────────────────────────────────────────────────────────┘ │    │
│  └─────────────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────────┘
```

## 组件详解

### kin-apiserver

API 服务器是控制平面的入口，负责：

- **REST API**：提供资源的 CRUD 操作
- **认证授权**：验证请求身份和权限
- **准入控制**：验证和修改资源请求
- **etcd 交互**：持久化存储资源状态

#### API 路由

```
/api/v1/namespaces/{namespace}/agentpods/{name}
/api/v1/namespaces/{namespace}/agentdeployments/{name}
/api/v1/namespaces/{namespace}/agentreplicasets/{name}
/api/v1/namespaces/{namespace}/agentservices/{name}
/api/v1/namespaces/{namespace}/agentconfigs/{name}
/api/v1/namespaces/{namespace}/agentsecrets/{name}
/api/v1/nodes/{name}
/api/v1/namespaces/{name}
```

### kin-scheduler

调度器负责将 AgentPod 绑定到合适的节点：

#### 调度流程

1. **Predicate 过滤**：排除不满足条件的节点
   - NodeSelector 匹配
   - 污点/容忍检查
   - 资源容量检查
   - 节点亲和性检查

2. **Priority 评分**：对候选节点打分
   - 负载均衡策略
   - 资源利用率
   - 亲和性偏好

3. **绑定**：将 Pod 绑定到得分最高的节点

### kin-controller

控制器管理器运行多个控制器，每个控制器负责一种资源类型：

#### Deployment Controller

```
AgentDeployment -> AgentReplicaSet -> AgentPod
```

- 监听 Deployment 变更
- 创建/更新 ReplicaSet
- 管理滚动更新策略

#### ReplicaSet Controller

- 维护期望副本数
- 创建/删除 Pod
- 更新状态信息

### kinlet

Kinlet 是运行在每个工作节点上的代理：

#### 主要职责

1. **节点注册**：向控制平面注册节点信息
2. **心跳上报**：定期更新节点状态
3. **Pod 生命周期管理**：
   - 启动/停止 Agent
   - 状态同步
4. **Agent 管理**：
   - 调用 LLM API
   - 管理工具执行
   - 维护 Agent 内存

## 数据模型

### 资源层次结构

```
Namespace
├── AgentDeployment
│   └── AgentReplicaSet
│       └── AgentPod
│           └── Agent[]
├── AgentService
├── AgentConfig
└── AgentSecret

KinNode (集群级别)
```

### 元数据 (ObjectMeta)

所有资源共享的元数据字段：

```rust
pub struct ObjectMeta {
    pub name: String,
    pub namespace: String,
    pub uid: Option<String>,
    pub resource_version: Option<String>,
    pub generation: Option<i64>,
    pub creation_timestamp: Option<i64>,
    pub deletion_timestamp: Option<i64>,
    pub labels: BTreeMap<String, String>,
    pub annotations: BTreeMap<String, String>,
    pub owner_references: Vec<OwnerReference>,
    pub finalizers: Vec<String>,
}
```

## etcd 数据布局

```
/kinetal/
├── agentpods/
│   ├── default/
│   │   ├── pod-1
│   │   └── pod-2
│   └── production/
│       └── pod-3
├── agentdeployments/
│   └── default/
│       └── deployment-1
├── agentreplicasets/
│   └── default/
│       └── replicaset-1
├── kinnodes/
│   ├── node-1
│   └── node-2
└── namespaces/
    ├── default
    └── production
```

## 通信协议

### kinlet gRPC 服务

```protobuf
service KinletService {
    rpc GetNodeStatus(GetNodeStatusRequest) returns (GetNodeStatusResponse);
    rpc CreateAgentPod(CreateAgentPodRequest) returns (CreateAgentPodResponse);
    rpc DeleteAgentPod(DeleteAgentPodRequest) returns (DeleteAgentPodResponse);
    rpc GetAgentPodStatus(GetAgentPodStatusRequest) returns (GetAgentPodStatusResponse);
    rpc ListAgentPods(ListAgentPodsRequest) returns (ListAgentPodsResponse);
    rpc StreamEvents(StreamEventsRequest) returns (stream AgentPodEvent);
    rpc ExecuteTool(ExecuteToolRequest) returns (ExecuteToolResponse);
    rpc UpdateMemory(UpdateMemoryRequest) returns (UpdateMemoryResponse);
}
```

## 控制器模式

### 调谐循环 (Reconciliation Loop)

```rust
async fn reconcile(&self) -> Result<()> {
    // 1. 获取期望状态
    let desired = self.get_desired_state().await?;

    // 2. 获取实际状态
    let current = self.get_current_state().await?;

    // 3. 计算差异
    let diff = self.compute_diff(&desired, &current);

    // 4. 执行动作
    for action in diff.actions {
        self.execute_action(action).await?;
    }

    // 5. 更新状态
    self.update_status().await?;

    Ok(())
}
```

## 扩展点

### 自定义调度器

可以通过实现 `SchedulerPlugin` trait 来自定义调度逻辑：

```rust
#[async_trait]
pub trait SchedulerPlugin: Send + Sync {
    /// 过滤节点
    async fn filter(&self, pod: &AgentPod, node: &KinNode) -> bool;

    /// 评分节点
    async fn score(&self, pod: &AgentPod, node: &KinNode) -> i64;
}
```

### 自定义控制器

可以通过实现 `Controller` trait 来添加新的控制器：

```rust
#[async_trait]
pub trait Controller: Send + Sync {
    /// 资源类型
    fn resource_type(&self) -> &str;

    /// 调谐单个资源
    async fn reconcile(&self, key: &str) -> Result<()>;
}
```