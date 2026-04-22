# Kinetal

**Kinetal** 是一个参考 Kubernetes 管理容器的设计理念，用于管理 AI Agent 的编排系统。

## 概述

Kinetal 将 AI Agent 视为一等公民，借鉴 Kubernetes 的成熟架构，提供：

- **声明式配置**：使用 YAML 定义 Agent 部署规格
- **自动化调度**：智能调度 Agent 到合适的节点
- **自愈能力**：自动检测和恢复故障 Agent
- **弹性伸缩**：支持 Deployment 自动扩缩容
- **多 Agent 协作**：AgentPod 支持多个 Agent 共享上下文协同工作

## 架构

```
┌─────────────────────────────────────────────────────────────┐
│                        kinctl (CLI)                          │
└─────────────────────────┬───────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────┐
│                     kin-apiserver                            │
│              (REST API / etcd 存储)                          │
└───────────┬─────────────────────────┬───────────────────────┘
            │                         │
            ▼                         ▼
┌───────────────────┐     ┌───────────────────────────────────┐
│  kin-controller   │     │         kin-scheduler             │
│ (Deployment/RS)   │     │     (Pod 调度策略)                 │
└───────────────────┘     └───────────────────────────────────┘
                                      │
                                      ▼
                    ┌─────────────────────────────────┐
                    │            kinlet               │
                    │     (节点代理 / Agent 管理)      │
                    │                                 │
                    │  ┌─────────┐  ┌─────────┐      │
                    │  │ Agent 1 │  │ Agent 2 │ ...  │
                    │  └─────────┘  └─────────┘      │
                    └─────────────────────────────────┘
```

## 核心概念

### AgentPod

AgentPod 是 Kinetal 中最小的部署单元，类似于 Kubernetes 的 Pod。一个 AgentPod 可以包含一个或多个协同工作的 Agent。

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: my-agent-pod
  namespace: default
spec:
  agents:
    - name: main-agent
      image: claude-sonnet:latest
      role: Leader
      systemPrompt: |
        You are a helpful AI assistant.
      llmConfig:
        model: claude-sonnet-4-6
        temperature: 0.7
        maxTokens: 4096
      tools:
        - name: web-search
          type: WebSearch
      memory:
        type: LongTerm
        maxEntries: 1000
    - name: specialist-agent
      image: claude-haiku:latest
      role: Specialist
  communication: SharedMemory  # SharedMemory | Http | Grpc | PubSub
  restartPolicy: Always
  nodeSelector:
    gpu: "true"
```

### AgentDeployment

AgentDeployment 管理 AgentPod 的副本集，支持滚动更新和回滚。

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: my-deployment
  namespace: default
spec:
  replicas: 3
  selector:
    matchLabels:
      app: my-agent
  template:
    metadata:
      labels:
        app: my-agent
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
          role: Worker
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxUnavailable: 1
      maxSurge: 1
```

### KinNode

KinNode 代表一个运行 kinlet 的物理或虚拟机器。

```yaml
apiVersion: kinetal.io/v1
kind: KinNode
metadata:
  name: node-1
spec:
  unschedulable: false
  labels:
    gpu: "true"
    region: us-west
  taints:
    - key: dedicated
      value: ai-workload
      effect: NoSchedule
```

### AgentService

AgentService 定义了一组 AgentPod 的访问策略。

```yaml
apiVersion: kinetal.io/v1
kind: AgentService
metadata:
  name: my-service
  namespace: default
spec:
  type: ClusterIP
  selector:
    matchLabels:
      app: my-agent
  ports:
    - name: http
      protocol: TCP
      port: 8080
```

## 组件

| 组件 | 说明 |
|------|------|
| `kin-apiserver` | REST API 服务器，提供资源 CRUD 操作 |
| `kin-scheduler` | 调度器，负责将 AgentPod 调度到合适的节点 |
| `kin-controller` | 控制器管理器，运行 Deployment、ReplicaSet 控制器 |
| `kinlet` | 节点代理，负责节点上的 Agent 生命周期管理 |
| `kinctl` | 命令行工具，用于与 Kinetal 交互 |

## 快速开始

### 前置条件

- Rust 1.75+
- etcd 3.5+

### 安装

```bash
# 克隆仓库
git clone https://github.com/kinetal/kinetal.git
cd kinetal

# 编译
cargo build --release

# 编译后的二进制文件位于 target/release/ 目录
```

### 启动服务

```bash
# 1. 启动 etcd (如果尚未运行)
etcd &

# 2. 启动 API Server
./target/release/kin-apiserver &

# 3. 启动 Scheduler
./target/release/kin-scheduler &

# 4. 启动 Controller
./target/release/kin-controller &

# 5. 在工作节点上启动 kinlet
./target/release/kinlet --node-name node-1 &
```

### 使用 kinctl

```bash
# 创建部署
kinctl apply -f deployment.yaml

# 查看部署列表
kinctl get deployments

# 查看 AgentPod 状态
kinctl get agentpods -n default

# 描述资源详情
kinctl describe agentpod my-agent-pod

# 删除资源
kinctl delete deployment my-deployment
```

## 资源类型对照

| Kubernetes | Kinetal | 说明 |
|------------|---------|------|
| Pod | AgentPod | 最小部署单元，包含一个或多个 Agent |
| Deployment | AgentDeployment | 声明式更新，管理 AgentPod 副本 |
| ReplicaSet | AgentReplicaSet | 维护稳定的副本数量 |
| Service | AgentService | 服务发现和负载均衡 |
| Node | KinNode | 工作节点 |
| ConfigMap | AgentConfig | 配置数据 |
| Secret | AgentSecret | 敏感数据 |
| Namespace | Namespace | 资源隔离 |

## Agent 角色类型

```rust
pub enum AgentRole {
    Worker,      // 执行具体任务
    Leader,      // 协调其他 Agent
    Specialist,  // 专业领域专家
    Orchestrator, // 编排多个 Agent 协作
}
```

## 调度策略

Kinetal 调度器支持以下特性：

- **节点选择器 (NodeSelector)**：简单的键值对匹配
- **节点亲和性 (NodeAffinity)**：更复杂的节点选择规则
- **污点和容忍 (Taints/Tolerations)**：专用节点调度
- **资源请求**：CPU、内存、GPU 资源调度

## 开发

```bash
# 运行测试
cargo test

# 代码检查
cargo clippy

# 格式化代码
cargo fmt
```

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！