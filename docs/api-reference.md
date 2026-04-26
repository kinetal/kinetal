# API 参考

本文档提供 Kinetal API 的详细参考。

说明：本文中的字段名以序列化后的 `snake_case` 为准，和 YAML / JSON 配置保持一致。

## 认证

所有 API 请求需要提供认证信息：

```bash
# Bearer Token
curl -H "Authorization: Bearer <token>" https://api.kinetal.io/api/v1/agentpods

# Client Certificate
curl --cert client.crt --key client.key https://api.kinetal.io/api/v1/agentpods
```

## AgentPod

AgentPod 是 Kinetal 中最小的部署单元。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| spec | AgentPodSpec | 是 | Pod 规格 |
| status | AgentPodStatus | 否 | Pod 状态（系统维护） |

### AgentPodSpec

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| agents | Vec<AgentSpec> | 是 | Agent 配置列表 |
| resources | ResourceRequirements | 否 | 资源请求和限制 |
| node_name | String | 否 | 调度到的节点名 |
| node_selector | BTreeMap<String, String> | 否 | 节点选择器 |
| restart_policy | RestartPolicy | 否 | 重启策略（默认 Always） |
| communication | CommunicationMode | 否 | Agent 间通信模式 |
| affinity | Affinity | 否 | 节点亲和性配置 |
| tolerations | Vec<Toleration> | 否 | 容忍污点列表 |

### AgentSpec

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| name | String | 是 | Agent 名称（Pod 内唯一） |
| image | String | 是 | Agent 镜像 |
| role | AgentRole | 否 | Agent 角色（默认 Worker） |
| system_prompt | String | 否 | 系统提示词 |
| tools | Vec<ToolReference> | 否 | 工具列表 |
| memory | MemoryConfig | 否 | 记忆配置 |
| llm_config | LlmConfig | 否 | LLM 配置 |
| env | BTreeMap<String, String> | 否 | 环境变量 |
| resources | ResourceRequirements | 否 | 资源请求和限制 |

### AgentPodStatus

| 字段 | 类型 | 说明 |
|-----|------|-----|
| phase | AgentPodPhase | Pod 阶段 |
| conditions | Vec<AgentPodCondition> | 状态条件 |
| agent_statuses | Vec<AgentStatus> | 各 Agent 状态 |
| pod_ip | String | Pod IP |
| node_name | String | 调度的节点 |
| start_time | i64 | 开始时间戳 |
| message | String | 状态消息 |

### AgentPodPhase

| 值 | 说明 |
|---|-----|
| Pending | 等待调度 |
| Running | 运行中 |
| Succeeded | 成功完成 |
| Failed | 失败 |
| Terminated | 已终止 |
| Unknown | 未知状态 |

### AgentRole

| 值 | 说明 |
|---|-----|
| Worker | 执行具体任务 |
| Leader | 协调其他 Agent |
| Specialist | 专业领域专家 |
| Orchestrator | 编排多个 Agent 协作 |

### CommunicationMode

| 值 | 说明 |
|---|-----|
| SharedMemory | 共享内存（默认） |
| Http | HTTP 通信 |
| Grpc | gRPC 通信 |
| PubSub | 发布订阅 |

### RestartPolicy

| 值 | 说明 |
|---|-----|
| Always | 总是重启 |
| OnFailure | 失败时重启 |
| Never | 从不重启 |

## AgentDeployment

AgentDeployment 管理无状态 AgentPod 的部署。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| spec | AgentDeploymentSpec | 是 | 部署规格 |
| status | AgentDeploymentStatus | 否 | 部署状态（系统维护） |

### AgentDeploymentSpec

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| replicas | i32 | 是 | 期望副本数 |
| selector | LabelSelector | 是 | 选择器 |
| template | AgentPodTemplateSpec | 是 | Pod 模板 |
| strategy | DeploymentStrategy | 否 | 更新策略 |
| min_ready_seconds | i32 | 否 | 最小就绪时间（秒） |
| revision_history_limit | Option<i32> | 否 | 保留历史版本数 |
| paused | bool | 否 | 是否暂停（默认 false） |
| progress_deadline_seconds | Option<i32> | 否 | 进度超时时间 |

