# Kinetal 文档

欢迎查阅 Kinetal 文档！

## 文档目录

### 快速开始
- [快速开始](./quickstart.md) - 快速搭建和运行 Kinetal

### 核心概念
- [架构设计](./architecture.md) - 系统架构和设计理念
- [资源类型](./resources.md) - 所有资源类型详细说明
- [调度策略](./scheduling.md) - AgentPod 调度机制

### API 参考
- [API 参考](./api-reference.md) - REST API 完整文档
- [gRPC 协议](./grpc.md) - kinlet gRPC 接口说明

### 示例
- [AgentPod 示例](./examples/agentpod-examples.md) - 各种 AgentPod 配置
- [Deployment 示例](./examples/deployment-examples.md) - 部署配置示例
- [更多示例](./examples/) - 其他资源配置示例

### 操作指南
- [kinctl 使用指南](./kinctl-guide.md) - 命令行工具详细说明
- [监控和故障排查](./monitoring.md) - 监控配置和常见问题排查
- [安全最佳实践](./security.md) - 安全配置和最佳实践

### 扩展开发
- [开发指南](./development.md) - 参与 Kinetal 开发
- [插件开发](./plugins.md) - 开发自定义调度器和控制器
- [配置参考](./configuration.md) - 所有配置选项说明

### 运维
- [生产环境部署](./production.md) - 生产环境部署指南
- [性能优化](./performance.md) - 性能调优建议
- [备份与恢复](./backup.md) - etcd 数据备份和恢复

## 贡献指南

欢迎为 Kinetal 文档做出贡献！请遵循以下步骤：

1. Fork 项目仓库
2. 创建文档更新分支
3. 提交你的更改
4. 发起 Pull Request

文档使用 Markdown 格式，请确保：
- 代码块使用正确的语法高亮
- 使用相对路径链接其他文档
- 保持清晰简洁的写作风格

## 获取帮助

如果你在使用过程中遇到问题：

1. 查看 [故障排查](./monitoring.md) 文档
2. 搜索 [GitHub Issues](https://github.com/kinetal/kinetal/issues)
3. 创建新的 Issue 描述你的问题
4. 加入 [社区讨论](https://github.com/kinetal/kinetal/discussions)

## 版本说明

当前版本：v0.1.0

查看 [CHANGELOG](../CHANGELOG.md) 了解版本更新历史。