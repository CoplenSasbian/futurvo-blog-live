---
title: 让 AI 代理操作隔离的 Ubuntu 桌面：NVIDIA NOCA 安装、首个任务与审批边界
date: 2026-12-24T22:00:00+08:00
summary: NVIDIA NOCA 是开源的 computer-use agent 与 CLI，可在隔离目标机上操作桌面、浏览器和终端。本文介绍它的架构、Windows 上需要准备的 WSL2、Docker、OpenShell 与独立 Ubuntu 桌面、模型 API 配置和首次任务流程；实测待环境补齐。
tags:
  - AI
  - NOCA
  - Agent
  - 电脑操作代理
  - NVIDIA
cover: /images/nvidia-noca-computer-use-agent/cover.svg
---

读完本文，你可以判断 NVIDIA NOCA 是否适合自己的环境，并按官方资料完成控制端准备、CLI 与 gateway 安装、模型和凭据配置、独立 Ubuntu 桌面注册，以及第一个桌面观察任务的完整流程；文中同时给出状态检查、审批与隐私边界、常见限制、清理回退和未实测范围。NOCA（Open Computer Agent）是 NVIDIA 开源的 computer-use agent 与命令行工具：代理运行在 OpenShell 沙箱里，通过目标机上的控制器操作桌面、浏览器和终端，模型经 OpenAI 兼容端点调用。

