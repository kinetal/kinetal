# 快速开始

本指南会带你跑通 Kinetal 的最小闭环：**etcd -> API Server -> Scheduler -> Controller -> Kinlet -> kinctl**。

## 前置条件

- Rust 1.75+
- etcd 3.5+
- Linux / macOS / WSL2

## 编译

```bash
git clone https://github.com/kinetal/kinetal.git
cd kinetal
cargo build --release
```

编译完成后，二进制文件位于 `target/release/`：

- `kin-apiserver`
- `kin-controller`
- `kin-scheduler`
- `kinlet`
- `kinctl`

## 启动最小环境

### 1. 启动 etcd

```bash
etcd \
  --listen-client-urls http://127.0.0.1:2379 \
  --advertise-client-urls http://127.0.0.1:2379 \
  --data-dir /tmp/etcd-data &
```

### 2. 启动控制平面

```bash
./target/release/kin-apiserver &
./target/release/kin-scheduler &
./target/release/kin-controller &
```

### 3. 启动一个执行节点

```bash
./target/release/kinlet --node-name node-1 &
```

## 验证系统是否起来了

```bash
./target/release/kinctl get nodes
./target/release/kinctl get namespaces
```

如果能看到 `node-1`，说明节点已经成功注册到控制平面。

## 创建一个最小 AgentPod

```bash
cat > hello-agentpod.yaml <<'EOF'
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
      system_prompt: |
        You are a helpful assistant. Say hello to the user.
      llm_config:
        model: claude-haiku-4-5-20251001
        temperature: 0.7
        max_tokens: 256
  restart_policy: Always
EOF

./target/release/kinctl apply -f hello-agentpod.yaml
./target/release/kinctl get agentpods
./target/release/kinctl describe agentpod hello-agent
```

## 创建一个 Deployment

```bash
cat > my-deployment.yaml <<'EOF'
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: my-deployment
  namespace: default
spec:
  replicas: 3
  selector:
    match_labels:
      app: my-agent
  template:
    metadata:
      name: my-agent-template
      namespace: default
      labels:
        app: my-agent
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
          role: Worker
          system_prompt: |
            You are a task execution agent.
      restart_policy: Always
  strategy:
    strategy_type: RollingUpdate
    rolling_update:
      max_unavailable: 1
      max_surge: 1
EOF

./target/release/kinctl apply -f my-deployment.yaml
./target/release/kinctl get deployments
```

## 你应该看到什么

- `kinlet` 成功注册 `KinNode`
- `kin-scheduler` 把 Pending 的 `AgentPod` 绑定到节点
- `kin-controller` 维持 Deployment / ReplicaSet 的期望副本
- `kinctl` 能看到资源状态变化

## 常见问题

### etcd 连接不上

确认 etcd 已启动，并检查端口 `2379` 是否可访问。

### Pod 一直 Pending

检查节点是否 Ready、是否有污点、以及 `node_selector` 是否匹配。

### 节点没有注册

确认 `kinlet --node-name <name>` 是否启动成功，以及控制平面是否可访问。
