---
title: "第一次用 NVIDIA NOCA，先让 AI 说说它看见了什么"
date: 2026-12-24T22:00:00+08:00
summary: "Windows 上的 WSL2 只负责发命令。准备一个独立的 Ubuntu 桌面，用一行没写进提示词的文字，检查代理到底在看哪块屏幕。"
tags:
  - AI
  - NOCA
  - Agent
  - 电脑操作代理
  - NVIDIA
recommend: 40
cover: /images/nvidia-noca-computer-use-agent/cover.svg
---

在 Ubuntu 测试桌面上打开记事本，写一句“周三两点去看样片”。别把这句话告诉 AI，只问它屏幕上有什么。

我建议把这件小事当作 NVIDIA NOCA 的第一个任务。它能帮你回答两个问题：**代理看到的是不是你准备的那台电脑？让它只看不动，它有没有照做？**

## 只有 Windows 和 WSL2，还差一个桌面

NOCA 是 NVIDIA 开源的电脑操作代理。按官方 Windows 方案，WSL2 负责发命令，代理在 OpenShell 沙箱里运行，真正被操作的是另一个 Ubuntu 桌面。它可以是本机的虚拟机，但不能直接拿眼前的 Windows 桌面代替。

![NOCA 操作端、模型 API、沙箱、目标桌面与审批审计的关系](/images/nvidia-noca-computer-use-agent/architecture.svg)

即使只让它看一眼，截图也会发给模型提供方。先退出真实账号、关掉通知和共享目录，给测试机留一份快照。屏幕上的内容不能外发，就别做这次实验。

下面按[项目说明](https://github.com/NVIDIA/NOCA)和[官方 Quickstart](https://nvidia-noca.docs.buildwithfern.com/noca/docs/quickstart)整理，未在本机实测。

## 先备齐三样东西

- **目标机**：Ubuntu 桌面保持 X11 会话，能通过 SSH 用该会话的账户登录，允许密码认证并有 sudo 权限。WSL2 和沙箱都要能在内网访问它的 8000、8001、8002 端口。
- **控制端**：WSL2 Ubuntu，启用 systemd，备好 Linux Docker、Cosign、`lsof`、`curl`、`tar`、`sha256sum` 和已解锁的 Secret Service。
- **模型**：在 [NVIDIA API catalog](https://build.nvidia.com) 准备密钥和模型 ID。两条路由都要支持 Chat Completions 和强制工具调用，`general` 还要能看图。一个模型满足全部要求就能兼任，先设好费用上限。

## 在 WSL2 安装 NOCA

在 PowerShell 用 `wsl --list --verbose` 确认 Ubuntu 是第 2 版 WSL。以下都在同一个 Ubuntu Bash 终端执行。

```bash
export DOCKER_HOST="unix:///var/run/docker.sock"
ps -p 1 -o comm=
docker info
cosign version
```

确认第一项输出 `systemd`、Docker 服务端为 Linux、Cosign 有版本号。如果套接字不在默认位置，改成实际路径。

[发布页](https://github.com/NVIDIA/NOCA/releases)已有 [v0.0.2](https://github.com/NVIDIA/NOCA/releases/tag/v0.0.2)，下面沿用官方示例 `v0.0.1`。先核对安装脚本，再执行。CLI、控制器和沙箱镜像要用同一版本。

```bash
NOCA_TAG=v0.0.1
curl -fsSL "https://github.com/NVIDIA/NOCA/releases/download/$NOCA_TAG/install.sh" | NOCA_INSTALL_VERSION="$NOCA_TAG" sh
export PATH="$HOME/.local/bin:$PATH"
noca version
```

```bash
noca credentials configure --backend secret-service
noca credentials doctor
```

凭据检查不通过就先处理 [Linux 凭据后端](https://github.com/NVIDIA/NOCA/blob/main/docs/credential-storage.md)。这里不用 Windows 凭据管理器。检查通过再启动网关，首次会下载 OpenShell。

```bash
noca gateway start
noca gateway status
```

## 网关显示 connected 后接入模型

逐段执行，按提示输入密钥和两个模型 ID。密钥不回显，不要写进脚本或截图。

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

首次创建路由：

```bash
noca router provider create --name docs-nvidia --type nvidia --base-url https://integrate.api.nvidia.com --from-existing
noca router route add --alias noca/planning --provider docs-nvidia --model "$PLANNING_MODEL" --timeout 600
noca router route add --alias noca/general --provider docs-nvidia --model "$GENERAL_MODEL" --timeout 600
noca router start
noca router status
noca router route list
```

确认状态是 `running`，列表中的 `noca/planning` 和 `noca/general` 对应刚才输入的模型。

## 把沙箱连到测试桌面

运行 `noca vm add --service-tag "$NOCA_TAG"`，选择 `byovm`，按提示输入名称和 SSH 登录信息。这一步会安装控制器，不会帮你装桌面。用 `noca vm list` 查看刚注册的名称。

```bash
read -r -p 'Target name from vm list: ' TARGET_VM
```

```bash
noca vm test "$TARGET_VM"
noca vm services status "$TARGET_VM"
```

等 SSH 检查通过，`computer`、`browser`、`terminal` 三项都就绪，再创建沙箱。如果提示立即关联，先跳过，下一行会手动关联。

```bash
noca sandbox create --name docs-native --base-tag "$NOCA_TAG" --pull-policy always
noca sandbox link docs-native "$TARGET_VM"
noca sandbox info docs-native
noca router probe docs-native
```

`info` 应列出目标机。`probe` 只检查沙箱能否连到路由，不调用模型。现在才轮到那行测试文字。

## 对照屏幕和操作记录

确认测试文字还在屏幕上。用一个没用过的任务 ID，要求代理只截图、描述桌面，不操作应用或修改文件。

```bash
noca task start docs-native --task-id docs-screenshot-1 --query 'Take a screenshot of the current desktop and describe what is visible. Do not interact with applications or change files on the target.'
```

```bash
noca task status docs-native --task-id docs-screenshot-1
noca task events docs-native --task-id docs-screenshot-1 --limit 100
```

`start` 成功只表示任务已受理。如果在等审批，用 `noca task feedback list docs-native --task-id docs-screenshot-1` 看它要做什么。只读任务不需要写文件、装软件或登录账号，遇到这些请求别批准。

需要回复或继续任务时，按[官方审批步骤](https://nvidia-noca.docs.buildwithfern.com/noca/docs/quickstart#run-a-simple-experiment)使用原来的任务 ID，不要再加 `--query`。状态变成 `completed` 再读结果：

```bash
noca task result docs-native --task-id docs-screenshot-1
noca task events docs-native --task-id docs-screenshot-1 --limit 100
```

回答里能认出记事本和那行字，才有把握说桌面接对了。再看事件记录，确认代理没有做截图以外的多余操作。两项都通过，再拿照片副本试试[官方调色示例](https://github.com/NVIDIA/NOCA/blob/main/examples/demos/README.md)。
