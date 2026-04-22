# 监控和故障排查

本文档介绍如何监控 Kinetal 集群和排查常见问题。

## 监控

### 组件健康检查

#### API Server

```bash
# 健康检查端点
curl http://localhost:8080/health
curl http://localhost:8080/healthz

# 查看指标（如果启用）
curl http://localhost:8080/metrics
```

#### 节点健康

```bash
# 使用 kinctl 查看节点状态
kinctl get nodes

# 输出示例：
# NAME        STATUS   AGE
# node-1      Ready    2d
# node-2      NotReady  1h
# node-3      Ready    5d
```

#### Pod 状态

```bash
# 查看所有 Pod 状态
kinctl get agentpods

# 按状态分组
kinctl get agentpods -l status.phase=Running
kinctl get agentpods -l status.phase=Pending
kinctl get agentpods -l status.phase=Failed
```

### 日志查看

#### 组件日志

```bash
# systemd 管理的服务
journalctl -u kin-apiserver -f
journalctl -u kin-scheduler -f
journalctl -u kin-controller -f
journalctl -u kinlet -f

# Docker 运行的服务
docker logs -f kin-apiserver
docker logs -f kin-scheduler
```

#### Agent 日志

```bash
# 查看 Pod 日志
kinctl logs agentpod/my-pod

# 查看特定 Agent 的日志
kinctl logs agentpod/my-pod --agent=worker

# 持续跟踪日志
kinctl logs agentpod/my-pod -f

# 查看最近的日志
kinctl logs agentpod/my-pod --tail=100
```

### 事件查看

```bash
# 查看所有事件
kinctl get events

# 按资源过滤
kinctl get events --field-selector involvedObject.name=my-pod

# 按类型过滤
kinctl get events --field-selector type=Warning
kinctl get events --field-selector type=Error

# 按时间排序
kinctl get events --sort-by='.lastTimestamp'
```

## 常见问题排查

### 问题：Pod 一直处于 Pending 状态

#### 可能原因

1. 没有可用节点
2. 节点资源不足
3. 调度失败
4. 节点选择器不匹配

#### 排查步骤

```bash
# 1. 检查节点状态
kinctl get nodes

# 2. 查看 Pod 详情
kinctl describe agentpod my-pod

# 3. 查看调度器日志
journalctl -u kin-scheduler -f

# 4. 检查节点资源
kinctl describe node <node-name>
```

#### 解决方案

```bash
# 添加更多节点
# 或

# 检查 nodeSelector 配置
kinctl get agentpod my-pod -o yaml | grep -A 5 nodeSelector

# 移除不必要的资源请求
# 或

# 检查污点和容忍
kinctl get nodes -o yaml | grep -A 10 taints
```

### 问题：Pod 处于 Failed 状态

#### 可能原因

1. Agent 镜像拉取失败
2. 配置错误
3. 资源不足
4. LLM API 连接失败

#### 排查步骤

```bash
# 1. 查看 Pod 状态和事件
kinctl describe agentpod my-pod

# 2. 查看 Pod 日志
kinctl logs agentpod my-pod --previous

# 3. 检查 Agent 状态
kinctl get agentpod my-pod -o yaml | grep -A 20 agentStatuses
```

#### 解决方案

```bash
# 检查镜像名称和标签
kinctl get agentpod my-pod -o yaml | grep image:

# 检查 Secret 引用
kinctl get agentpod my-pod -o yaml | grep -A 5 apiKeyRef

# 增加 CPU/内存限制
kinctl patch agentpod my-pod -p '{"spec":{"agents":[{"name":"main","resources":{"limits":{"memory":"2Gi"}}]}}'
```

### 问题：Deployment 副本数不正确

#### 可能原因

1. ReplicaSet 控制器问题
2. 调度问题
3. 资源不足

#### 排查步骤

