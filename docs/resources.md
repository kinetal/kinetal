# 资源类型

本文档详细介绍 Kinetal 中的所有资源类型。

## 资源层次结构

```
Namespace（命名空间）
├── AgentDeployment
│   └── AgentReplicaSet
│       └── AgentPod
│           └── Agent[]
├── AgentService
├── AgentConfig
└── AgentSecret

KinNode（节点，集群级别）
```

## AgentPod

### 概述

AgentPod 是 Kinetal 中最小的部署单元，类似于 Kubernetes 的 Pod。一个 AgentPod 可以包含一个或多个协同工作的 Agent。

### 核心特性

- **原子性**：Pod 内的 Agent 一起调度、一起生命周期
- **共享上下文**：Agent 间可以共享内存和通信
- **网络隔离**：每个 Pod 有独立的网络命名空间
- **存储共享**：Agent 间可以共享存储卷

### 生命周期

```
Pending → Running → Succeeded/Failed/Terminated
           ↺ (根据 restartPolicy 可重启)
```

### 状态转换

| 当前状态 | 可转换到 |
|---------|---------|
| Pending | Running |
| Running | Succeeded, Failed, Terminated |
| Succeeded | - (终态) |
| Failed | Running (如果重启) |
| Terminated | - (终态) |

## AgentDeployment

### 概述

AgentDeployment 提供声明式的更新机制，管理无状态 AgentPod 的副本集。

### 核心特性

- **滚动更新**：逐步替换旧 Pod，确保服务可用
- **版本管理**：保留历史版本，支持回滚
- **暂停/恢夏**：可以暂停更新进行调试
- **进度跟踪**：实时显示更新进度

### 更新策略

#### RollingUpdate（滚动更新）

默认策略，特点：
- 逐步替换 Pod，确保最小可用副本
- 可配置 maxUnavailable 和 maxSurge
- 更新失败时自动回滚

#### Recreate（重建更新）

先删除所有旧 Pod 再创建新 Pod：
- 会导致短暂的服务中断
- 适合需要完全重建的场景

## AgentReplicaSet

### 概述

AgentReplicaSet 是 Deployment 的中间资源，负责维护稳定的副本数量。

### 核心特性

- **期望状态管理**：确保运行指定数量的 Pod
- **自愈能力**：Pod 故障时自动重建
- **标签选择**：精确控制管理的 Pod

### 与 Deployment 的关系

```
AgentDeployment (用户声明)
    ↓ 创建/更新
AgentReplicaSet (中间层)
    ↓ 管理副本
AgentPod (实际运行)
```

## AgentService

### 概述

AgentService 定义一组 AgentPod 的访问策略，提供服务发现和负载均衡。

### 服务类型

| 类型 | 说明 | 使用场景 |
|-----|------|---------|
| ClusterIP | 集群内部虚拟 IP | 内部服务调用 |
| NodePort | 每个节点端口映射 | 外部访问（简单） |
| LoadBalancer | 云厂商负载均衡器 | 生产环境外部访问 |
| ExternalName | DNS CNAME 映射 | 集成外部服务 |

### 会话亲和性

控制请求是否总是路由到同一个 Pod：
- **ClientIP**：同一客户端 IP 的请求到同一 Pod
- **None**：随机路由（默认）

## KinNode

### 概述

KinNode 代表一个工作节点，运行 kinlet 代理。

### 核心特性

- **资源上报**：定期上报 CPU、内存、GPU 容量
- **健康检查**：节点异常时自动标记为 NotReady
- **污点管理**：支持专用节点调度
- **标签机制**：灵活的节点分组

### 节点条件

| 条件 | 说明 |
|-----|-----|
| Ready | 节点健康，可接收 Pod |
| MemoryPressure | 内存压力 |
| DiskPressure | 磁盘压力 |
| PIDPressure | PID 压力 |
| NetworkUnavailable | 网络不可用 |

## AgentConfig

### 概述

AgentConfig 存储非敏感的配置数据。

### 使用场景

- Agent 系统提示词模板
- 参数化配置
- 环境变量注入

### 最佳实践

- 使用标签区分不同环境
- 配置变更后重启关联 Pod
- 使用 ConfigMap 管理通用配置

## AgentSecret

### 概述

AgentSecret 存储敏感数据，如 API 密钥、证书等。

### 安全特性

- **base64 编码**：存储数据经过编码
- **命名空间隔离**：仅同一命名空间可访问
- **最小权限**：按需配置访问权限

