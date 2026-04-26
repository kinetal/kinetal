# Kinetal 文档

Kinetal 的文档以“Agent 编排调度系统”为主线组织：先理解系统边界，再看资源模型、调度流程和执行层。

## 推荐阅读顺序

1. [架构设计](./architecture.md) - 看清控制平面、调度平面和执行平面的关系
2. [调度设计](./scheduling.md) - 理解 AgentPod 是如何被放置到节点上的
3. [资源类型](./resources.md) - 了解 AgentPod、Deployment、KinNode 等资源
4. [快速开始](./quickstart.md) - 跑通最小闭环

## 核心文档

- [架构设计](./architecture.md)
- [调度设计](./scheduling.md)
- [资源类型](./resources.md)
- [API 参考](./api-reference.md)
- [快速开始](./quickstart.md)
- [监控和故障排查](./monitoring.md)
- [安全最佳实践](./security.md)
- [kinctl 使用指南](./kinctl-guide.md)
- [示例：AgentPod](./examples/agentpod-examples.md)
- [示例：Deployment](./examples/deployment-examples.md)

## 设计视角

如果你把 Kinetal 当成“Agent 编排调度平台”，文档应该从下面四个问题展开：

- **要编排什么**：Agent、AgentPod、Deployment、Service、Node
- **怎么编排**：控制器持续调谐，形成期望状态
- **怎么调度**：Scheduler 根据策略和节点能力做放置决策
- **怎么执行**：Kinlet 在节点上运行 runtime 并汇报状态

## 贡献文档

- 保持术语统一：尽量使用“编排”“调度”“执行层”“控制平面”这些词
- 区分“已实现”和“规划中”，避免把愿景写成既有能力
- 示例配置尽量和代码中的字段名保持一致，优先使用 snake_case