```bash
# 1. 查看 Deployment 状态
kinctl describe deployment my-deployment

# 2. 查看 ReplicaSet 状态
kinctl get agentreplicasets -l app=my-app

# 3. 查看 Pod 数量
kinctl get agentpods -l app=my-app

# 4. 查看控制器日志
journalctl -u kin-controller -f
```

#### 解决方案

```bash
# 手动扩缩
kinctl scale deployment/my-deployment --replicas=3

# 查看调度问题
kinctl describe deployment my-deployment | grep -A 10 Events

# 检查是否有冲突的 ReplicaSet
kinctl get agentreplicasets -l app=my-app -o yaml
```

### 问题：节点 NotReady

#### 可能原因

1. Kinlet 进程崩溃
2. 网络问题
3. 资源压力
4. etcd 连接问题

#### 排查步骤

```bash
# 1. 检查节点状态
kinctl get nodes

# 2. 查看节点详情
kinctl describe node <node-name>

# 3. 查看节点条件
kinctl get nodes -o yaml | grep -A 30 conditions

# 4. 查看 kinlet 日志
journalctl -u kinlet@<node-name> -f
```

#### 解决方案

```bash
# 重启 kinlet
systemctl restart kinlet@node-1

# 检查 kinlet 配置
cat /etc/kinetal/kinlet/node-1.toml

# 检查 etcd 连接
etcdctl endpoint health
```

### 问题：API Server 无法访问

#### 可能原因

1. 服务未启动
2. 端口被占用
3. 防火墙阻止
4. TLS 证书问题

#### 排查步骤

```bash
# 1. 检查服务状态
systemctl status kin-apiserver

# 2. 检查端口监听
netstat -tlnp | grep 8080
# 或
lsof -i :8080

# 3. 查看服务日志
journalctl -u kin-apiserver -n 50

# 4. 测试连接
curl -v http://localhost:8080/health
```

#### 解决方案

```bash
# 启动服务
systemctl start kin-apiserver

# 检查配置
cat /etc/kinetal/apiserver.toml

# 检查防火墙
sudo iptables -L -n | grep 8080
# 或
sudo firewall-cmd --list-ports
```

### 问题：Secret 无法挂载

#### 可能原因

1. Secret 名称错误
2. 命名空间不匹配
3. Secret 数据格式错误

#### 排查步骤

```bash
# 1. 检查 Secret 是否存在
kinctl get secret my-secret -n <namespace>

# 2. 查看 Secret 内容
kinctl get secret my-secret -o yaml

# 3. 查看 Pod 引用
kinctl get agentpod my-pod -o yaml | grep -A 10 secretRef
```

#### 解决方案

```bash
# 创建正确的 Secret
cat > secret.yaml << EOF
apiVersion: kinetal.io/v1
kind: AgentSecret
metadata:
  name: my-secret
  namespace: default
stringData:
  apiKey: "your-actual-api-key"
EOF

kinctl apply -f secret.yaml
```

## 性能问题

### API Server 响应慢

#### 监控

```bash
# 查看 API Server 指标
curl http://localhost:8080/metrics | grep apiserver_request_duration

# 查看 etcd 延迟
etcdctl endpoint status --write-out=table
```

#### 优化建议

1. 增加 etcd 连接池大小
2. 启用 etcd 缓存
3. 使用索引查询
4. 水平扩容 API Server

### 调度延迟高

#### 监控

```bash
# 查看调度器指标
# (需要集成 Prometheus)

# 查看 Pending Pod 数量
kinctl get agentpods --field-selector status.phase=Pending
```

#### 优化建议

1. 增加调度器并发度
2. 使用节点选择器减少候选节点
3. 启用调度器缓存

### 内存使用高

#### 监控

```bash
# 查看组件内存使用
ps aux | grep kin
top -p $(pgrep kin)

# 查看 etcd 内存
etcdctl endpoint status
```

#### 优化建议

1. 调整 etcd 缓存大小
2. 减少 Watch 事件数量
3. 启用资源压缩

## 网络问题

### 节点间无法通信

#### 排查步骤