### DeploymentStrategyType

| 值 | 说明 |
|---|-----|
| RollingUpdate | 滚动更新（默认） |
| Recreate | 重建更新 |

### RollingUpdateDeployment

| 字段 | 类型 | 说明 |
|-----|------|-----|
| max_unavailable | Option<i32> | 最大不可用数 |
| max_surge | Option<i32> | 最大激增数 |

## AgentReplicaSet

AgentReplicaSet 维护稳定的 AgentPod 副本集。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| spec | AgentReplicaSetSpec | 是 | 副本集规格 |
| status | AgentReplicaSetStatus | 否 | 副本集状态（系统维护） |

### AgentReplicaSetSpec

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| replicas | i32 | 是 | 期望副本数 |
| min_ready_seconds | i32 | 否 | 最小就绪时间 |
| selector | LabelSelector | 是 | 选择器 |
| template | AgentPodTemplateSpec | 是 | Pod 模板 |

## AgentService

AgentService 定义 AgentPod 的访问策略。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| spec | AgentServiceSpec | 是 | 服务规格 |
| status | AgentServiceStatus | 否 | 服务状态（系统维护） |

### AgentServiceSpec

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| type | ServiceType | 否 | 服务类型（默认 ClusterIP） |
| ports | Vec<ServicePort> | 是 | 端口列表 |
| selector | LabelSelector | 是 | 选择器 |
| cluster_ip | Option<String> | 否 | 集群 IP |
| external_ips | Vec<String> | 否 | 外部 IP 列表 |
| session_affinity | Option<String> | 否 | 会话亲和性 |

### ServiceType

| 值 | 说明 |
|---|-----|
| ClusterIP | 集群内部访问（默认） |
| NodePort | 节点端口访问 |
| LoadBalancer | 负载均衡器 |
| ExternalName | 外部名称 |

### ServicePort

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| name | String | 是 | 端口名称 |
| protocol | String | 否 | 协议（默认 TCP） |
| port | i32 | 是 | 服务端口 |
| target_port | Option<i32> | 否 | 目标端口 |
| node_port | Option<i32> | 否 | 节点端口 |

## KinNode

KinNode 代表一个工作节点。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| spec | KinNodeSpec | 是 | 节点规格 |
| status | KinNodeStatus | 否 | 节点状态（系统维护） |

### KinNodeSpec

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| unschedulable | bool | 否 | 不可调度（默认 false） |
| taints | Vec<Taint> | 否 | 污点列表 |
| labels | BTreeMap<String, String> | 否 | 节点标签 |

### Taint

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| key | String | 是 | 污点键 |
| value | String | 是 | 污点值 |
| effect | TaintEffect | 是 | 污点效果 |

### TaintEffect

| 值 | 说明 |
|---|-----|
| NoSchedule | 不调度（除非容忍） |
| PreferNoSchedule | 尽量不调度 |
| NoExecute | 不调度且驱逐现有 Pod |

## AgentConfig

AgentConfig 存储配置数据。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| data | BTreeMap<String, ConfigValue> | 是 | 配置数据 |

### ConfigValue

支持多种值类型：

```rust
pub enum ConfigValue {
    String(String),
    Number(i64),
    Float(f64),
    Boolean(bool),
}
```

## AgentSecret

AgentSecret 存储敏感数据。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| data | BTreeMap<String, SecretValue> | 是 | 敏感数据（base64） |
| stringData | BTreeMap<String, String> | 否 | 明文数据（自动编码） |

## Namespace

Namespace 提供资源隔离。

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|-----|------|-----|-----|
| metadata | ObjectMeta | 是 | 资源元数据 |
| spec | NamespaceSpec | 否 | 命名空间规格 |
| status | NamespaceStatus | 否 | 命名空间状态（系统维护） |

### NamespacePhase

| 值 | 说明 |
|---|-----|
| Active | 活跃 |
| Terminating | 正在终止 |

