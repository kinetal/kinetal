# Deployment 示例

本目录包含各种 AgentDeployment 配置示例。

## 基础 Deployment

最简单的部署配置：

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
      app: my-app
  template:
    metadata:
      labels:
        app: my-app
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
          role: Worker
```

## 滾动更新

配置滚动更新策略：

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: rolling-update-deployment
  namespace: default
spec:
  replicas: 5
  selector:
    matchLabels:
      app: rolling-app
  template:
    metadata:
      labels:
        app: rolling-app
        version: v1
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
          role: Worker
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxUnavailable: 1      # 最多不可用 1 个副本
      maxSurge: 1             # 最多额外创建 1 个副本
```

## 重建更新

配置重建更新策略：

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: recreate-deployment
  namespace: default
spec:
  replicas: 3
  selector:
    matchLabels:
      app: recreate-app
  template:
    metadata:
      labels:
        app: recreate-app
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
  strategy:
    type: Recreate
```

## 带进度检查的 Deployment

配置进度超时：

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: timed-deployment
  namespace: default
spec:
  replicas: 10
  selector:
    matchLabels:
      app: timed-app
  template:
    metadata:
      labels:
        app: timed-app
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
  minReadySeconds: 30          # Pod 就绪至少 30 秒才算
  progressDeadlineSeconds: 600   # 10 分钟后认为部署失败
```

## 带历史版本限制的 Deployment

限制保留的旧版本数：

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: versioned-deployment
  namespace: default
spec:
  replicas: 5
  selector:
    matchLabels:
      app: versioned-app
  template:
    metadata:
      labels:
        app: versioned-app
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
  revisionHistoryLimit: 5  # 只保留最近 5 个版本
```

## 暂停的 Deployment

暂停部署的更新：

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: paused-deployment
  namespace: default
spec:
  replicas: 3
  paused: true  # 部署暂停，不会执行更新
  selector:
    matchLabels:
      app: paused-app
  template:
    metadata:
      labels:
        app: paused-app
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
```

## 金丝雀发布

通过分批更新实现金丝雀发布：

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: canary-deployment
  namespace: default
spec:
  replicas: 10
  selector:
    matchLabels:
      app: canary-app
  template:
    metadata:
      labels:
        app: canary-app
        version: v2
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest  # 新版本镜像
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxUnavailable: 0      # 不停止旧 Pod
      maxSurge: 3             # 一次最多创建 3 个新 Pod
```

## 蓝绿部署

通过切换 Service 实现蓝绿部署：

```yaml
# 蓝色环境
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: my-app-blue
  namespace: default
spec:
  replicas: 5
  selector:
    matchLabels:
      app: my-app
      version: blue
  template:
    metadata:
      labels:
        app: my-app
        version: blue
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
---
# 绿色环境
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: my-app-green
  namespace: default
spec:
  replicas: 5
  selector:
    matchLabels:
      app: my-app
      version: green
  template:
    metadata:
      labels:
        app: my-app
        version: green
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
---
# Service 指向蓝色环境
apiVersion: kinetal.io/v1
kind: AgentService
metadata:
  name: my-app-service
  namespace: default
spec:
  selector:
    matchLabels:
      app: my-app
      version: blue  # 切换到 green 切换流量
  ports:
    - name: http
      protocol: TCP
      port: 8080
```

## 带资源限制的 Deployment

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: resource-deployment
  namespace: default
spec:
  replicas: 3
  selector:
    matchLabels:
      app: resource-app
  template:
    metadata:
      labels:
        app: resource-app
    spec:
      agents:
        - name: worker
          image: claude-sonnet:latest
          resources:
            requests:
              cpu: "1"
              memory: "2Gi"
            limits:
              cpu: "2"
              memory: "4Gi"
```

## 带污点容忍的 Deployment

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: gpu-deployment
  namespace: default
spec:
  replicas: 2
  selector:
    matchLabels:
      app: gpu-app
  template:
    metadata:
      labels:
        app: gpu-app
    spec:
      tolerations:
        - key: nvidia.com/gpu
          operator: Equal
          value: "true"
          effect: NoSchedule
        - key: dedicated
          operator: Equal
          value: ai-workload
          effect: NoExecute
      agents:
        - name: worker
          image: claude-sonnet:latest
```

## 分层 Deployment

不同角色的 Agent 使用不同的配置：

```yaml
# 前端层 Deployment
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: frontend-deployment
  namespace: default
spec:
  replicas: 3
  selector:
    matchLabels:
      app: my-app
      tier: frontend
  template:
    metadata:
      labels:
        app: my-app
        tier: frontend
    spec:
      agents:
        - name: assistant
          image: claude-haiku:latest
          role: Worker
          systemPrompt: |
            You are a friendly customer service assistant.
---
# 后端处理层 Deployment
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: processor-deployment
  namespace: default
spec:
  replicas: 5
  selector:
    matchLabels:
      app: my-app
      tier: processor
  template:
    metadata:
      labels:
        app: my-app
        tier: processor
    spec:
      agents:
        - name: processor
          image: claude-sonnet:latest
          role: Specialist
          systemPrompt: |
            You are a data processing specialist.
---
# 数据库访问层 Deployment
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: db-deployment
  namespace: default
spec:
  replicas: 2
  selector:
    matchLabels:
      app: my-app
      tier: database
  template:
    metadata:
      labels:
        app: my-app
        tier: database
    spec:
      agents:
        - name: db-agent
          image: claude-haiku:latest
          role: Worker
          tools:
            - name: database
              type: Database
```

## 水平自动扩缩容（HPA）

Kinetal 支持基于指标的自动扩缩容：

```yaml
apiVersion: kinetal.io/v1
kind: AgentDeployment
metadata:
  name: scalable-deployment
  namespace: default
  annotations:
    kinetal.io/hpa-metric: "cpu"
    kinetal.io/hpa-target: "70"
    kinetal.io/hpa-min-replicas: "2"
    kinetal.io/hpa-max-replicas: "10"
spec:
  replicas: 3
  selector:
    matchLabels:
      app: scalable-app
  template:
    metadata:
      labels:
        app: scalable-app
    spec:
      agents:
        - name: worker
          image: claude-haiku:latest
```

## 更新 Deployment

使用 kinctl 更新部署：

```bash
# 更新镜像
kinctl set image deployment/my-deployment worker=claude-sonnet:latest

# 更新副本数
kinctl scale deployment/my-deployment --replicas=5

# 暂停部署
kinctl pause deployment/my-deployment

# 恢复部署
kinctl resume deployment/my-deployment

# 回滚到上一版本
kinctl rollout undo deployment/my-deployment

# 查看部署历史
kinctl rollout history deployment/my-deployment
```

## 部署状态监控

```bash
# 实时监控部署状态
kinctl get deployments -w

# 查看部署事件
kinctl describe deployment my-deployment
```

## 部署故障排查

### Pod 无法启动

```bash
# 查看失败的 Pod
kinctl get agentpods --field-selector status.phase=Failed

# 描述 Pod 查看详细信息
kinctl describe agentpod <pod-name>
```

### 副本数不正确

```bash
# 查看部署状态
kinctl get deployments

# 查看 ReplicaSet 状态
kinctl get agentreplicasets

# 检查 Controller 日志
journalctl -u kin-controller -f
```

### 滚动更新卡住

```bash
# 查看部署事件
kinctl describe deployment <deployment-name>

# 查看新旧 ReplicaSet
kinctl get agentreplicasets -l app=<app-name>

# 手动删除卡住的 ReplicaSet
kinctl delete agentreplicaset <replicaset-name>
```