---
title: "在 Windows 的 WSL2 中配置 NVIDIA NOCA，让 AI 操作独立的 Ubuntu 桌面"
date: 2026-12-24T22:00:00+08:00
summary: "用 WSL2 安装 NOCA、连接模型和 Ubuntu 测试机。先让代理读取屏幕上的一行文字，再对照任务结果和事件记录，检查它看到了哪个桌面、做了哪些操作。"
tags:
  - AI
  - NOCA
  - Agent
  - 电脑操作代理
  - NVIDIA
recommend: 40
cover: /images/nvidia-noca-computer-use-agent/cover.svg
---

[NVIDIA NOCA](https://github.com/NVIDIA/NOCA) 是开源的电脑操作代理。你用自然语言交代任务，模型根据屏幕画面和工具返回的结果决定下一步，代理再调用工具操作桌面、浏览器或终端。例如，给一张照片调色需要打开图片、调整颜色、查看效果，这些都可以交给代理在装有相应软件的电脑上尝试。

按[官方 Quickstart](https://nvidia-noca.docs.buildwithfern.com/noca/docs/quickstart)的 Windows 方案，你在 WSL2 里下达任务、处理审批和查看记录。代理进程在 OpenShell 沙箱里运行，真正打开图片、改动文件的是另一台 Ubuntu 桌面系统。它可以是同一台电脑上的虚拟机，但不能直接用眼前的 Windows 桌面代替。以下按官方文档整理，未在本机实测。

![NOCA 操作端、模型 API、沙箱、目标桌面与审批审计的关系](/images/nvidia-noca-computer-use-agent/architecture.svg)

## 准备能对外发送截图的测试桌面

沙箱把代理进程与控制端隔开，代理在目标机上做的改动仍会生效。即使只问一句“屏幕上有什么”，截图也会发给模型提供方。屏幕内容不能外发，就不要用下面的云端模型方案。

建议用独立虚拟机，退出真实账号，关掉通知和共享目录，留一份安装控制器前的快照。再检查两边的运行条件：

- **目标机**：Ubuntu 桌面保持 X11 会话。能通过 SSH 用该桌面会话的账户登录，允许密码认证，账户有 sudo 权限。WSL2 和沙箱都要能从内网访问目标机的 8000、8001、8002 端口。
- **控制端**：WSL2 Ubuntu，启用 systemd，备好 Linux Docker、Cosign、`lsof`、`curl`、`tar`、`sha256sum` 和已解锁的 Secret Service。

在 [NVIDIA API catalog](https://build.nvidia.com) 准备 API 密钥和模型 ID，设好费用上限。NOCA 用 `planning` 路由安排任务，用 `general` 路由处理包括截图在内的输入。两条路由的模型都要支持 Chat Completions 和强制工具调用，`general` 还要能看图。一个模型满足全部条件，就可以在两处填同一个 ID。

## 在 WSL2 安装命令行工具并启动网关

在 PowerShell 运行 `wsl --list --verbose`，确认 Ubuntu 的 WSL 版本是 2。接下来都在同一个 WSL2 Ubuntu Bash 终端中执行，以便沿用版本号、模型 ID 和目标机名称等变量。Docker 套接字不在默认位置时，先改第一行。

```bash
export DOCKER_HOST="unix:///var/run/docker.sock"
ps -p 1 -o comm=
docker info
cosign version
```

`ps` 应输出 `systemd`，`docker info` 的服务端应为 Linux，Cosign 应能显示版本号。

[发布页](https://github.com/NVIDIA/NOCA/releases)已有 [v0.0.2](https://github.com/NVIDIA/NOCA/releases/tag/v0.0.2)，下面沿用官方示例 `v0.0.1`。后面安装目标机控制器和创建沙箱也会用到 `NOCA_TAG`，三者要用同一版本。第二行会把下载的脚本直接交给 `sh` 执行，先到对应版本的发布页核对 `install.sh` 的内容。

```bash
NOCA_TAG=v0.0.1
curl -fsSL "https://github.com/NVIDIA/NOCA/releases/download/$NOCA_TAG/install.sh" | NOCA_INSTALL_VERSION="$NOCA_TAG" sh
export PATH="$HOME/.local/bin:$PATH"
noca version
```

确认 `noca version` 显示所选版本后，配置凭据存储。这里用 WSL2 里的 Linux Secret Service，不用 Windows 凭据管理器。

```bash
noca credentials configure --backend secret-service
noca credentials doctor
```

如果 `doctor` 报错，按 [Linux 凭据后端说明](https://github.com/NVIDIA/NOCA/blob/main/docs/credential-storage.md)处理。检查通过再启动网关，首次启动会下载 OpenShell。

```bash
noca gateway start
noca gateway status
```

## 配置规划和看图用的模型路由

等网关状态显示 `connected`，逐段执行下面三段命令，按提示分别输入密钥、规划模型 ID 和能看图的模型 ID。输入密钥时终端不回显，不要把密钥写进脚本或截图。

```bash
read -r -s -p 'NVIDIA API key: ' NVIDIA_API_KEY
```

```bash
export NVIDIA_API_KEY
read -r -p 'Planning model ID: ' PLANNING_MODEL
```

```bash
read -r -p 'Vision-capable general model ID: ' GENERAL_MODEL
```

首次配置时，先把 NVIDIA 接口登记为 `docs-nvidia`，再让两个路由别名分别指向刚才选的模型：

```bash
noca router provider create --name docs-nvidia --type nvidia --base-url https://integrate.api.nvidia.com --from-existing
noca router route add --alias noca/planning --provider docs-nvidia --model "$PLANNING_MODEL" --timeout 600
noca router route add --alias noca/general --provider docs-nvidia --model "$GENERAL_MODEL" --timeout 600
noca router start
noca router status
noca router route list
```

检查路由服务状态是否为 `running`，再看列表中 `noca/planning` 和 `noca/general` 各自指向哪个模型。路由服务能启动，还不能证明 `general` 选的模型能读图。

## 注册 Ubuntu 桌面并关联沙箱

运行 `noca vm add --service-tag "$NOCA_TAG"`，选择 `byovm`，按提示填目标机名称和 SSH 登录信息。这一步会在已有的 Ubuntu 桌面上安装控制器，不会替你创建虚拟机或安装桌面。运行 `noca vm list`，用列表里的名称回答下一条命令的提示。

```bash
read -r -p 'Target name from vm list: ' TARGET_VM
```

```bash
noca vm test "$TARGET_VM"
noca vm services status "$TARGET_VM"
```

除了 SSH 检查通过，还要等 `computer`、`browser`、`terminal` 三项服务都就绪，再创建名为 `docs-native` 的沙箱。如果提示立即关联目标机，先跳过，第二行会手动关联。

```bash
noca sandbox create --name docs-native --base-tag "$NOCA_TAG" --pull-policy always
noca sandbox link docs-native "$TARGET_VM"
noca sandbox info docs-native
noca router probe docs-native
```

`info` 里应该列出刚才的目标机。`probe` 只检查沙箱能否连到路由，不调用模型。

## 用一行没写进提示词的文字验证连接

在目标机上打开文本编辑器，写下“周三两点去看样片”，让窗口留在前台。也可以临时换一句无关隐私的话。**把文字留在屏幕上，不要写进任务描述。** 这样回答里如果出现了这行字，就能和你眼前的桌面对照。

下面只要求截图和描述，不允许操作应用或改文件。用一个没用过的任务 ID；如果改了 `docs-screenshot-1`，后续查询也用新 ID。

```bash
noca task start docs-native --task-id docs-screenshot-1 --query 'Take a screenshot of the current desktop and describe what is visible. Do not interact with applications or change files on the target.'
```

`start` 成功只表示任务已受理，继续查看任务状态和事件：

```bash
noca task status docs-native --task-id docs-screenshot-1
noca task events docs-native --task-id docs-screenshot-1 --limit 100
```

若任务在等审批，用 `noca task feedback list docs-native --task-id docs-screenshot-1` 查看请求。这里的只读要求写在提示词里，不能代替权限控制。读取屏幕用不着写文件、安装软件或登录账号，遇到这些请求不要批准。

需要回复或继续任务时，按[官方审批步骤](https://nvidia-noca.docs.buildwithfern.com/noca/docs/quickstart#run-a-simple-experiment)使用原来的任务 ID，不要再加 `--query`。等状态变成 `completed` 后读取结果和事件：

```bash
noca task result docs-native --task-id docs-screenshot-1
noca task events docs-native --task-id docs-screenshot-1 --limit 100
```

先看回答。只说“有个文本编辑器”还不足以确认连对了桌面。若认不出那行字，回到目标机检查窗口是否可见，再对照沙箱关联的目标机和 `general` 模型的读图能力。

再看事件。即使文字答对了，也要检查代理有没有做截图以外的操作。若出现意外改动，先停止后续实验，检查目标机，必要时从快照恢复。如果用的是安装控制器之前的快照，下次使用还得重新安装并检查控制器。恢复虚拟机也无法收回已发给模型提供方的截图。

文字和操作记录都符合预期，再拿一张照片的副本试[官方调色示例](https://github.com/NVIDIA/NOCA/blob/main/examples/demos/README.md)，把原图留在测试机之外。
