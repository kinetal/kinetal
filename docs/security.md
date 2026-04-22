# 安全最佳实践

本文档介绍 Kinetal 的安全配置和最佳实践。

## 认证

### API 认证方式

Kinetal 支持多种认证方式：

#### Bearer Token

```bash
# 设置 Token
export KINetal_TOKEN="your-api-token"

# 或在请求中使用
curl -H "Authorization: Bearer $TOKEN" https://api.kinetal.io/api/v1/nodes
```

#### 客户端证书

```bash
# 生成客户端证书
openssl genrsa -out client.key 2048
openssl req -new -key client.key -out client.csr
openssl x509 -req -in client.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out client.crt -days 365

# 使用客户端证书
curl --cert client.crt --key client.key https://api.kinetal.io/api/v1/nodes
```

### Service Account

为应用程序创建 Service Account：

```yaml
apiVersion: kinetal.io/v1
kind: ServiceAccount
metadata:
  name: my-app
  namespace: default
```

### Token 轮换

定期轮换 Token：

```bash
# 生成新 Token
kinctl create token my-service-account

# 撤销旧 Token
kinctl delete token my-service-account-old
```

## 授权

### RBAC 配置

#### 角色 (Role)

定义命名空间内的权限：

```yaml
apiVersion: kinetal.io/v1
kind: Role
metadata:
  name: pod-reader
  namespace: default
rules:
  - apiGroups: [""]
    resources: ["agentpods"]
    verbs: ["get", "list", "watch"]
```

#### 集群角色 (ClusterRole)

定义集群级别的权限：

```yaml
apiVersion: kinetal.io/v1
kind: ClusterRole
metadata:
  name: node-reader
rules:
  - apiGroups: [""]
    resources: ["kinnodes"]
    verbs: ["get", "list", "watch"]
```

#### 角色绑定 (RoleBinding)

绑定角色到用户/服务账户：

```yaml
apiVersion: kinetal.io/v1
kind: RoleBinding
metadata:
  name: read-pods
  namespace: default
subjects:
  - kind: User
    name: "alice"
    apiGroup: "rbac.authorization.k8s.io"
roleRef:
  kind: Role
  name: pod-reader
  apiGroup: "rbac.authorization.k8s.io"
```

### 最小权限原则

只授予必要的权限：

```yaml
# 好的做法：只读权限
rules:
  - apiGroups: [""]
    resources: ["agentpods"]
    verbs: ["get", "list"]

# 避免：过多权限
rules:
  - apiGroups: ["*"]
    resources: ["*"]
    verbs: ["*"]
```

## Secret 管理

### 创建 Secret

```bash
# 从字面值创建
kinctl create secret generic my-secret --from-literal=username=admin --from-literal=password=secret

# 从文件创建
kinctl create secret generic tls-secret --from-file=tls.crt=/path/to/cert --from-file=tls.key=/path/to/key
```

### Secret 加密

启用 etcd 加密：

```yaml
# 加密配置
apiVersion: apiserver.config.k8s.io/v1
kind: EncryptionConfiguration
resources:
  - resources:
      - agentsecrets
    providers:
      - aescbc:
          keys:
            - name: key1
              secret: <base64-encoded-32-byte-key>
      - identity: {}
```

### Secret 最佳实践

1. **不提交 Secret 到 Git**

```bash
# 使用 .gitignore
echo "*.secret.yaml" >> .gitignore
echo "secrets/" >> .gitignore
```

2. **使用外部 Secret 管理**

```bash
# 从 Vault 同步 Secret
vault sync --path=kinetal/secrets my-secret

# 使用 External Secrets Operator
kinctl apply -f external-secret.yaml
```

3. **限制 Secret 访问**

```yaml
apiVersion: kinetal.io/v1
kind: Role
metadata:
  name: secret-reader
rules:
  - apiGroups: [""]
    resources: ["agentsecrets"]
    resourceNames: ["my-specific-secret"]  # 只允许访问特定 Secret
    verbs: ["get"]
```

4. **定期轮换 Secret**

```bash
# 自动轮换脚本
#!/bin/bash
NEW_PASSWORD=$(openssl rand -base64 32)
kinctl create secret generic db-password --from-literal=password=$NEW_PASSWORD --dry-run -o yaml | kinctl apply -f -

# 重启相关 Pod
kinctl rollout restart deployment/my-deployment
```

## 网络安全

### 网络策略

限制 Pod 间通信：

```yaml
apiVersion: kinetal.io/v1
kind: NetworkPolicy
metadata:
  name: api-network-policy
  namespace: default
spec:
  podSelector:
    matchLabels:
      app: api
  policyTypes:
    - Ingress
    - Egress
  ingress:
    - from:
        - podSelector:
            matchLabels:
              app: frontend
      ports:
        - protocol: TCP
          port: 8080
  egress:
    - to:
        - podSelector:
            matchLabels:
              app: database
      ports:
        - protocol: TCP
          port: 5432
```

### Service 网络配置

#### 内部服务

```yaml
apiVersion: kinetal.io/v1
kind: AgentService
metadata:
  name: internal-service
  annotations:
    service.kinetal.io/internal-only: "true"
spec:
  type: ClusterIP
  selector:
    matchLabels:
      app: internal
  ports:
    - port: 8080
```

#### 外部服务

