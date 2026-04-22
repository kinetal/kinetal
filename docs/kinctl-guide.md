# kinctl 使用指南

kinctl 是 Kinetal 的命今行工具，用于管理 Kinetal 资源。

## 安装

### 从源码编译

```bash
git clone https://github.com/kinetal/kinetal.git
cd kinetal
cargo build --release
sudo cp target/release/kinctl /usr/local/bin/
```

### 使用 Homebrew（macOS）

```bash
brew install kinetal/tap/kinctl
```

### 使用 Scoop（Windows）

```powershell
scoop bucket add kinetal
scoop install kinctl
```

## 基本用法

### 帮助信息

```bash
# 查看全局帮助
kinctl --help

# 查看子命令帮助
kinctl get --help
kinctl apply --help
```

### 连接到 API Server

```bash
# 使用默认地址
kinctl get nodes

# 指定 API Server 地址
kinctl --server=https://api.kinetal.io get nodes

# 使用环境变量
export KINetal_SERVER=https://api.kinetal.io
kinctl get nodes
```

### 配置

kinctl 使用以下配置文件（按优先级）：

1. `--config` 参数指定的文件
2. `$HOME/.kinetal/config.yaml`
3. `$HOME/.kinetal/config`

配置文件示例：

```yaml
server: https://api.kinetal.io
namespace: default
timeout: 30
```

## 资源操作

### 创建/更新资源

```bash
# 从文件创建资源
kinctl apply -f my-pod.yaml

# 从目录创建所有资源
kinctl apply -f ./configs/

# 干运行（不实际创建）
kinctl apply -f my-pod.yaml --dry-run

# 使用标准输入
cat my-pod.yaml | kinctl apply -f -
```

### 查看资源

```bash
# 列出所有节点
kinctl get nodes

# 列出指定命名空间的资源
kinctl get agentpods -n default

# 列出所有命名空间的资源
kinctl get agentpods --all-namespaces

# 使用标签过滤
kinctl get agentpods -l app=my-app
kinctl get agentpods -l 'app in (app1,app2)'

# 使用字段选择器
kinctl get agentpods --field-selector status.phase=Running

# 指定输出格式
kinctl get nodes -o wide
kinctl get agentpods -o yaml
kinctl get agentpods -o json

# 只查看名称
kinctl get agentpods -o name

# 监视资源变化
kinctl get agentpods -w
```

### 描述资源

```bash
# 查看资源详细信息
kinctl describe agentpod my-pod
kinctl describe deployment my-deployment
kinctl describe node node-1

# 指定命名空间
kinctl describe agentpod my-pod -n production
```

### 删除资源

```bash
# 删除单个资源
kinctl delete agentpod my-pod
kinctl delete deployment my-deployment

# 删除指定命名空间的资源
kinctl delete agentpod my-pod -n default

# 使用标签批量删除
kinctl delete agentpods -l app=my-app

# 使用文件删除
kinctl delete -f my-pod.yaml

# 从目录删除
kinctl delete -f ./configs/

# 强制删除（忽略最终izers）
kinctl delete agentpod my-pod --force

# 等待删除完成
kinctl delete agentpod my-pod --wait
```

### 编辑资源

```bash
# 编辑资源配置
kinctl edit agentpod my-pod

# 使用指定编辑器
KINetal_EDITOR=vim kinctl edit agentpod my-pod

# 编辑最后应用的配置
kinctl edit agentpod my-pod --last-applied
```

## Deployment 操作

### 缩放

```bash
# 设置副本数
kinctl scale deployment/my-deployment --replicas=5

# 查看当前副本数
kinctl get deployment my-deployment -o yaml | grep replicas
```

### 更新

```bash
# 更新镜像
kinctl set image deployment/my-deployment worker=claude-sonnet:latest

# 更新环境变量
kinctl set env deployment/my-deployment APP_ENV=production

# 更新资源限制
kinctl set resources deployment/my-deployment --requests='cpu=1,memory=2Gi'

# 暂停部署
kinctl pause deployment/my-deployment

# 恢夏部署
kinctl resume deployment/my-deployment
```

### 回滚

```bash
# 回滚到上一版本
kinctl rollout undo deployment/my-deployment

# 回滚到特定版本
kinctl rollout undo deployment/my-deployment --to-revision=3

# 查看回滚历史
kinctl rollout history deployment/my-deployment

# 查看回滚状态
kinctl rollout status deployment/my-deployment
```

### 状态

```bash
# 查看部署状态
kinctl rollout status deployment/my-deployment

# 持续监控
kinctl rollout status deployment/my-deployment --watch
```

## 日志

### 查看 Agent 日志

```bash
# 查看 Pod 中指定 Agent 的日志
kinctl logs agentpod/my-pod --agent=worker

# 查看所有 Agent 的日志
kinctl logs agentpod/my-pod

# 持续跟踪日志
kinctl logs agentpod/my-pod -f

# 查看最近的 N 行
kinctl logs agentpod/my-pod --tail=100

# 查看特定时间段的日志
kinctl logs agentpod/my-pod --since=1h
```

