# 架构设计

本文档描述 Kinetal 作为 **Agent 编排调度系统** 的整体架构。它的目标不是简单地“运行 Agent”，而是把 Agent 的声明、放置、协作、恢复和治理组织成一个可持续收敛的系统。

## 设计目标

Kinetal 的架构可以用四句话概括：

1. **声明式**：用户描述期望状态，系统负责把状态做出来
2. **可调度**：Agent 不是固定绑定某台机器，而是可被策略化地放置到合适节点
3. **可编排**：多个 Agent 可以作为一个协作单元共同执行
4. **可收敛**：控制器和调度器持续运行，系统会自动恢复到期望状态

## 系统边界

```text
┌──────────────────────────────────────────────────────────┐
│ 用户 / CLI / SDK                                         │
│  - 声明资源                                               │
│  - 查询状态                                               │
│  - 触发更新                                               │
└───────────────────────┬──────────────────────────────────┘
                        ▼
┌──────────────────────────────────────────────────────────┐
│ 控制平面                                                  │
│  kin-apiserver   kin-controller   kin-scheduler          │
│  - 接收资源       - 收敛期望状态       - 节点放置决策      │
│  - 持久化状态     - 管理副本与版本     - 绑定 AgentPod     │
└───────────────────────┬──────────────────────────────────┘
                        ▼
┌──────────────────────────────────────────────────────────┐
│ 执行平面                                                  │
│  kinlet                                                   │
│  - 节点注册 / 心跳                                         │
│  - Agent runtime 管理                                      │
│  - Pod 级生命周期同步                                      │
└──────────────────────────────────────────────────────────┘
```

## 关键角色

### kin-apiserver

控制平面的统一入口，负责：

- 资源 CRUD
- 资源校验与基础状态管理
- etcd 持久化
- watch / list 支持

### kin-controller

控制器管理器负责把“声明”收敛成“实际对象”：

- Deployment 控制器维护副本期望
- ReplicaSet 控制器维持固定数量的 Pod
- Pod 状态会在循环中不断被校正

### kin-scheduler

调度器负责把等待执行的 AgentPod 放置到最合适的 KinNode：

- 读取待调度 Pod
- 筛选健康节点
- 根据策略评分
- 写回 `node_name` 形成绑定

### kinlet

运行在节点上的执行代理，负责：

- 节点注册
- 心跳与容量回报
- 监听分配到本节点的 Pod
- 管理 Agent runtime、工具、记忆和生命周期

## 数据流

### 1. 提交资源

用户通过 `kinctl` 或 API 提交 AgentPod / Deployment。

### 2. 存储与分发

资源被写入 etcd，控制器和调度器通过 list / watch 获取变更。

### 3. 调度

Scheduler 为未绑定节点的 AgentPod 选择目标 KinNode。

### 4. 执行

Kinlet 收到绑定到本节点的 Pod 后，启动相应 Agent runtime。

### 5. 收敛

Controller 持续检查副本、状态和可用性，修正偏差。

## 资源模型

Kinetal 当前的核心资源可以按两类理解：

### 编排对象

- `AgentDeployment`：长期运行、可滚动更新的工作负载
- `AgentReplicaSet`：固定副本数的中间收敛层
- `AgentPod`：最小调度与执行单元
- `AgentWorkflow`：多任务 Agent 编排对象
- `AgentPolicy`：编排和调度的复用默认值
- `AgentService`：对外访问与路由入口

### 基础设施对象

- `KinNode`：可调度的执行节点
- `Namespace`：资源隔离边界
- `AgentConfig` / `AgentSecret`：配置和敏感信息

## AgentPod 的定位

AgentPod 不是容器语义里的“Pod 复制品”，而是一个 **共享上下文的 Agent 执行单元**。

它适合表达：

- 一个主 Agent 带若干协作 Agent
- 同一任务链路中的专家 Agent 组合
- 需要共享 memory、工具和通信模式的一组 Agent

## 调度与编排的分工

这是这个系统最重要的设计点。

### 编排解决什么

- Agent 之间如何协作
- 谁是 leader / worker / specialist / orchestrator
- 共享什么 memory
- 使用什么工具
- 需要什么重启策略

### 调度解决什么

- 哪个节点有能力执行
- 节点是否健康
- 是否满足标签、污点和亲和性
- 是否符合容量和 runtime 能力

把这两件事拆开，系统会更清晰：

- 编排层关注“语义和关系”
- 调度层关注“资源和位置”

## 当前控制循环

```text
AgentDeployment
   ↓
AgentReplicaSet
   ↓
AgentPod (Pending)
   ↓  Scheduler 选择节点
AgentPod (Bound)
   ↓  Kinlet 执行
AgentPod (Running)
   ↓  Controller 收敛状态
稳定运行 / 失败重试 / 滚动更新
```

## 存储与一致性

当前实现使用 etcd 作为状态中心：

- 所有资源都有统一的 key 结构
- 控制器和调度器通过 watch 监听变化
- 状态变化通过更新资源对象写回 etcd

这种方式的好处是：

- 实现清晰
- 组件之间弱耦合
- 便于扩展新的控制器或策略

## 未来可扩展方向

如果你要把它做成真正的 Agent 编排平台，建议下一步补齐：

- **Placement Policy**：放置策略、优先级、配额、抢占
- **Runtime Policy**：不同 runtime 的能力声明与约束
- **Observability**：事件、日志、指标、追踪
- **Multi-tenancy**：RBAC、命名空间配额、审计
