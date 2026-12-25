---
title: "用一个文件离线运行本地 LLM：llamafile 在 Windows 上的下载、启动与限制"
date: 2026-12-25T13:00:00+08:00
summary: "llamafile 把推理运行时、模型权重和默认参数打包成一个可执行文件，目标是免安装试用本地 LLM。本文整理 v0.10.7 的下载选择、最短启动、本地对话与接口，以及 4GB、内存和 GPU 限制；本次未实机验证。"
tags:
  - LLM
  - 本地推理
  - llamafile
  - Windows
  - 工具
cover: "/images/llamafile-single-file-local-llm/cover.svg"
---

llamafile 是 mozilla-ai 维护的开源本地 LLM 项目，目标是让你用一个文件分发和运行大模型：把 [llama.cpp](https://github.com/ggml-org/llama.cpp) 运行时、可选的模型权重和默认参数打包进一个可执行文件，不用安装，在本机就能离线对话。它适合想试用开源模型、做离线演示，或把本地模型接进已有客户端的人。

**本次未实机验证。** 以下功能、命令和数字来自 v0.10.7 的官方 README、Quickstart、支持与 API 文档；标为官方参考值的数字也不是本文测试结果。

![llamafile 从选择文件到本地运行的流程示意图](/images/llamafile-single-file-local-llm/flow.svg)

## 下载预打包模型或独立运行时

本次核对时，最新正式版是 v0.10.7，官方 Release 标注 2026-12-04 发布。下载前可先到 [Releases](https://github.com/mozilla-ai/llamafile/releases) 看有没有新版。

- **想最少步骤试用**：从 Hugging Face 的 [mozilla-ai/llamafile_0.10](https://huggingface.co/mozilla-ai/llamafile_0.10) 下载预打包的 `.llamafile`。它已含运行时、权重和默认参数，不需要另找 GGUF。官方选作最小示例的是 [Qwen3.5-0.8B-Q8_0.llamafile](https://huggingface.co/mozilla-ai/llamafile_0.10/resolve/main/Qwen3.5-0.8B-Q8_0.llamafile)，文件 1,230,789,557 字节。
- **想加载自己的模型，或模型太大**：到 Releases 下载独立的 [llamafile-0.10.7](https://github.com/mozilla-ai/llamafile/releases/download/0.10.7/llamafile-0.10.7)，它不含权重，要用 `-m` 指向一份外部 GGUF。

独立运行时分为完整版 `llamafile-0.10.7` 和 `llamafile-0.10.7-thin`：两者可执行代码相同，完整版附带 CUDA、Vulkan 的预构建 GPU 库，文件更大；thin 不带这些库，只用 CPU 也能运行，想用 GPU 要自行准备匹配的后端库。官方建议想用 GPU 就选完整版，只有确定只用 CPU 且想要最小文件、用 Apple Silicon 或已备好 GPU 库时才选 thin。

Windows 能直接运行的只有小于 4GB 的可执行文件。本次从 Hugging Face 文件元数据核对的低于 4GB 候选有：

| 预打包模型 | 量化 | 官方文件字节数 |
| --- | --- | ---: |
| [Qwen3.5 0.8B](https://huggingface.co/Qwen/Qwen3.5-0.8B) | Q8_0 | 1,230,789,557 |
| [Qwen3.5 2B](https://huggingface.co/Qwen/Qwen3.5-2B) | Q8_0 | 2,895,010,737 |
| [Ministral 3 3B Instruct 2512](https://huggingface.co/mistralai/Ministral-3-3B-Instruct-2512) | Q4_K_M | 3,200,146,298 |

它们来自官方预打包页。Qwen3.5 9B Q5_K_S 的文件元数据是 7,494,523,814 字节，已超过上限，应改走外部 GGUF 或 WSL；`Qwen3.5-4B-Q5_K_S` 官方表标 4.1GB、元数据为 3,912,129,461 字节，贴近边界，不列为稳妥选择。

## 最短上手步骤

llamafile 没有安装程序，是便携可执行文件。预打包路线只需：

1. 把下载的文件放在自选目录。Windows 运行它必须有 `.exe` 后缀；以最小示例为例，重命名为 `Qwen3.5-0.8B-Q8_0.llamafile.exe`，也可以在下载时直接另存为带 `.exe` 的名字。
2. 在 PowerShell 中进入该目录并运行：

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe
```

3. 首次启动会加载模型，耗时取决于文件大小和机器。默认进入组合模式：终端出现聊天界面，同时在本机启动 Web UI；可直接输入问题，`/help` 查看命令，`/upload` 加图片路径可上传图片。
4. 也可以用浏览器打开 <http://localhost:8080/> 对话，结束时在终端按 `Ctrl+C`。

系统条件是 Windows 10 及以上、仅 AMD64；处理器必须支持 AVX，否则程序会报错并拒绝运行。官方排障还提到，如果进程刚启动就被结束，可检查是否装有 CrowdStrike 并申请放行。

用独立运行时加载外部 GGUF 时，把 `llamafile-0.10.7` 重命名为 `llamafile.exe`，与模型放在同一目录：

```powershell
.\llamafile.exe -m .\模型文件名.gguf
```

换成任何兼容的 GGUF 都可以。多模态模型通常还要用 `--mmproj` 提供配套投影权重，具体取决于模型。官方 Quickstart 演示用的 gpt-oss-20b Q5_K_S 超过 12GB，只用于说明格式，不代表 16GB 内存的机器适合运行它。

## 日常能用它做什么

默认组合模式之外，还有三种显式模式，把命令开头的文件名换成自己的预打包文件即可：

- **只在终端聊天**：加 `--chat`，例如 `.\Qwen3.5-0.8B-Q8_0.llamafile.exe --chat`，不启动 HTTP 服务。
- **单次生成**：加 `--cli -p "提示词"`，按提示词生成一次，不进入交互会话。
- **当本地模型服务用**：加 `--server`，例如 `.\Qwen3.5-0.8B-Q8_0.llamafile.exe --server --host 127.0.0.1 --port 8080`。它在 `http://127.0.0.1:8080` 提供 HTTP 服务：`/v1` 下是 OpenAI 兼容接口，`/v1/messages` 是 Anthropic Messages 兼容接口，另有 llama.cpp 原生端点。`--host`、`--port` 可改监听地址和端口；用外部 GGUF 时，在文件名后、模式参数前加 `-m .\模型文件名.gguf`。

服务默认只监听本机，官方建议保持这个做法；确实要让其他机器访问时，再用 `--api-key` 或 `--api-key-file` 启用认证。某个模式支持哪些选项，以该可执行文件打印的 `--help` 为准。

## 必要限制

**Windows 的 4GB 上限。** Windows 只能运行小于 4GB 的可执行文件，超过这个大小的 llamafile 不能直接运行。这是可执行文件的体积上限，不是模型能力上限，也不是内存限制。超过 4GB 的预打包模型应改用独立运行时加载外部 GGUF；官方还提到 WSL 也能在 Windows 机器上运行大于 4GB 的文件，本文不展开配置。

**内存和磁盘。** 单文件只改变分发和启动方式，不减少模型对内存的需求。磁盘上要放得下预打包文件，或独立运行时加 GGUF 两份文件；运行时要有足够可用内存容纳权重、上下文所需的 KV 缓存和工作内存。文件大小不等于进程内存占用，官方没有给出这些预打包模型的最低内存数值。上下文长度由 `-c` 或 `--ctx-size` 设置，默认 `0` 表示使用模型默认值，应设得足够大但仍能放进内存。

**GPU 与速度。** GPU 后端不可用时，llamafile 会静默回退到 CPU，所以能回答不代表已经用上 GPU。想只用 CPU，可加 `--gpu disable`。Intel 核显没有专用后端，完整版附带的 Vulkan 库提供了一条可尝试的路径：`--gpu vulkan -ngl 999`。官方把 Vulkan 标为可用于包括 Intel 在内的显卡，但明确说 0.10.* 尚未在所有 GPU 和平台测试，AMD 与 Windows 尤其只是尽力支持；官方没有 Iris Xe 具体型号的验证或速度数据，启动日志显示 Vulkan 已加载也只说明该后端被选中，快不快仍要自己用同一提示词实测。

官方资料里唯一的生成速度参考是：Qwen3.5 0.8B Q8 在没有 GPU 的 Raspberry Pi 5 上约 8 tokens/sec。这是项目方用于说明“无 GPU 也能跑”的参考数字，不是本文实测，不能直接当作普通 x86 机器或 Iris Xe 的成绩。

**来源与内置工具。** 官方安全文档说明，llamafile 的自沙箱在 Windows 上不提供保护，GPU 模式和默认组合模式也会跳过；只有支持沙箱的平台上的纯 CPU `--server` 才会启用，来源不可信的文件应放进虚拟机等外部隔离环境。服务器还继承了默认关闭的实验性内置工具，用 `--server --tools all` 或工具名列表才会启用；有的工具可以读写本地文件或执行 shell 命令，并继承 llamafile 进程的系统权限。官方提醒只启用需要的工具，不要在不可信网络暴露启用工具的服务器。