## 调试

### 端口转发

```bash
# 转发本地端口到 AgentPod
kinctl port-forward agentpod/my-pod 8080:8080

# 转发多个端口
kinctl port-forward agentpod/my-pod 8080:80 8443:443
```

### 进入 Pod

```bash
# 进入 AgentPod 的调试 Shell
kinctl exec agentpod/my-pod -- bash
kinctl exec agentpod/my-pod -- sh

# 执行单条命令
kinctl exec agentpod/my-pod -- ps aux
kinctl exec agentpod/my-pod -- env

# 指定 Agent
kinctl exec agentpod/my-pod --agent=worker -- bash
```

### 复制文件

```bash
# 复制文件到 Pod
kinctl cp ./local.txt agentpod/my-pod:/path/in/pod/

# 从 Pod 复制文件
kinctl cp agentpod/my-pod:/path/in/pod/file.txt ./local/

# 复制目录
kinctl cp -r ./local-dir agentpod/my-pod:/path/in/pod/
```

## 命名空间操作

```bash
# 创建命名空间
kinctl create namespace my-namespace

# 查看命名空间
kinctl get namespaces

# 设置当前命名空间
kinctl config set-context --namespace=my-namespace

# 查看当前上下文
kinctl config view

# 切换命名空间
kinctl config use-context my-namespace

# 删除命名空间
kinctl delete namespace my-namespace
```

## 配额查看（规划中）

```bash
# 查看资源配额
kinctl get quota -n my-namespace

# 描述配额使用
kinctl describe quota -n my-namespace
```

## 事件查看（规划中）

```bash
# 查看所有事件
kinctl get events

# 查看特定资源的事件
kinctl get events --field-selector involvedObject.name=my-pod

# 按类型过滤
kinctl get events --field-selector type=Warning

# 监视事件
kinctl get events -w

# 查看最近的事件
kinctl get events --sort-by='.lastTimestamp'
```

## 输出格式

### 自定义列

```bash
# 使用自定义列
kinctl get agentpods -o custom-columns=NAME:.metadata.name,STATUS:.status.phase,AGE:.metadata.creationTimestamp

# 使用模板
kinctl get agentpods -o go-template='{{range .items}}{{.metadata.name}} - {{.status.phase}}{{"\n"}}{{end}}'
```

### JSON 输出

```bash
# 输出 JSON
kinctl get agentpods -o json

# 使用 jq 处理
kinctl get agentpods -o json | jq '.items[].metadata.name'
```

### YAML 输出

```bash
# 输出 YAML
kinctl get agentpods -o yaml

# 重定向到文件
kinctl get agentpods -o yaml > pods.yaml
```

## 别名和快捷方式

创建常用命令的别名：

```bash
# Bash/Zsh
alias kgp='kinctl get agentpods'
alias kgd='kinctl get deployments'
alias kdp='kinctl describe agentpod'
alias kdpd='kinctl describe deployment'
```

## 自动补全

```bash
# Bash
source <(kinctl completion bash)
echo "source <(kinctl completion bash)" >> ~/.bashrc

# Zsh
source <(kinctl completion zsh)
echo "source <(kinctl completion zsh)" >> ~/.zshrc

# Fish
kinctl completion fish | source
echo "kinctl completion fish | source" >> ~/.config/fish/config.fish
```

## 故障排查

### 连接问题

```bash
# 测试 API Server 连接
kinctl version
curl -I https://api.kinetal.io/health

# 检查证书问题
kinctl get nodes --insecure-skip-tls-verify

# 使用详细模式
kinctl get nodes -v=9
```

### 认证问题

```bash
# 查看当前认证信息
kinctl config view

# 设置 API Token
kinctl config set-token <your-token>

# 使用临时 Token
kinctl --token=<token> get nodes
```

### 资源不存在

```bash
# 查看所有命名空间
kinctl get namespaces --all-namespaces

# 查看所有资源
kinctl get agentpods --all-namespaces

# 搜索资源
kinctl get agentpods --all-namespaces | grep my-pod
```

## 最佳实践

### 1. 使用版本控制

```bash
# 将所有配置保存在 Git 仓库
git init
git add configs/
git commit -m "Initial configurations"
```

### 2. 使用标签组织

```yaml
metadata:
  labels:
    app: my-app
    version: v1.0.0
    environment: production
    owner: team-platform
```

### 3. 使用命名空间隔离

```bash
# 开发环境
kinctl create namespace dev
kinctl apply -f dev/ -n dev

# 生产环境
kinctl create namespace prod
kinctl apply -f prod/ -n prod
```

### 4. 验证配置

```bash
# 应用前验证
kinctl apply -f config.yaml --dry-run
kinctl apply -f config.yaml --validate-only

# 查看 Diff
kinctl diff -f new-config.yaml
```

### 5. 监控变更

```bash
# 持续监视资源
watch 'kinctl get deployments'

# 使用 watch 命令
kinctl get deployments -w
```