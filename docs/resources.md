# 资源类型

本文档描述 Kinetal 的核心资源模型。这里的重点不是“对象越像 Kubernetes 越好”，而是让资源足够表达 **Agent 编排与调度** 所需的语义。

## 资源层次

```text
Namespace
├── AgentDeployment
│   └── AgentReplicaSet
│       └── AgentPod
│           └── Agent[]
├── AgentService
├── AgentConfig
└── AgentSecret

KinNode（集群级）
```

## AgentPod

AgentPod 是最小的调度和执行单元。它表示一组在同一运行环境中协作的 Agent。

### 适合表达什么

- 多 Agent 共享上下文
- 一个主 Agent + 多个专家 Agent
- 需要共同使用工具和 memory 的执行单元

### 主要字段

- `agents`：Agent 列表
- `resources`：Pod 级资源需求
- `node_name`：调度结果
- `node_selector`：节点硬约束
- `restart_policy`：重启策略
- `communication`：通信模式
- `affinity` / `tolerations`：调度约束

### 生命周期

```text
Pending -> Running -> Succeeded / Failed / Terminated
```

## AgentDeployment

AgentDeployment 描述一个长期运行的 Agent 工作负载。

### 它负责什么

- 维护副本数
- 创建和更新 ReplicaSet
- 支持滚动更新
- 保留历史版本和更新状态

### 与 AgentPod 的关系

```text
AgentDeployment
  -> AgentReplicaSet
  -> AgentPod
```

## AgentReplicaSet

AgentReplicaSet 是 Deployment 的收敛层，负责让运行中的 Pod 数量保持稳定。

它的职责很直接：

- 少了就补
- 多了就删
- 模板变了就配合滚动更新

## AgentWorkflow

AgentWorkflow 是更高一层的编排对象，用来描述多个任务之间的依赖关系。

### 它负责什么

- 描述任务 DAG
- 按依赖顺序启动任务
- 把任务映射为可执行的 AgentPod
- 汇总任务状态，形成工作流状态

### 适合表达什么

- 线性流水线
- 带分支依赖的 Agent 编排
- 多阶段的分析、生成、审核流程

## AgentPolicy

AgentPolicy 用来抽取可复用的执行和放置默认值。

### 它负责什么

- 默认节点选择器
- 默认容忍项
- 并行度上限
- 重试和超时默认值

### 设计意义

当多个工作流共享同一组调度和执行偏好时，把它们提到 Policy 层更容易统一治理。

## KinNode

KinNode 表示一个可执行 Agent 的节点。

### 关键字段

- `spec.unschedulable`：是否允许调度
- `spec.labels`：节点标签
- `spec.taints`：节点污点
- `status.phase`：节点状态
- `status.capacity` / `status.allocatable`：容量和可分配资源
- `status.pods`：节点上已有的 Pod

### 设计意义

KinNode 不只是“机器记录”，它还是调度器的输入信号：

- 这个节点适合跑什么类型的 Agent
- 这个节点还能容纳多少 Agent
- 这个节点是否应该暂时退出调度

## AgentService

AgentService 定义一组 AgentPod 的访问方式和路由策略。

它更像“服务入口”，而不是执行单元。

## AgentConfig / AgentSecret

- **AgentConfig**：非敏感配置，例如提示词模板、参数开关
- **AgentSecret**：敏感配置，例如 API Key、证书和 token

## 资源设计原则

### 1. 先表达意图，再执行

资源应该优先表达“想要什么”，而不是强制用户描述“怎么跑”。

### 2. 让调度信息显式化

如果一个 Agent 对节点有要求，就应该写成 `node_selector`、`affinity` 或 `resources`。

### 3. 让协作关系可见

AgentPod 内的 `agents` 不只是列表，而是一个协作关系集合。

### 4. 让状态可恢复

资源对象需要足够的信息，让控制器和执行层在重启后恢复运行。

## 推荐理解方式

如果你从产品角度看这些资源，可以把它们理解成：

- `AgentPod`：一个可被调度的 Agent 协作单元
- `AgentDeployment`：一个长期运行的工作负载声明
- `KinNode`：一个执行资源池中的节点
- `AgentService`：一个访问入口
- `AgentConfig` / `AgentSecret`：运行所需配置
