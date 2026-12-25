---
title: 让 AI 代理操作隔离的 Ubuntu 桌面：NVIDIA NOCA 安装、首个任务与审批边界
date: 2026-12-24T22:00:00+08:00
summary: NVIDIA NOCA 是开源的电脑操作代理，让 AI 在受控环境里操作桌面、浏览器和终端。本文说明适用条件、官方上手步骤与安全边界。
tags:
  - AI
  - NOCA
  - Agent
  - 电脑操作代理
  - NVIDIA
cover: /images/nvidia-noca-computer-use-agent/cover.svg
---

NOCA（Open Computer Agent）是 NVIDIA 开源的 computer-use agent 与命令行工具，让 AI 代理在 OpenShell 沙箱里通过目标机上的控制器操作桌面、浏览器和终端。它给想尝试用 AI 操作电脑、并愿意单独准备隔离测试环境的人用。本次未实机验证，命令与状态预期来自官方 [README](https://github.com/NVIDIA/NOCA) 与 [Quickstart](https://nvidia-noca.docs.buildwithfern.com/noca/docs/quickstart)，不是本机运行记录。

![NOCA 操作端、模型 API、沙箱、目标桌面与审批审计的关系](/images/nvidia-noca-computer-use-agent/architecture.svg)

*图：模型决策、隔离运行时、目标桌面和审批审计相互分离；目标机应使用一次性测试环境。*

NOCA 把决策、执行和隔离环境分开。控制端（operator host）用 `noca` 发起任务，管理 gateway、沙箱、目标机和模型路由；agent 运行在 OpenShell 沙箱（镜像 `ghcr.io/nvidia/noca`）中，由 planner、executor、assessor 分工。目标 Ubuntu 桌面运行 computer、browser、terminal 三个 HTTPS 控制器，代理通过它们读屏、控制鼠标键盘、操作浏览器和终端。NOCA 不内置模型权重，planner 与 general 角色调用你配置的 OpenAI 兼容端点；官方示例用 NVIDIA API catalog（`https://integrate.api.nvidia.com`），按用量计费。

## 适用与不适用
- **适合**：有 WSL2、Linux Docker、模型 API Key，并有一台可 SSH 的独立 Ubuntu 桌面，想按官方 Quickstart 尝试完整流程。
- **只有 Windows 本机**：暂不适合；官方 WSL2 路径不会在 WSL2 内创建目标 VM，需另备 Ubuntu 桌面或虚拟机。
- **不要用于**：生产环境、真实支付或公司账号；只用隔离测试机、一次性数据和恢复快照。

## 准备环境
- **控制端**：Windows 走官方 WSL2 路径，在 WSL2 Ubuntu 中运行 Linux CLI。`wsl --list --verbose` 里 Ubuntu 的 VERSION 应为 `2`，`ps -p 1 -o comm=` 应返回 `systemd`。Linux Docker 引擎须通过绝对 Unix 套接字可用（默认 `unix:///var/run/docker.sock`，不接受 TCP 或 SSH 端点），当前用户能成功运行 `docker info`（OSType 为 linux）和 `docker ps`。另需 `cosign`、已解锁的 Secret Service 凭据后端和出站 HTTPS；OpenShell 运行时由 `noca gateway start` 首次自动下载并校验，不用单独安装。
- **目标桌面**：一台已存在、可 SSH 登录的 Ubuntu 桌面，有活动的 X11 会话、允许密码认证，并有 sudo 权限安装控制器；端口 **8000、8001、8002** 要从 WSL2 控制端和 agent 沙箱两侧都能访问。WSL2 路径用 `vm add` 注册已有目标，不会自动创建 VM，也不装桌面环境或 VNC；需提前准备 Hyper-V/VMware 虚拟机或另一台 Ubuntu 机器，并用物理显示器或已有远程桌面保持 X11 会话。控制端是 Linux 主机时，才可用 `noca vm create` 由 Multipass 自动创建 Ubuntu 24.04 Xfce 目标。
- **模型**：一个 OpenAI 兼容端点和 API Key（官方示例为 NVIDIA API catalog，[build.nvidia.com](https://build.nvidia.com)），以及 planner 模型和可接收截图的 general（视觉）模型两个 ID。两者都要支持 Chat Completions 和强制工具调用，可由同一模型担任。

## 下载与安装
官方下载入口是 [NVIDIA/NOCA Releases](https://github.com/NVIDIA/NOCA/releases)。截至 2026-12-24，最新版本为 [v0.0.2](https://github.com/NVIDIA/NOCA/releases/tag/v0.0.2)（2026-12-23 发布），而官方 Quickstart 的安装示例仍用 `v0.0.1`。复制前先在 Releases 页确认 tag，确保该版本包含 CLI、签名控制器和 `agent-image.json`；同一终端的后续命令都用这个 tag。在 WSL2 Ubuntu 终端执行官方安装脚本：
```bash
NOCA_TAG=v0.0.1
curl -fsSL "https://github.com/NVIDIA/NOCA/releases/download/$NOCA_TAG/install.sh" | NOCA_INSTALL_VERSION="$NOCA_TAG" sh
export PATH="$HOME/.local/bin:$PATH"
noca version
```

`noca version` 应输出与 tag 对应的版本号，官方示例 `v0.0.1` 对应 `noca 0.0.1`。创建沙箱时，CLI 会用内置公钥校验 `ghcr.io/nvidia/noca` 镜像的 manifest 摘要（需要 cosign）；除非明确使用兼容的未签名镜像并了解风险，不要加 `--skip-image-verification`。

## 首次启动与配置模型
先用 WSL2 的 Linux Secret Service 凭据后端（不是 Windows 凭据管理器）保存 Key，再启动 gateway；首次启动会自动下载并校验 OpenShell：
```bash
noca credentials configure --backend secret-service
noca credentials doctor
noca gateway start
noca gateway status
```
`noca gateway status` 正常应显示 `connected`。凭据检查报错时，先按官方[凭据存储文档](https://github.com/NVIDIA/NOCA/blob/main/docs/credential-storage.md)处理，例如解锁 Secret Service 集合；无图形界面的 Linux 主机可改用 systemd 后端。gateway 就绪后，在隐藏输入提示下粘贴 API Key 并输入两个模型 ID，再创建 provider、两条路由并启动 router：
```bash
read -r -s -p 'NVIDIA API key: ' NVIDIA_API_KEY
export NVIDIA_API_KEY
read -r -p 'Planning model ID: ' PLANNING_MODEL
read -r -p 'Vision-capable general model ID: ' GENERAL_MODEL
noca router provider create --name docs-nvidia --type nvidia --base-url https://integrate.api.nvidia.com --from-existing
noca router route add --alias noca/planning --provider docs-nvidia --model "$PLANNING_MODEL" --timeout 600
noca router route add --alias noca/general --provider docs-nvidia --model "$GENERAL_MODEL" --timeout 600
noca router start
```

`noca router status` 应显示 `Status: running (PID …)`，`noca router route list` 应列出 `noca/planning`、`noca/general` 和你输入的模型 ID。router 从启动它的终端读取 Key；不要把它写进命令行参数、脚本、截图或日志。

## 注册目标与创建沙箱
运行 `noca vm add --service-tag "$NOCA_TAG"`，按提示选 `byovm`，输入未使用的目标名，并提供目标 Ubuntu 的 SSH 地址、端口和拥有该图形会话的账户密码。注册会部署控制器，不需要 Multipass，也不安装桌面环境或 VNC。完成后列出目标并读入目标名：
```bash
noca vm list
read -r -p 'Target name from vm list: ' TARGET_VM
noca sandbox create --name docs-native --base-tag "$NOCA_TAG" --pull-policy always
noca sandbox link docs-native "$TARGET_VM"
```

官方文档中，`noca vm test "$TARGET_VM"` 应通过 SSH 连通检查，`noca vm services status "$TARGET_VM"` 应显示 computer、browser、terminal 三个服务就绪，`noca sandbox info docs-native` 应把目标列为已链接的 VM，`noca router probe docs-native` 应返回沙箱到 router 的连通成功且不调用模型提供方。

## 运行第一个任务
官方 Quickstart 的第一个任务只让代理观察并描述当前桌面，不改文件或应用。使用一个未用过的任务 ID：
```bash
noca task start docs-native --task-id docs-screenshot-1 --query 'Take a screenshot of the current desktop and describe what is visible. Do not interact with applications or change files on the target.'
noca task status docs-native --task-id docs-screenshot-1
noca task result docs-native --task-id docs-screenshot-1
noca task events docs-native --task-id docs-screenshot-1 --limit 100
```
`task start` 返回只表示任务已开始，不代表完成。官方文档中，`task status` 应为 `completed`（原生 agent 侧报告 `succeeded`），`task result` 返回的桌面描述应与你从目标显示器或远程桌面看到的一致，`task events` 应有截图引用、模型调用、工具动作和审批记录。若任务停下请求输入或审批，用 `noca task feedback list docs-native --task-id docs-screenshot-1` 查看待处理请求；批准时按提示取请求 ID，运行 `noca task respond docs-native --task-id docs-screenshot-1 --request-id "$REQUEST_ID" --decision approve`，回答提问改用 `--message`。处理后用 `noca task start docs-native --task-id docs-screenshot-1` 恢复同一任务，不要再加 `--query`。熟悉后可从官方 [examples/demos](https://github.com/NVIDIA/NOCA/blob/main/examples/demos/README.md) 选低风险示例，例如 README 给出的照片调色任务。

## 安全边界
- **审批不是安全保证**：Quickstart 保持工具审批开启，遇到需要确认的动作会暂停；它只是人工检查点，任务完成记录本身也不是安全评估。
- **截图会出网，记录会保存**：目标桌面截图会发给所配置的模型提供方；任务事件、操作截图和录屏类记录可能含敏感信息，未脱敏不要公开分享。使用前先阅读模型提供方的数据与保留政策。
- **只用一次性数据**：不要在目标机登录真实邮箱、银行、支付或公司账号；目标机与宿主之间禁用不必要的共享目录，并准备恢复快照。
- **控制费用与密钥**：planner 与 general 两条路由都会产生请求，API 按用量计费，先在提供方设置预算或额度上限。Key 只通过隐藏输入保存，CLI router 把提供方凭据留在沙箱之外；不要把它写进脚本、命令参数、截图或日志。