资料核对截至 2026 年 12 月 24 日。GitHub 最新 Release 为 [**v0.0.2**](https://github.com/NVIDIA/NOCA/releases/tag/v0.0.2)（2026 年 12 月 23 日发布），仓库为 [NVIDIA/NOCA](https://github.com/NVIDIA/NOCA)，NVIDIA 自有代码采用 Apache-2.0 许可，第三方组件保留各自许可。本文基于官方 README、Quickstart 与 Release 说明整理；当前环境缺少 Linux Docker 引擎、独立 Ubuntu 桌面目标和模型 API 配置，未完成端到端实机验证，文中命令与预期输出均来自官方文档，实际字段和结果以你所安装版本的官方 Quickstart 为准。

## 它要解决什么

NOCA 要解决的是让 AI 代理在受控环境里跨桌面应用、浏览器和终端执行多步电脑操作。模型 API 只覆盖“决策”这一层：NOCA 不内置模型权重，planner 与执行角色调用你配置的 OpenAI 兼容端点，使用 NVIDIA API catalog 等托管服务时按用量计费，价格与限流以模型提供方为准。只把模型接到一台日常桌面并不能安全完成这件事——代理会看到屏幕、可能接触凭据，还可能执行删除、发送、下单类动作；因此 NOCA 把操作端 CLI、模型路由、OpenShell 沙箱、目标桌面控制器和模型端点分开，并把隔离目标机、工具审批、录屏与动作记录、凭据不进沙箱、可替换模型和多 VM 并行作为官方 README 列出的设计目标。这些是官方功能与目标说明，不代表本文已实测其效果或性能。

## 运行架构与组成

![NOCA 操作端、模型 API、沙箱、目标桌面与审批审计的关系](/images/nvidia-noca-computer-use-agent/architecture.svg)

*图：模型决策、隔离运行时、目标桌面和审批审计相互分离；目标机应使用一次性测试环境。*

一次任务涉及四部分：

1. **operator 与 CLI**：你在终端用 `noca` 发起任务、管理 gateway、沙箱、目标机和模型路由；CLI 的 router 负责转发模型请求，并把提供方凭据留在沙箱之外。
2. **OpenShell 沙箱与 agent**：agent（Python，基于 Pydantic AI）运行在 OpenShell 沙箱中，包含 planner（规划步骤）、executor（通过桌面、浏览器、终端工具执行动作）和 assessor（按任务要求评估结果）角色；assessor 使用 planner 的模型配置。沙箱镜像为 `ghcr.io/nvidia/noca`，创建时由 CLI 拉取并校验签名。
3. **目标桌面与控制器**：目标 Ubuntu 桌面上运行 computer、browser、terminal 三个 HTTPS 控制器，代理通过它们读取屏幕、控制鼠标键盘、操作浏览器和终端。
4. **模型端点**：planner 与执行角色可使用相同或不同的 OpenAI 兼容端点；官方 Quickstart 使用 NVIDIA API catalog（`https://integrate.api.nvidia.com`）。

任务状态、执行事件、操作截图和审批记录都会保存，可通过 CLI 查看；架构与 agent 细节见官方 [README](https://github.com/NVIDIA/NOCA) 与文档站。

## 适用与不适用

| 你的情况 | 建议 |
| --- | --- |
| 想了解 computer-use agent 的架构、沙箱与审批机制 | 可先读本文和官方文档 |
| 有 WSL2、Linux Docker、模型 API Key，并有一台可 SSH 的独立 Ubuntu 桌面 | 可按官方 Quickstart 尝试完整流程 |
| 只有 Windows 本机，没有额外 Ubuntu 桌面或虚拟机 | 先准备目标桌面；官方 WSL2 路径不会在 WSL2 内自动创建目标 VM |
| 想操作生产环境、真实支付或公司账号 | 不适合；应使用隔离测试机、一次性数据和恢复快照 |

## 前置条件

官方把运行 `noca`、gateway、沙箱和 router 的一侧称为**控制端（operator host）**，把被操作的桌面称为**目标（target）**。Windows 上的官方路径是在 WSL2 Ubuntu 中运行 Linux CLI，并使用一台已存在的独立 Ubuntu 桌面作为目标。

**WSL2 控制端**

- WSL2 中安装 Ubuntu；在 PowerShell 运行 `wsl --list --verbose`，Ubuntu 的 VERSION 列应为 `2`。
- Ubuntu 内 systemd 可用：`ps -p 1 -o comm=` 应返回 `systemd`；`systemctl --user status` 能显示用户服务管理器状态，而不是连接总线错误。
- Linux Docker 引擎通过绝对 Unix 套接字可用（默认 `unix:///var/run/docker.sock`，不接受 TCP 或 SSH 端点）；`docker info` 的 Server 段应显示 `OSType: linux`，且 `docker ps` 在当前用户下可成功。
- 安装 `cosign`、`lsof`、`curl`、`tar`、`sha256sum`；cosign 用于镜像签名校验，可执行文件不在默认查找路径时用 `NOCA_COSIGN_BIN` 指定其绝对路径。
- 有可用且已解锁的 Secret Service 凭据后端，用于保存 API Key；WSL2 使用 Linux 凭据后端，不是 Windows 凭据管理器。无图形界面的 Linux 主机可改用 systemd 后端（需要 `systemd-creds --user` 可用）。
- OpenShell 是每个托管沙箱（包括 Lite 模式）都使用的运行时，由 `noca gateway start` 首次启动时自动下载并校验到版本化缓存，无需单独安装；控制端需要允许出站 HTTPS，以下载运行时并拉取、校验镜像。

**独立 Ubuntu 目标桌面**

- 一台已存在、可通过 SSH 登录的 Ubuntu 桌面，有活动的 X11 图形会话，允许密码认证，并有 sudo 权限用于安装控制器。
- 目标控制器端口 **8000、8001、8002** 必须从 WSL2 控制端和 agent 沙箱两侧都可达。
- WSL2 路径**不会**用 Multipass 在 WSL2 内创建目标 VM，也不会替你安装桌面环境或 VNC；需要提前用 Hyper-V/VMware 准备一台 Ubuntu 桌面虚拟机，或使用局域网内另一台 Ubuntu 物理机，并通过物理显示器或已有远程桌面保持其 X11 会话可用。
- 如果改用 Linux 主机作为控制端，则可由 `noca vm create` 通过 Multipass 自动创建 Ubuntu 24.04 Xfce 目标 VM；本文的 Windows/WSL2 路径使用 `vm add` 注册已有目标。

**模型与 API**

- 一个 OpenAI 兼容端点和 API Key；官方示例使用 NVIDIA API catalog（[build.nvidia.com](https://build.nvidia.com)）。
- 两个模型 ID：planner 模型与可接收截图的 general（视觉）模型；两者都要支持 Chat Completions 和强制工具调用（forced tool calls），general 模型还需能接收截图。若同一个模型满足全部要求，两条路由可以使用同一模型。
- 调用可能产生费用，先在提供方设置预算或额度上限；不要把明文 Key 写进脚本、命令参数、截图或日志。

## 下载、校验与安装

安装与配置命令来自官方 [Quickstart](https://nvidia-noca.docs.buildwithfern.com/noca/docs/quickstart) 和 [NVIDIA/NOCA Releases](https://github.com/NVIDIA/NOCA/releases)。官方 Quickstart 用 `NOCA_TAG` 指定版本，文档中的示例 tag 当前为 `v0.0.1`；截至本文核对日，Releases 页最新版本为 `v0.0.2`（2026-12-23）。复制命令前，先到 Releases 页确认要安装的 tag，并确认该版本包含 CLI、签名控制器和 `agent-image.json`；同一终端的后续命令都使用同一个 tag。

在 WSL2 Ubuntu 终端执行官方安装脚本。下例保留官方文档的示例 tag；安装最新版时，把 `NOCA_TAG` 改成你在 Releases 页确认的版本：

```bash
NOCA_TAG=v0.0.1
curl -fsSL "https://github.com/NVIDIA/NOCA/releases/download/$NOCA_TAG/install.sh" | NOCA_INSTALL_VERSION="$NOCA_TAG" sh
export PATH="$HOME/.local/bin:$PATH"
noca version
```

`noca version` 应输出与 tag 对应的版本号（去掉前导 `v`）；官方示例中 `v0.0.1` 对应 `noca 0.0.1`，后接 commit 与构建日期。

校验方面：安装脚本经 HTTPS 从 GitHub Releases 下载；创建沙箱时，CLI 会用内置公钥校验 `ghcr.io/nvidia/noca` 镜像的 manifest 摘要，即使镜像已缓存也会校验（这一步需要 cosign）；目标控制器包的签名由 CLI 内部校验；OpenShell 运行时在首次使用时自动下载并校验。除非你明确使用兼容的未签名镜像并了解风险，否则不要加 `--skip-image-verification` 跳过校验。

## 启动 gateway 并配置凭据与模型

以下为官方 Quickstart 的首次配置流程。命令在同一个 WSL2 Ubuntu 终端中按顺序执行；交互式输入命令等当前值输入完成后，再执行下一段。

选择 Docker 套接字（使用默认路径 `unix:///var/run/docker.sock` 时这一步可省略 export）：

```bash
export DOCKER_HOST="unix:///var/run/docker.sock"
```

配置 Linux/WSL2 凭据后端并检查：

```bash
noca credentials configure --backend secret-service
noca credentials doctor
```

凭据检查有报错时，先按官方[凭据存储文档](https://github.com/NVIDIA/NOCA/blob/main/docs/credential-storage.md)解决，例如 Secret Service 集合未解锁，或无图形界面主机改用 systemd 后端；检查通过后再继续注册目标。

启动 gateway（首次启动会自动下载 OpenShell）并查看状态：

```bash
noca gateway start
noca gateway status
```

官方文档给出的正常状态是 gateway 显示 `connected`。

配置模型端点。先在隐藏输入提示下粘贴 API Key，再输入两个模型 ID；输入内容不回显：

```bash
read -r -s -p 'NVIDIA API key: ' NVIDIA_API_KEY
export NVIDIA_API_KEY
read -r -p 'Planning model ID: ' PLANNING_MODEL
read -r -p 'Vision-capable general model ID: ' GENERAL_MODEL
```

创建名为 `docs-nvidia` 的 provider 和 `noca/planning`、`noca/general` 两条路由，然后启动 router：

```bash
noca router provider create --name docs-nvidia --type nvidia \
  --base-url https://integrate.api.nvidia.com --from-existing
noca router route add --alias noca/planning --provider docs-nvidia \
  --model "$PLANNING_MODEL" --timeout 600
noca router route add --alias noca/general --provider docs-nvidia \
  --model "$GENERAL_MODEL" --timeout 600
noca router start
```

官方文档中，`noca router status` 应显示 `Status: running (PID …)`，`noca router route list` 应列出 `noca/planning` 与 `noca/general` 两条路由以及你输入的模型 ID。router 从启动它的终端读取 Key；不要把 Key 写进命令行参数、脚本或截图。

## 注册目标桌面并创建沙箱

WSL2 路径用 `vm add` 注册已有的 Ubuntu 桌面，而不是 `noca vm create`；后者用于 macOS/Linux 上由 Multipass 管理的目标。

```bash
noca vm add --service-tag "$NOCA_TAG"
```

按提示选择 `byovm`，输入一个未使用的目标名称，并提供目标桌面的 SSH 地址、端口、用户名和密码；使用拥有该图形会话的账户。注册过程会把控制器部署到目标桌面，不需要 Multipass，也不会安装桌面环境或 VNC。完成后列出目标并记录名称：

```bash
noca vm list
read -r -p 'Target name from vm list: ' TARGET_VM
```

官方 Quickstart 给出的目标连通性检查为：

```bash
noca vm test "$TARGET_VM"
noca vm services status "$TARGET_VM"
```

前者应通过 SSH 连通检查，后者应显示 computer、browser、terminal 三个服务就绪。WSL2 目标不会打印 “View desktop” 链接，也不创建 noVNC 隧道；需要通过目标机的物理显示器或已有远程桌面连接观察其 X11 会话。

然后创建并链接 agent 沙箱。公共镜像无需 `docker login`；如果镜像或签名为私有，需按官方 Quickstart 创建带 `read:packages` 权限的 GitHub PAT、完成 SSO 授权后再登录 `ghcr.io`：

```bash
noca sandbox create --name docs-native --base-tag "$NOCA_TAG" --pull-policy always
noca sandbox link docs-native "$TARGET_VM"
noca sandbox info docs-native
noca router probe docs-native
```

官方文档中，`noca sandbox info docs-native` 应把目标列为已链接的 VM，`noca router probe docs-native` 应返回沙箱到 router 的连通成功；probe 不调用模型提供方。

## 运行第一个低风险任务

官方 Quickstart 的第一个任务只让代理观察并描述当前桌面，不修改文件或应用。使用一个未用过的任务 ID：

```bash
noca task start docs-native --task-id docs-screenshot-1 \
  --query 'Take a screenshot of the current desktop and describe what is visible. Do not interact with applications or change files on the target.'
```

命令返回只表示任务已开始，不代表任务完成。用以下命令查看状态和执行事件：

```bash
noca task status docs-native --task-id docs-screenshot-1
noca task events docs-native --task-id docs-screenshot-1 --limit 100
```

如果任务停下来请求输入或审批，先列出待处理请求：

```bash
noca task feedback list docs-native --task-id docs-screenshot-1
```

批准某个操作时，按提示输入请求 ID 并发送 `approve`；回答代理的提问则改用 `--message` 传入答复：

```bash
read -r -p 'Approval request ID: ' REQUEST_ID
noca task respond docs-native --task-id docs-screenshot-1 \
  --request-id "$REQUEST_ID" --decision approve
```

处理完审批或提问后恢复同一任务；恢复时不要再加 `--query`：

```bash
noca task start docs-native --task-id docs-screenshot-1
```

任务结束后读取结果与事件记录：

```bash
noca task result docs-native --task-id docs-screenshot-1
noca task events docs-native --task-id docs-screenshot-1 --limit 100
```

之后可从官方 [examples/demos](https://github.com/NVIDIA/NOCA/blob/main/examples/demos/README.md) 选择低风险示例，例如官方 README 给出的照片调色任务；每个示例附带任务提示、输入文件、环境要求和结果检查方式。不要选择涉及真实账号、支付或隐私数据的任务。

## 验证结果与官方口径

以下判定标准来自官方 Quickstart，是你逐项核对的依据，不是本文的实机运行结果：

- `noca task status` 的 CLI 状态应为 `completed`（原生 agent 侧报告 `succeeded`）；仅看到任务启动确认或 `noca router probe` 成功，不能说明任务已经完成。
- `noca task result` 返回的桌面描述，应与你在目标显示器或远程桌面窗口中看到的画面一致。
- `noca task events` 中应能找到截图观察或保存的产物引用，以及模型调用、工具动作和审批记录；把观察记录与最终回答对照查看。
- 官方同时说明：任务完成记录本身不是安全评估；审批保持开启、事件可追溯，并不等于代理行为已被证明安全。

环境侧检查命令与预期输出（`ps -p 1 -o comm=`、`docker info`、`cosign version`、`noca version`、`noca gateway status`、`noca router status`、`noca vm test`、`noca vm services status`、`noca sandbox info`、`noca router probe`）已分别列在前置条件、安装和注册步骤中；任一项不通过时，先按官方文档的诊断与恢复说明处理，不要继续跑任务。

**官方口径与本文实测的区别**：官方 README 公布了 OSWorld 2.1 等 benchmark、任务录屏和多 VM 并行演示，这些是 NVIDIA 官方数据与官方记录，本次写作没有复现，也没有本机启动速度、内存或显存占用、任务耗时、模型 token/s、成功率或费用数字；Quickstart 与 demo 截图也待目标环境补齐后补充。本文唯一的版本与日期口径是 v0.0.2（2026-12-23）和 2026-12-24 核对日。

## 审批、录屏与隐私风险

- **审批与介入**：Quickstart 中工具审批保持开启；代理遇到需要确认的动作会暂停，可用 `noca task feedback list` 查看、`noca task respond --decision approve` 批准或用 `--message` 回答提问，再恢复任务。审批是人工检查点，不代表所有动作都安全。
- **截图与数据出网**：目标桌面的截图会发送给所配置的模型提供方；不要在目标机登录真实邮箱、银行、支付或公司账号，使用一次性测试数据，并先阅读模型提供方的数据与保留政策。
- **录屏与动作记录**：NOCA 会保存任务事件、操作截图和录屏类记录用于回放与审计；这些记录可能包含目标桌面上的敏感信息，应按测试数据管理，不要在未脱敏时公开分享。
- **隔离与凭据**：agent 在 OpenShell 沙箱内运行，CLI router 不把模型提供方凭据放进沙箱；目标机与宿主之间禁用不必要的共享目录，并准备恢复快照。但 NOCA 仍是实验性研究工具，即使有沙箱和审批，也不应操作生产环境或真实支付。
- **费用**：模型 API 按用量计费，planner 与 general 两次路由都会产生请求；先在提供方设置预算与额度上限，Key 只通过隐藏输入或 Secret Service 后端保存，不写进脚本、命令行参数、截图或日志。

## 常见限制与故障

- **只有 Windows 本机、没有独立目标桌面**：官方 WSL2 路径要求一台已存在、SSH 可达的 Ubuntu 桌面，不会在 WSL2 内用 Multipass 创建 VM，也不安装桌面或 VNC；需要先准备 Hyper-V/VMware 虚拟机或另一台 Ubuntu 机器，或改用 Linux 主机加 Multipass 的路径。
- **WSL2 版本或 systemd 不符**：在 PowerShell 用 `wsl --list --verbose` 确认 VERSION 为 `2`；在 Ubuntu 内确认 `ps -p 1 -o comm=` 为 `systemd`，且 `systemctl --user status` 不返回连接总线错误。
- **Docker 套接字或权限问题**：gateway 只接受绝对 `unix://` Docker 端点（默认 `unix:///var/run/docker.sock`），不接受 TCP/SSH 端点；确认当前用户可访问套接字，`docker info` 与 `docker ps` 成功，并在 gateway、router 和沙箱命令间保持同一个 `DOCKER_HOST`。
- **凭据后端不可用**：WSL2 使用 Linux Secret Service，不是 Windows 凭据管理器；确认 Secret Service 集合已解锁，或在无图形界面主机改用 systemd 后端，并通过 `noca credentials doctor` 后再注册目标。
- **目标连不上**：检查 SSH 地址、端口、账号密码、目标活动 X11 会话和 sudo 权限，以及端口 8000、8001、8002 从 WSL2 主机和 agent 沙箱两侧都可达；注册过程不会安装桌面或 VNC。
- **模型调用失败**：确认 planner 与 general 模型都支持 Chat Completions 和强制工具调用，general 模型能接收截图；核对路由 alias、模型 ID、端点 `https://integrate.api.nvidia.com` 与 API Key，账户有额度且未触发限流。
- **镜像或签名拉取失败**：公共镜像默认匿名拉取，并在创建沙箱时校验签名；若环境要求私有镜像或签名仓库，按官方 Quickstart 配置带 `read:packages` 权限的 GitHub PAT、完成 SSO 授权并登录 `ghcr.io`；不要用 `--skip-image-verification` 绕过校验。
- **费用与隐私**：截图会出网到模型提供方，API 按用量计费；先用低风险、只读的观察任务验证流程，避开真实账号与支付。

## 清理与回退

官方 Quickstart 的可选清理步骤会删除本次创建的沙箱和目标；删除前先保存需要保留的结果与产物：

```bash
noca sandbox destroy docs-native
noca vm destroy "$TARGET_VM"
```

对于通过 `vm add`（byovm）注册的 WSL2 外部目标，`noca vm destroy` 只移除 NOCA 对该目标的注册，不会删除外部 Ubuntu 机器本身；官方说明这些清理命令不会关闭共享的 gateway 与 router。目标虚拟机可用事先准备的恢复快照回滚，或直接停用、删除独立目标机；API Key 可在 NVIDIA API catalog 控制台吊销，并从 Secret Service 中移除对应凭据。CLI、gateway 与 router 的完整卸载步骤以官方 [CLI Reference](https://docs.nvidia.com/noca/latest/docs/docs/cli-reference.md) 和 Quickstart 为准；本文不提供未经当前版本文档确认的卸载命令。

## 待完整环境实测

本文未完成端到端实机验证，当前缺三项：可用的 WSL2/systemd 与 Linux Docker（含 cosign、Secret Service）环境、一台独立且 SSH 可达的 Ubuntu 桌面目标（活动 X11 会话、sudo、端口 8000/8001/8002 可达），以及模型 API Key 与路由配置。补齐前，CLI/gateway/沙箱的实际安装与 connected 状态、目标注册、Quickstart 观察任务和 `examples/demos` 的耗时、步数、人工审批次数、成败、token 与费用都没有本文自己的结果，截图也待补；文中命令预期、状态判断、benchmark 与多 VM 演示均为官方文档或官方数据口径，不代表已在本机复现。补齐 Docker、独立 Ubuntu 桌面和 API 配置后，再按官方 Quickstart 逐项实测并记录。
