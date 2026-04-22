# 快速开始

本指南将帮助你快速搭建和运行 Kinetal。

## 前置条件

在开始之前，请确保你的系统满足以下要求：

- **Rust**: 1.75 或更高版本
- **etcd**: 3.5 或更高版本
- **操作系统**: Linux、macOS 或 Windows (WSL2)

### 安装 Rust

```bash
# 使用 rustup 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 验证安装
rustc --version
cargo --version
```

### 安装 etcd

```bash
# macOS
brew install etcd

# Linux (Ubuntu/Debian)
sudo apt-get install etcd

# 从二进制包安装
wget https://github.com/etcd-io/etcd/releases/download/v3.5.9/etcd-v3.5.9-linux-amd64.tar.gz
tar xzvf etcd-v3.5.9-linux-amd64.tar.gz
sudo mv etcd-v3.5.9-linux-amd64/etcd /usr/local/bin/
```

## 编译项目

```bash
# 克隆仓库
git clone https://github.com/kinetal/kinetal.git
cd kinetal

# 编译所有组件
cargo build --release

# 编译后的二进制文件位于 target/release/ 目录
ls target/release/
# kin-apiserver kin-controller kin-scheduler kinlet kinctl
```

## 启动服务

### 1. 启动 etcd

```bash
# 启动 etcd（默认端口 2379）
etcd \n  --listen-client-urls http://127.0.0.1:2379 \n  --advertise-client-urls http://127.0.0.1:2379 \n  --data-dir /tmp/etcd-data &

# 验证 etcd 正在运行
etcdctl endpoint health
```

### 2. 启动 API Server

```bash
# 使用默认配置启动
./target/release/kin-apiserver &

# 或使用配置文件
cat > kinetal-apiserver.toml << EOF
bind_address = "0.0.0.0"
port = 8080
etcd_endpoints = ["http://127.0.0.1:2379"]
EOF

./target/release/kin-apiserver &
```

### 3. 启动 Scheduler

```bash
./target/release/kin-scheduler &

# 或使用配置文件
cat > kinetal-scheduler.toml << EOF
etcd_endpoints = ["http://127.0.0.1:2379"]
scheduling_interval_secs = 10
EOF

./target/release/kin-scheduler &
```

### 4. 启动 Controller

```bash
./target/release/kin-controller &

# 或使用配置文件
cat > kinetal-controller.toml << EOF
etcd_endpoints = ["http://127.0.0.1:2379"]
reconcile_interval_secs = 10
EOF

./target/release/kin-controller &
```

### 5. 启动 Kinlet（工作节点）

```bash
# 使用默认配置启动
./target/release/kinlet &

# 或指定节点名称
./target/release/kinlet --node-name node-1 &

# 配置文件示例
cat > kinetal-kinlet.toml << EOF
node_name = "node-1"
api_server_url = "http://127.0.0.1:8080"
etcd_endpoints = ["http://127.0.0.1:2379"]
max_agents = 100
heartbeat_interval_secs = 30
EOF

./target/release/kinlet --config kinetal-kinlet.toml &
```

## 验证安装

```bash
# 检查 API Server 健康状态
curl http://localhost:8080/health
# 输出: {"status":"ok"}

# 使用 kinctl 查看节点
./target/release/kinctl get nodes

# 使用 kinctl 查看命名空间
./target/release/kinctl get namespaces
```

## 创建第一个部署

### 1. 创建 AgentPod 定义文件

```bash
cat > my-agentpod.yaml << EOF
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: hello-agent
  namespace: default
spec:
  agents:
    - name: greeter
      image: claude-haiku:latest
      role: Worker
      systemPrompt: |
        You are a helpful assistant. Say hello to the user.
      llmConfig:
        model: claude-haiku-4-5-20251001
        temperature: 0.7
        maxTokens: 256
  restartPolicy: Always
EOF
```

### 2. 应用配置

```bash
# 使用 kinctl 创建 AgentPod
./target/release/kinctl apply -f my-agentpod.yaml

# 查看 Pod 状态
./target/release/kinctl get agentpods

# 描述 Pod 详情
./target/release/kinctl describe agentpod hello-agent
```

### 3. 创建 Deployment

```bash
cat > my-deployment.yaml << EOF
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
        version: v1
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
          role: Worker
          systemPrompt: |
            You are a task execution agent.
          llmConfig:
            model: claude-haiku-4-5-20251001
            temperature: 0.5
            maxTokens: 1024
      restartPolicy: Always
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxUnavailable: 1
      maxSurge: 1
EOF

# 应用部署
./target/release/kinctl apply -f my-deployment.yaml

# 查看部署状态
./target/release/kinctl get deployments

# 查看创建的 Pods
./target/release/kinctl get agentpods -l app=my-agent
```

## 监控和调试

### 查看日志

```bash
# 查看 API Server 日志
journalctl -u kin-apiserver -f

# 或如果直接运行，查看标准输出
tail -f /var/log/kinetal/apiserver.log
```

### 使用环境变量配置日志级别

```bash
export RUST_LOG=debug
./target/release/kin-apiserver
```

### 常见问题

#### 问题：无法连接到 etcd

**解决方案**：检查 etcd 是否正在运行

```bash
# 检查 etcd 端点
etcdctl endpoint health

# 或使用 curl
curl http://127.0.0.1:2379/health
```

#### 问题：Pod 一直处于 Pending 状态

**解决方案**：检查调度器和节点状态

```bash
# 查看节点状态
kinctl get nodes

# 查看 Scheduler 日志
journalctl -u kin-scheduler -f
```

#### 问题：Agent 启动失败

**解决方案**：查看 kinlet 日志和 AgentPod 详情

```bash
# 查看 Pod 详情
kinctl describe agentpod <pod-name>

# 查看 kinlet 日志
journalctl -u kinlet -f
```

## 清理

```bash
# 删除部署
./target/release/kinctl delete deployment my-deployment

# 删除 Pod
./target/release/kinctl delete agentpod hello-agent

# 停止服务
pkill kin-apiserver
pkill kin-scheduler
pkill kin-controller
pkill kinlet

# 停止 etcd（注意：这将清除所有数据！）
pkill etcd
rm -rf /tmp/etcd-data
```

## 下一步

- 阅读 [架构设计](./architecture.md) 了解系统架构
- 查看 [API 参考](./api-reference.md) 了解完整的 API 文档
- 参考 [示例](./examples/) 中的更多使用示例