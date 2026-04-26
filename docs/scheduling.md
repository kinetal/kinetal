# 调度设计

本文档聚焦 Kinetal 的 **Agent 调度**：如何把一个待执行的 AgentPod 放到最合适的 KinNode 上。

## 调度目标

调度器的目标不是“尽快塞满节点”，而是同时满足三件事：

1. **可执行**：节点必须健康，且满足资源和 runtime 约束
2. **合理分布**：尽量避免节点过载，保持负载均衡
3. **可解释**：每一次绑定都能说清楚为什么选了这个节点

## 当前实现路径

`src/scheduler/scheduler.rs` 中的当前逻辑可以概括为：

1. 列出待调度的 AgentPod
2. 过滤出健康 KinNode
3. 通过 predicates 做硬约束筛选
4. 通过 priorities 做软约束打分
5. 将 pod 的 `node_name` 写回资源对象

## 调度输入

### Pod 侧

调度器会关注这些字段：

- `spec.node_name`：是否已经绑定
- `spec.node_selector`：节点标签硬约束
- `spec.tolerations`：是否可容忍节点污点
- `spec.affinity`：节点亲和性
- `spec.resources`：资源请求，尤其是 GPU / CPU / 内存
- `status.phase`：是否仍处于 Pending

### Node 侧

调度器会关注这些字段：

- `spec.unschedulable`：是否允许调度
- `spec.labels`：节点标签
- `spec.taints`：污点
- `status.phase`：是否 Running
- `status.capacity` / `status.allocatable`：容量信息
- `status.pods`：当前负载

## 调度流程

```text
Pending Pod
   ↓
候选节点收集
   ↓
Predicate 过滤
   ↓
Priority 评分
   ↓
选择最佳节点
   ↓
写回绑定结果
   ↓
Kinlet 执行
```

## Predicate：硬约束

硬约束用于回答“这个节点能不能跑”：

- 节点是否健康、是否可调度
- 标签是否匹配 `node_selector`
- 污点是否被 `tolerations` 覆盖
- 节点亲和性是否满足
- 节点容量是否足够

如果任何一项不满足，这个节点就会被排除。

## Priority：软约束

软约束用于回答“这个节点是不是更合适”：

- 当前负载更低的节点优先
- 满足更多偏好条件的节点优先
- 对 GPU / 专用能力的节点加分

当前实现里的评分逻辑偏简单，重点是先跑通闭环；后续可以逐步演进成更完整的策略体系。

## 建议的调度策略演进

如果你想把它做成更成熟的 agent 编排调度系统，建议按这个顺序演进：

### 第一阶段：基础放置

- node selector
- taint / toleration
- capacity check
- basic scoring

### 第二阶段：编排感知

- Agent 角色感知：leader / worker / specialist / orchestrator
- 共享上下文感知：同一 workflow 的 Agent 共同放置
- 通信模式感知：shared-memory / grpc / pubsub

### 第三阶段：平台化调度

- 队列与优先级
- 资源配额
- 抢占和回收
- 亲和 / 反亲和
- placement group / gang scheduling

## 当前实现的限制

- 目前主要围绕默认命名空间和基础列表展开
- 调度策略偏简化，更多是可工作的 MVP
- 还没有把“工作流级别”的编排对象显式建模出来

这并不是缺点，而是一个正确的起点：先把 AgentPod 的放置、执行和收敛跑通，再逐步叠加更强的编排语义。