```yaml
apiVersion: kinetal.io/v1
kind: AgentService
metadata:
  name: external-service
  annotations:
    service.beta.kinetal.io/load-balancer-source-ranges: "10.0.0.0/8,192.168.0.0/16"
spec:
  type: LoadBalancer
  loadBalancerSourceRanges:
    - 10.0.0.0/8
    - 192.168.0.0/16
  selector:
    matchLabels:
      app: external
  ports:
    - port: 80
      targetPort: 8080
```

## 节点安全

### 节点加固

1. **限制 SSH 访问**

```bash
# 仅允许特定 IP
echo "sshd: 10.0.0.0/8" >> /etc/hosts.allow
echo "sshd: ALL" >> /etc/hosts.deny
```

2. **禁用不必要的服务**

```bash
systemctl disable bluetooth
systemctl disable cups
```

3. **配置防火墙**

```bash
# 只开放必要端口
ufw allow 10500/tcp comment 'kinlet'
ufw allow 8080/tcp comment 'apiserver'
ufw enable
```

### 节点隔离

使用污点隔离专用节点：

```yaml
apiVersion: kinetal.io/v1
kind: KinNode
metadata:
  name: secure-node
spec:
  taints:
    - key: dedicated
      value: secure-workload
      effect: NoExecute
```

## Agent 安全

### Agent 镜像安全

1. **使用可信镜像源**

```yaml
spec:
  agents:
    - name: main
      image: gcr.io/trusted-repo/agent:latest
      imagePullPolicy: Always
```

2. **镜像扫描**

```bash
# 使用 Trivy 扫描镜像
trivy image my-agent:latest

# 使用 Clair 扫描
clair-scanner my-agent:latest
```

3. **镜像签名验证**

```bash
# 使用 cosign 签名
cosign sign --key cosign.key my-agent:latest

# 验证签名
cosign verify --key cosign.pub my-agent:latest
```

### Agent 资源限制

```yaml
spec:
  agents:
    - name: main
      resources:
        requests:
          cpu: "100m"
          memory: "128Mi"
        limits:
          cpu: "500m"
          memory: "512Mi"
```

### Agent 权限控制

限制 Agent 的能力：

```yaml
spec:
  agents:
    - name: main
      securityContext:
        runAsNonRoot: true
        runAsUser: 1000
        readOnlyRootFilesystem: true
        allowPrivilegeEscalation: false
        capabilities:
          drop:
            - ALL
```

## 审计日志

### 启用审计

```yaml
apiVersion: kinetal.io/v1
kind: AuditPolicy
rules:
  # 记录所有请求
  - level: Metadata
    resources:
      - group: ""
        resources: ["*"]

  # 记录敏感操作的请求体
  - level: RequestResponse
    resources:
      - group: ""
        resources: ["agentsecrets"]
```

### 查看审计日志

```bash
# 查看审计日志
cat /var/log/kinetal/audit.log | jq .

# 过滤特定操作
cat /var/log/kinetal/audit.log | jq 'select(.verb=="create")'
cat /var/log/kinetal/audit.log | jq 'select(.resource=="agentsecrets")'
```

## 安全检查清单

### 控制平面

- [ ] 启用 TLS 加密
- [ ] 启用认证
- [ ] 启用 RBAC
- [ ] 启用审计日志
- [ ] 限制 API Server 访问
- [ ] 启用 etcd 加密

### 数据平面

- [ ] 使用可信镜像
- [ ] 配置资源限制
- [ ] 启用网络安全策略
- [ ] 限制 Agent 权限
- [ ] 定期扫描镜像

### 节点

- [ ] 禁用不必要服务
- [ ] 配置防火墙
- [ ] 定期更新系统
- [ ] 限制 SSH 访问

### Secret

- [ ] 使用加密存储
- [ ] 定期轮换
- [ ] 限制访问权限
- [ ] 不提交到 Git

## 安全事件响应

### 检测入侵

```bash
# 查看异常事件
kinctl get events --field-selector type=Warning

# 查看 Failed 登录尝试
grep "Failed" /var/log/kinetal/auth.log

# 查看异常 Pod
kinctl get agentpods --field-selector status.phase=Failed
```

### 响应步骤

1. **隔离受影响资源**

```bash
# 标记命名空间为隔离
kinctl label namespace compromised isolation=true

# 删除可疑 Pod
kinctl delete agentpod <suspicious-pod>
```

2. **撤销凭证**

```bash
# 删除受影响的 Secret
kinctl delete secret <compromised-secret>

# 轮换所有 Token
kinctl rollout restart deployment --all
```

3. **调查和恢复**

```bash
# 导出审计日志
cat /var/log/kinetal/audit.log > incident.log

# 从备份恢复
kinctl apply -f backup.yaml
```

## 合规性

### CIS Benchmark

Kinetal 遵循 CIS Kubernetes Benchmark：

1. **控制平面安全**
   - API Server 认证
   - Scheduler 安全配置
   - Controller 安全配置

2. **etcd 安全**
   - 启用 TLS
   - 限制访问
   - 定期备份

3. **节点安全**
   - 最小化安装
   - 内核加固
   - 服务隔离

### 安全扫描工具

```bash
# 使用 kube-bench 检查
kube-bench run --targets=kinetal

# 使用 kube-hunter 网络扫描
kube-hunter --remote <cluster-address>
```

## 更多资源

- [CIS Kubernetes Benchmark](https://www.cisecurity.org/benchmark/kubernetes)
- [OWASP Kubernetes Security Guide](https://owasp.org/www-project-kubernetes-security-guide/)
- [Kinetal Security Advisories](https://github.com/kinetal/kinetal/security/advisories)