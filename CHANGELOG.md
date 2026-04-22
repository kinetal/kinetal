# Changelog

本文档记录 Kinetal 的所有重要变更。

## [Unreleased]

### 计划中的功能
- [ ] 水平自动扩缩容 (HPA)
- [ ] 垂直自动扩缩容 (VPA)
- [ ] 服务网格集成 (Istio/Linkerd)
- [ ] 多集群管理
- [ ] 事件系统
- [ ] 审计日志
- [ ] 资源配额
- [ ] 优先级抢占

### 计划中的改进
- [ ] 调度策略可插拔化
- [ ] 自定义控制器支持
- [ ] Webhook 机制
- [ ] CRD (自定义资源定义) 支持
- [ ] 更好的错误信息和错误处理

## [0.1.0] - 2026-04-22

### 新增功能
- 核心资源类型：AgentPod, AgentDeployment, AgentReplicaSet, AgentService, KinNode, AgentConfig, AgentSecret, Namespace
- 控制平面组件：kin-apiserver, kin-scheduler, kin-controller
- 数据平面组件：kinlet（节点代理）
- 命令行工具：kinctl
- etcd 作为状态存储
- REST API 提供资源 CRUD 操作
- 调度系统支持：
  - 节点选择器 (NodeSelector)
  - 节点亲和性 (NodeAffinity)
  - 污点与容忍 (Taints/Tolerations)
  - 资源请求 (Resource Requests)
- 控制器系统：
  - Deployment Controller
  - ReplicaSet Controller
  - Pod Controller
- 滚动更新支持
- 调度器支持预测和优先级评分
- 节点心跳机制
- Watch API 支持资源变更通知
- Agent 角色类型：Worker, Leader, Specialist, Orchestrator
- Agent 间通信模式：SharedMemory, Http, Grpc, PubSub
- 重启策略：Always, OnFailure, Never
- 资源请求和限制：CPU, Memory, GPU
- Secret 和 ConfigMap 支持
- 标签 (Labels) 和选择器 (Selectors)
- 注解 (Annotations)
- 最终izers (Finalizers) 支持
- 乐观并发控制 (ResourceVersion)

### 已知问题
- 调度器目前只实现基础策略
- 暂不支持自定义资源定义 (CRD)
- 暂不支持资源配额 (ResourceQuota)
- 暂不支持优先级和抢占
- 监控和指标收集需要额外配置

### 技术债务
- 需要添加更完善的单元测试
- 需要添加集成测试
- 错误处理可以更友好
- 部分代码需要重构以提升可维护性
- 性能优化空间：缓存、批量操作等

## [0.0.1] - 2026-04-01

### 初始版本
- 项目初始化
- 基础数据结构定义
- etcd 客户端集成
- gRPC 协议定义 (kinlet.proto)

## 版本说明

Kinetal 遵循语义化版本 (SemVer)：

- **主版本号**：不兼容的 API 变更
- **次版本号**：向后兼容的功能新增
- **修订号**：向后兼容的 bug 修复

例如：0.1.0
- 0：仍在开发中，API 可能变化
- 1：第一个主要功能发布
- 0：bug 修复

## 贡献

如果你有想要的功能改进，请：
1. 检查 [GitHub Issues](https://github.com/kinetal/kinetal/issues) 是否有类似请求
2. 如果没有，创建新的 Feature Request
3. 欢迎提交 PR！