## REST API 端点

### AgentPod

```
GET    /api/v1/namespaces/{namespace}/agentpods/{name}
POST   /api/v1/namespaces/{namespace}/agentpods
PUT    /api/v1/namespaces/{namespace}/agentpods/{name}
DELETE /api/v1/namespaces/{namespace}/agentpods/{name}
GET    /api/v1/namespaces/{namespace}/agentpods
```

### AgentDeployment

```
GET    /api/v1/namespaces/{namespace}/agentdeployments/{name}
POST   /api/v1/namespaces/{namespace}/agentdeployments
PUT    /api/v1/namespaces/{namespace}/agentdeployments/{name}
DELETE /api/v1/namespaces/{namespace}/agentdeployments/{name}
GET    /api/v1/namespaces/{namespace}/agentdeployments
```

### AgentReplicaSet

```
GET    /api/v1/namespaces/{namespace}/agentreplicasets/{name}
POST   /api/v1/namespaces/{namespace}/agentreplicasets
PUT    /api/v1/namespaces/{namespace}/agentreplicasets/{name}
DELETE /api/v1/namespaces/{namespace}/agentreplicasets/{name}
GET    /api/v1/namespaces/{namespace}/agentreplicasets
```

### AgentService

```
GET    /api/v1/namespaces/{namespace}/agentservices/{name}
POST   /api/v1/namespaces/{namespace}/agentservices
PUT    /api/v1/namespaces/{namespace}/agentservices/{name}
DELETE /api/v1/namespaces/{namespace}/agentservices/{name}
GET    /api/v1/namespaces/{namespace}/agentservices
```

### KinNode

```
GET    /api/v1/nodes/{name}
POST   /api/v1/nodes
DELETE /api/v1/nodes/{name}
GET    /api/v1/nodes
```

### Namespace

```
GET    /api/v1/namespaces/{name}
POST   /api/v1/namespaces
DELETE /api/v1/namespaces/{name}
GET    /api/v1/namespaces
```

### AgentConfig

```
GET    /api/v1/namespaces/{namespace}/agentconfigs/{name}
POST   /api/v1/namespaces/{namespace}/agentconfigs
PUT    /api/v1/namespaces/{namespace}/agentconfigs/{name}
DELETE /api/v1/namespaces/{namespace}/agentconfigs/{name}
GET    /api/v1/namespaces/{namespace}/agentconfigs
```

### AgentSecret

```
GET    /api/v1/namespaces/{namespace}/agentsecrets/{name}
POST   /api/v1/namespaces/{namespace}/agentsecrets
PUT    /api/v1/namespaces/{namespace}/agentsecrets/{name}
DELETE /api/v1/namespaces/{namespace}/agentsecrets/{name}
GET    /api/v1/namespaces/{namespace}/agentsecrets
```

## 响应格式

### 成功响应

```json
{
  "kind": "AgentPod",
  "apiVersion": "kinetal.io/v1",
  "metadata": {
    "name": "my-pod",
    "namespace": "default",
    "uid": "123e4567-e89b-12d3-a456-426614174000",
    "creationTimestamp": 1640000000
  },
  "spec": { ... },
  "status": { ... }
}
```

### 列表响应

```json
{
  "kind": "AgentPodList",
  "apiVersion": "kinetal.io/v1",
  "items": [
    { "kind": "AgentPod", ... },
    { "kind": "AgentPod", ... }
  ]
}
```

### 错误响应

```json
{
  "kind": "Status",
  "apiVersion": "kinetal.io/v1",
  "metadata": {},
  "status": "Failure",
  "message": "AgentPod not found",
  "reason": "NotFound",
  "details": {},
  "code": 404
}
```

## 状态码

| 代码 | 说明 |
|-----|-----|
| 200 | OK |
| 201 | Created |
| 204 | No Content |
| 400 | Bad Request |
| 401 | Unauthorized |
| 403 | Forbidden |
| 404 | Not Found |
| 409 | Conflict |
| 422 | Unprocessable Entity |
| 500 | Internal Server Error |