```bash
# 1. 测试连通性
ping <node-ip>

# 2. 测试端口
telnet <node-ip> 10500  # kinlet gRPC 端口
nc -zv <node-ip> 10500

# 3. 查看防火墙规则
sudo iptables -L -n | grep 10500
```

#### 解决方案

```bash
# 开放必需端口
sudo iptables -A INPUT -p tcp --dport 10500 -j ACCEPT

# 或使用 firewalld
sudo firewall-cmd --add-port=10500/tcp --permanent
sudo firewall-cmd --reload
```

### DNS 解析失败

#### 排查步骤

```bash
# 1. 测试 DNS 解析
nslookup my-service.default.svc.kinetal.local

# 2. 检查 CoreDNS 配置
kinctl get configmap coredns -n kin-system

# 3. 查看 Service
kinctl get services
```

#### 解决方案

```bash
# 使用 FQDN
my-service.default.svc.kinetal.local

# 或使用 IP
kinctl get service my-service -o yaml | grep clusterIP
```

## 数据问题

### etcd 数据损坏

#### 排查步骤

```bash
# 1. 检查 etcd 状态
etcdctl endpoint status

# 2. 检查 etcd 日志
journalctl -u etcd -f

# 3. 尝试简单的读取
etcdctl get / --prefix --keys-only
```

#### 恢复方案

```bash
# 1. 备份当前数据
etcdctl snapshot save backup.db

# 2. 停止 etcd
systemctl stop etcd

# 3. 删除损坏数据
rm -rf /var/lib/etcd/*

# 4. 从备份恢复
etcdctl snapshot restore backup.db

# 5. 启动 etcd
systemctl start etcd
```

### 资源版本冲突

#### 问题说明

```bash
# 错误示例：
Error: Conflict: resource version mismatch
```

#### 解决方案

```bash
# 1. 重新获取资源
kinctl get agentpod my-pod > current-pod.yaml

# 2. 修改配置
vim current-pod.yaml

# 3. 重新应用
kinctl apply -f current-pod.yaml
```

## 调试技巧

### 启用调试日志

```bash
# 环境变量设置日志级别
export RUST_LOG=kinetal=debug

# 指定组件
export RUST_LOG=kinetal::scheduler=trace

# 启动服务
./kin-scheduler
```

### 使用详细输出

```bash
# kinctl 详细模式
kinctl get pods -v=6
kinctl get pods -v=9  # 最详细

# 显示原始 JSON
kinctl get pods -o json
```

### Watch 资源变更

```bash
# 监视 Pod 变化
kinctl get agentpods -w

# 监视 Deployment 变化
kinctl get agentdeployments -w

# 监视事件
kinctl get events -w
```

### 导出当前状态

```bash
# 导出所有资源
kinctl get all -o yaml > backup.yaml

# 导出特定命名空间
kinctl get all -n production -o yaml > production-backup.yaml
```

## 工具推荐

### 日志聚合

- **Loki**: 开源日志聚合系统
- **ELK Stack**: Elasticsearch + Logstash + Kibana
- **Grafana Loki**: Prometheus 兼容

### 指标监控

- **Prometheus**: 开源监控系统
- **Grafana**: 可视化仪表板
- **VictoriaMetrics**: 高性能替代品

### 链路追踪

- **Jaeger**: 分布式追踪
- **Zipkin**: 分布式追踪系统
- **Tempo**: Tempo 可观测性平台

### 告警

- **Alertmanager**: Prometheus 告警管理
- **Grafana**: 内置告警功能
- **PagerDuty**: 专业告警服务

## 获取帮助

如果问题仍未解决：

1. 查看 [GitHub Issues](https://github.com/kinetal/kinetal/issues)
2. 搜索现有问题
3. 创建新的 Issue，包含：
   - Kinetal 版本
   - 复现步骤
   - 错误消息和日志
   - 系统环境信息
4. 加入 [社区讨论](https://github.com/kinetal/kinetal/discussions)