### 使用场景

- LLM API 密钥
- 数据库连接字符串
- TLS 证书
- 私钥文件

## Namespace

### 概述

Namespace 提供资源隔离，允许在同一集群中创建多个虚拟集群。

### 使用场景

- 多环境：dev/staging/prod
- 多团队：team-a/team-b
- 多租户：tenant-1/tenant-2

### 隔离级别

- **资源隔离**：不同命名空间的资源不重叠
- **策略隔离**：可以配置命名空间级别的策略
- **配额隔离**：每个命名空间可以设置资源配额

## 资源关系图

```
┌─────────────────────────────────────────────────────────┐
│                     AgentDeployment                    │
│                                                        │
│  ┌──────────────────────────────────────────┐                │
│  │        AgentReplicaSet              │                │
│  │                                         │                │
│  │  ┌────────┐  ┌────────┐  ┌───────┐ │                │
│  │  │AgentPod│  │AgentPod│  │AgentPod│ │                │
│  │  └────────┘  └────────┘  └───────┘ │                │
│  │        │            │            │      │                │
│  │        └────────────┴────────────┘      │                │
│  │                OwnerReference             │                │
│  └──────────────────────────────────────────┘                │
│                                                        │
└─────────────────────────────────────────────────────────┘

         ┌─────────────────┐
         │  AgentService   │
         │  (通过选择器)    │
         └─────────────────┘
                   │
                   │ (匹配 labels)
                   │
         ┌─────────────────┐
         │    AgentPod    │
         │   app: my-app   │
         └─────────────────┘
```

## 标签和选择器

### 标签 (Labels)

键值对元数据，用于组织和选择资源：

```yaml
metadata:
  labels:
    app: my-application
    version: v1.0.0
    environment: production
    tier: frontend
```

### 选择器 (Selectors)

基于标签筛选资源的规则：

```yaml
# 精确匹配
selector:
  matchLabels:
    app: my-app

# 集合匹配
selector:
  matchLabels:
    app: my-app
    environment: production

# 表达式匹配
selector:
  matchExpressions:
    - key: environment
      operator: In
      values: [staging, production]
    - key: tier
      operator: NotIn
      values: [database]
```

### 操作符

| 操作符 | 说明 |
|-------|-----|
| In | 值在列表中 |
| NotIn | 值不在列表中 |
| Exists | 键存在 |
| DoesNotExist | 键不存在 |

## 注解 (Annotations)

用于存储非标识性元数据：

```yaml
metadata:
  annotations:
    description: "This agent handles customer inquiries"
    owner: "team-platform"
    kinetal.io/last-applied-config: "..."
    deployment.kinetal.io/revision: "3"
```

## 最终izers (Finalizers)

用于防止资源被意外删除：

```yaml
metadata:
  finalizers:
    - kinetal.io/pod-protection
```

### 工作流程

1. 用户请求删除资源
2. 设置 deletionTimestamp，但保留资源
3. 控制器检测到删除请求
4. 执行清理操作
5. 移除 finalizer
6. 资源被真正删除

## 生成器 (Generation)

每次 spec 变更时递增：

```yaml
metadata:
  generation: 5  # spec 已变更 5 次
```

## 资源版本 (ResourceVersion)

用于乐观并发控制：

```yaml
metadata:
  resourceVersion: "12345"
```

### 更新冲突处理

```bash
# 获取资源
GET /api/v1/agentpods/my-pod
# resourceVersion: 12345

# 另一客户端同时更新
PUT /api/v1/agentpods/my-pod
# resourceVersion: 12345

# 本地客户端尝试更新（旧版本）
PUT /api/v1/agentpods/my-pod
# resourceVersion: 12345 (冲突！)
# 返回 409 Conflict
```

## 资源配额（规划中）

限制命名空间内的资源使用：

```yaml
apiVersion: kinetal.io/v1
kind: ResourceQuota
metadata:
  name: compute-resources
  namespace: my-namespace
spec:
  hard:
    pods: "10"
    requests.cpu: "4"
    requests.memory: "8Gi"
```

## 资源限制（规划中）

限制单个 Pod 的资源使用：

```yaml
apiVersion: kinetal.io/v1
kind: LimitRange
metadata:
  name: pod-limits
  namespace: my-namespace
spec:
  limits:
  - type: Container
    default:
      cpu: "500m"
      memory: "512Mi"
    defaultRequest:
      cpu: "250m"
      memory: "256Mi"
```