# AgentPod 示例

本目录包含各种 AgentPod 配置示例。

## 基础 AgentPod

单个 Agent 的简单配置：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: simple-agent
  namespace: default
spec:
  agents:
    - name: main
      image: claude-haiku:latest
      role: Worker
```

## 带 LLM 配置的 AgentPod

指定 LLM 模型和参数：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: llm-agent
  namespace: default
spec:
  agents:
    - name: main
      image: claude-sonnet:latest
      role: Worker
      llmConfig:
        model: claude-sonnet-4-6
        apiBase: https://api.anthropic.com
        temperature: 0.7
        maxTokens: 4096
```

## 带 Secret 的 AgentPod

使用 Secret 存储敏感信息：

```yaml
apiVersion: kinetal.io/v1
kind: AgentSecret
metadata:
  name: llm-secret
  namespace: default
stringData:
  apiKey: "your-api-key-here"
---
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: secret-agent
  namespace: default
spec:
  agents:
    - name: main
      image: claude-sonnet:latest
      llmConfig:
        apiKeyRef:
          name: llm-secret
          key: apiKey
```

## 带 ConfigMap 的 AgentPod

使用 ConfigMap 存储配置：

```yaml
apiVersion: kinetal.io/v1
kind: AgentConfig
metadata:
  name: agent-config
  namespace: default
data:
  systemPrompt: "You are a helpful assistant."
  maxTokens: 2048
---
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: config-agent
  namespace: default
spec:
  agents:
    - name: main
      image: claude-haiku:latest
      env:
        CONFIG_NAME: agent-config
```

## 多 Agent 协作

一个 Pod 包含多个协同 Agent：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: multi-agent
  namespace: default
spec:
  communication: SharedMemory
  agents:
    - name: orchestrator
      image: claude-sonnet:latest
      role: Orchestrator
      systemPrompt: |
        You coordinate other agents. Delegate tasks appropriately.
      llmConfig:
        model: claude-sonnet-4-6
        temperature: 0.3

    - name: researcher
      image: claude-sonnet:latest
      role: Specialist
      systemPrompt: |
        You are a research specialist. Gather information.
      llmConfig:
        model: claude-sonnet-4-6
        temperature: 0.5

    - name: writer
      image: claude-haiku:latest
      role: Worker
      systemPrompt: |
        You are a writer. Format content for readability.
      llmConfig:
        model: claude-haiku-4-5-20251001
        temperature: 0.7
```

## 带 NodeSelector 的 AgentPod

指定调度到特定节点：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: gpu-agent
  namespace: default
spec:
  nodeSelector:
    gpu: "true"
    region: us-west
  agents:
    - name: main
      image: claude-sonnet:latest
```

## 带资源限制的 AgentPod

设置 CPU、内存和 GPU 限制：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: resource-limited
  namespace: default
spec:
  agents:
    - name: main
      image: claude-sonnet:latest
      resources:
        requests:
          cpu: "2"
          memory: "4Gi"
          gpu: "1"
        limits:
          cpu: "4"
          memory: "8Gi"
          gpu: "1"
```

## 带工具的 AgentPod

Agent 可以使用各种工具：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: tool-enabled-agent
  namespace: default
spec:
  agents:
    - name: main
      image: claude-sonnet:latest
      tools:
        - name: web-search
          type: WebSearch
          config:
            provider: google
            maxResults: 10

        - name: file-system
          type: FileSystem
          config:
            allowedPaths: ["/data", "/tmp"]
            readOnly: false

        - name: database
          type: Database
          config:
            driver: postgresql
            connectionStringRef:
              name: db-secret
              key: connectionString
```

## 带内存配置的 AgentPod

配置 Agent 的记忆系统：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: memory-enabled
  namespace: default
spec:
  agents:
    - name: main
      image: claude-sonnet:latest
      memory:
        type: LongTerm
        maxEntries: 10000
        retentionSeconds: 86400
```

## 不同重启策略的 AgentPod

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: restart-always
  namespace: default
spec:
  restartPolicy: Always
  agents:
    - name: main
      image: claude-haiku:latest
---
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: restart-on-failure
  namespace: default
spec:
  restartPolicy: OnFailure
  agents:
    - name: main
      image: claude-haiku:latest
---
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: restart-never
  namespace: default
spec:
  restartPolicy: Never
  agents:
    - name: main
      image: claude-haiku:latest
```

## 带污点容忍的 AgentPod

允许在专用节点上调度：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: gpu-workload
  namespace: default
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
    - name: main
      image: claude-sonnet:latest
```

## 带 NodeAffinity 的 AgentPod

更复杂的节点选择：

```yaml
apiVersion: kinetal.io/v1
kind: AgentPod
metadata:
  name: affinity-agent
  namespace: default
spec:
  affinity:
    nodeAffinity:
      required:
        nodeSelectorTerms:
          - matchExpressions:
              - key: topology.kinetal.io/zone
                operator: In
                values:
                  - zone-a
                  - zone-b
  agents:
    - name: main
      image: claude-haiku:latest
```