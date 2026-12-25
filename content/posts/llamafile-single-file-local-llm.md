---
title: "用一个文件离线运行本地 LLM：llamafile v0.10.7 在 Windows 上的下载校验、启动与限制"
date: 2026-12-25T13:00:00+08:00
summary: "llamafile 把 llama.cpp 运行时、模型权重和默认参数打包为单个可执行文件，目标是让本地 LLM 免安装运行。本文按 v0.10.7 官方资料说明完整版与 thin 的区别、Windows 上的 CPU 启动、外部 GGUF、终端对话与本地服务、4GB 限制、校验和回退；未在 Windows 实机验证，也不给出 Iris Xe 或 16GB 内存的速度结论。"
tags:
  - LLM
  - 本地推理
  - llamafile
  - Windows
  - 工具
cover: "/images/llamafile-single-file-local-llm/cover.svg"
---

读完本文，你可以在 Windows 上从官方渠道选定 llamafile 的发布文件，核对字节数与 SHA-256，加上 `.exe` 后缀直接运行未超过 Windows 可执行文件上限的预打包模型，或者用独立运行时加载外部 GGUF 权重；启动后可以在终端对话、在浏览器使用本地 Web UI，或通过兼容 OpenAI 的本地 HTTP 接口调用模型。硬件不合适时，也可以强制回到 CPU，或删除文件完成清理。

版本与日期口径：本文于 2026-12-26 核对，mozilla-ai/llamafile 仓库的最新稳定 Release 为 v0.10.7（标签 `0.10.7`），GitHub 发布于 2026-12-04T21:15:06Z。下载前请到 [Releases](https://github.com/mozilla-ai/llamafile/releases) 确认是否已有新版本。**本文基于官方 README、文档、Release API 与 Hugging Face 文件元数据整理，未在 Windows 本机下载、运行或完成实机验证**，文中命令均未在本机执行；涉及 Intel Iris Xe 核显和 16GB 内存的表现属于待实测项。

## 项目目的与适用场景

官方 README 对项目的定义是：**llamafile lets you distribute and run LLMs with a single file.** 按仓库说明，它原是 Mozilla Builders 项目，现由 Mozilla.ai 改造；GitHub 仓库把项目语言标为 C++，项目许可证为 Apache 2.0。目标是把 [llama.cpp](https://github.com/ggml-org/llama.cpp) 与 Cosmopolitan Libc 组合到一个框架中，让开放 LLM 对开发者和最终用户更容易获得：模型权重、运行时和默认参数可以打包在同一个可执行文件里，在多数操作系统和 CPU 架构上本地运行，不需要安装。

它有两种直接的取得方式：Hugging Face 上官方预打包的 `.llamafile` 已内含权重；GitHub Release 里的 `llamafile` 只有运行时，需要再用 `-m` 指向外部 GGUF 权重。也可以把已有的 GGUF 权重和默认参数用 `zipalign` 打进运行时，制作自己的单文件。本文只整理如何选择并运行官方发布的文件，不展开自建流程。0.10.0 起项目使用新的构建系统，目的是更容易跟进新版 llama.cpp；官方说明这让它支持较新的模型和功能，但可能缺少旧版中的部分功能，旧版本仍可从 Releases 获取。

![llamafile 从选择文件到本地运行的流程示意图](/images/llamafile-single-file-local-llm/flow.svg)

*图 1：预打包模型和独立运行时加载外部 GGUF 两条路线，最终都通向终端对话、本地 Web UI 或兼容 OpenAI 的本地接口。*

适用场景：不需要运行安装程序，直接在本机试用开源 LLM；需要把某份模型权重与固定运行时一起分发、离线演示；或者把本地推理作为 OpenAI、Anthropic 兼容接口接入已有客户端。需要先知道的条件是：Windows 对可执行文件有 4 GB 上限，大模型必须改走外部 GGUF 或 WSL；Intel 核显没有专用后端，只能尝试通用 Vulkan；模型文件本身要占用磁盘，运行还受可用内存约束。

## 下载与校验

先确定下载哪种文件，再检查是否碰到 Windows 的 4 GB 上限，最后核对字节数与 SHA-256。下面的文件大小、哈希与模型许可来自官方 Release API、仓库文件与 [Hugging Face 仓库](https://huggingface.co/mozilla-ai/llamafile_0.10)，不是本机下载后得到的测量结果。

### Release 中的文件

v0.10.7 的 GitHub Release 发布于 2026-12-04T21:15:06Z，非预发布版。与 LLM 直接相关的资产如下，大小取自 Release API 的 `size` 字段，单位为字节：

| Release 资产 | 大小（字节） | 官方定位 |
| --- | ---: | --- |
| `llamafile-0.10.7` | 367,091,253 | 完整版运行时，附带 CUDA、Vulkan 预构建 GPU 库 |
| `llamafile-0.10.7-thin` | 47,128,540 | 同一套可执行代码，不带预构建 GPU 库 |
| `llamafile-0.10.7.zip` | 294,400,229 | 一次打包下载整套发布程序 |
| `whisperfile-0.10.7` | 5,469,527 | 基于 whisper.cpp 的语音转文字工具 |
| `transcribefile-0.10.7` | 8,748,632 | 基于 transcribe.cpp 的语音转文字工具 |

同一 Release 还附有 `diffusionfile-0.10.7`（73,956,498 字节，Stable Diffusion 图像生成）、`agentfile-0.10.7`（22,047,322 字节，单文件 AI agent）和 `zipalign-0.10.7`（851,513 字节，向 llamafile 嵌入权重等资源的工具）。官方 Quickstart 提醒，这些是各自独立的单文件程序，并不都内置在 `llamafile` 里；只想运行 LLM 时，下载 `llamafile-0.10.7` 或一个预打包模型即可。

### 完整版还是 thin

官方 Quickstart 说明，`llamafile` 与 `llamafile-thin` 包含相同的可执行代码，区别在于是否附带预构建 GPU 后端库。`llamafile` 将 `ggml-cuda` 与 `ggml-vulkan` 作为 **x86_64 Linux（`.so`）和 Windows（`.dll`）** 库附带，使用时只需要显卡驱动提供相应的运行时 API；`llamafile-thin` 更小，只用 CPU 推理同样可以运行，要用 GPU 则需自行编译或用脚本下载匹配的后端库，Apple Silicon 可以在运行时编译。ROCm 仍是实验性功能，两个文件都不自动附带 ROCm 库；x86_64 Linux 和 Windows 以外的平台（包括 macOS 与 ARM64）不会从这两个文件获得适用的预构建 GPU 后端。

官方给出的选择规则是：除非你就是想下载最小文件并且只用 CPU、或者你用 Apple Silicon、或者已经自己准备好 GPU 库，否则选完整版 `llamafile`。

### 预打包模型与许可

预打包的 `.llamafile` 把权重和运行时放在一起，下载后不需要另找 GGUF。Hugging Face 仓库的 README 标注软件最后更新为 2026-12-04，并写明这里的一批预打包文件由 v0.10.7 构建。官方 Quickstart 选 Qwen3.5 0.8B Q8_0 作为最小示例，理由是它是官方制作的最小预打包文件，最可能在各种硬件上直接工作。下表是几个候选的官方模型许可与 Hugging Face 文件元数据给出的精确字节数：

| 模型 | 量化 | 模型许可 | 文件字节数 |
| --- | --- | --- | ---: |
| [Qwen3.5 0.8B](https://huggingface.co/Qwen/Qwen3.5-0.8B) | Q8_0 | Apache 2.0 | 1,230,789,557 |
| [Qwen3.5 2B](https://huggingface.co/Qwen/Qwen3.5-2B) | Q8_0 | Apache 2.0 | 2,895,010,737 |
| [Ministral 3 3B Instruct 2512](https://huggingface.co/mistralai/Ministral-3-3B-Instruct-2512) | Q4_K_M | Apache 2.0 | 3,200,146,298 |
| [Qwen3.5 9B](https://huggingface.co/Qwen/Qwen3.5-9B) | Q5_K_S | Apache 2.0 | 7,494,523,814 |

模型许可由官方预打包页对应行核对；项目代码是 Apache 2.0，模型权重另有各自许可，同仓库的其他模型不一定采用 Apache 2.0。官方也提示，列出预打包文件不等于 Mozilla 对特定模型、许可或数据集的推荐或背书。官方表格的 GB 数是约数，与实际字节数换算出的十进制 GB 有出入，需要精确值时以文件列表和下载结果为准。

结合 Windows 的 4 GB 可执行文件上限，上表前三个文件的字节数明确低于 4,000,000,000；Qwen3.5 9B 的 7.49 GB 已越线，不应在 Windows 上以这种单文件方式直接运行。`Qwen3.5-4B-Q5_K_S.llamafile` 的官方表格标为 4.1 GB，Hugging Face 元数据却是 3,912,129,461 字节，贴近边界，本文不把它列为可直接运行的稳妥选项。边界细节见后文。

### 下载独立运行时并命名

需要加载外部 GGUF 时，从 GitHub Release 下载独立运行时。官方 Windows 示例把它保存为 `llamafile.exe`；官方 Quickstart 的外置权重示例 URL 指向较旧的 `llamafile_0.10.1`，下面换成当前 v0.10.7 的实际资产地址：

```powershell
curl.exe -L -o .\llamafile.exe "https://github.com/mozilla-ai/llamafile/releases/download/0.10.7/llamafile-0.10.7"
```

也可以从 Releases 页面手工下载 `llamafile-0.10.7`，再重命名为 `llamafile.exe`。Windows 运行 llamafile 需要 `.exe` 后缀；官方 Quickstart 明确要求 Windows 用户在运行前给文件加上 `.exe`。

### 下载预打包模型

以官方最小示例 Qwen3.5 0.8B Q8_0 为例，在 PowerShell 中保存文件并补上 `.exe` 后缀：

```powershell
curl.exe -L -o .\Qwen3.5-0.8B-Q8_0.llamafile "https://huggingface.co/mozilla-ai/llamafile_0.10/resolve/main/Qwen3.5-0.8B-Q8_0.llamafile"
Rename-Item .\Qwen3.5-0.8B-Q8_0.llamafile .\Qwen3.5-0.8B-Q8_0.llamafile.exe
```

也可以下载时直接另存为带 `.exe` 的名字，效果相同。

### 用 SHA-256 校验文件

下载完成后在 PowerShell 中计算摘要：

```powershell
Get-FileHash .\llamafile.exe -Algorithm SHA256
Get-FileHash .\Qwen3.5-0.8B-Q8_0.llamafile.exe -Algorithm SHA256
```

把输出中的 `Hash` 与下表比对，十六进制大小写不影响结果。下表的摘要来自 GitHub Release API 的资产 `digest` 字段与 Hugging Face 的 LFS 元数据，**不是本文下载文件后计算所得**；哈希一致只能说明文件与官方发布记录一致，下载来源是否可信仍需自行判断。

| 官方文件名 | 大小（字节） | 官方记录的 SHA-256 |
| --- | ---: | --- |
| `llamafile-0.10.7` | 367,091,253 | `fc6c53ebb362257d3a87df0c20e424381b16bf0d790e4e25aa64e32adfe3e9a5` |
| `llamafile-0.10.7-thin` | 47,128,540 | `ee84f603ad131458cb4c9be6c272286660ddff0b5dde09b19c132cd0f95a1e47` |
| `Qwen3.5-0.8B-Q8_0.llamafile` | 1,230,789,557 | `dde1039b7eb3b95c8c7d39cff3d820110d6c59ab20aeaa112f06dc3a04e6216c` |

## Windows 上的安装与首次运行

llamafile 没有安装程序。官方支持文档称它在 Windows 上以原生便携可执行文件运行；把下载好的 `.exe` 放在自己选定的目录，在 PowerShell 中进入该目录即可运行。官方列出的平台条件是 Windows 10 及以上、仅 AMD64；AMD64 处理器必须支持 AVX，否则程序会打印错误并拒绝运行，AVX2、AVX512、FMA、F16C、VNNI 则按 CPU 能力在运行时条件启用。

### 启动预打包模型

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe
```

无需先运行安装或配置命令。官方文档说明，这类不带 `--cli`、`--chat`、`--server` 的运行方式默认进入组合模式：终端打开聊天界面，同时在本机启动 llama.cpp 的 Web UI。Quickstart 的步骤是：终端出现聊天界面后即可输入问题；输入 `/help` 查看可用命令，输入 `/upload` 加图片路径可以上传图片；用浏览器打开 <http://localhost:8080/> 也可以对话；结束时按 `Ctrl+C`。模型加载所需时间取决于文件大小与机器，本文没有计时。

官方故障排查提到，如果任何平台上的 llamafile 进程刚启动就被结束，先检查是否装有 CrowdStrike 并申请放行。Windows 上最常见的两个准备动作则是：文件补上 `.exe` 后缀；确认预打包文件没有超过 4 GB 上限。

### 用独立运行时加载外部 GGUF

独立运行时不含权重，用 `-m` 指定一份 GGUF。官方 Quickstart 以超过 12 GB 的 gpt-oss-20b Q5_K_S 演示这条路径，用来绕开 Windows 的 4 GB 可执行文件限制；这里照录其模型地址，仅用于说明命令格式，不代表 16GB 内存的机器适合运行它：

```powershell
curl.exe -L -o .\gpt-oss.gguf "https://huggingface.co/unsloth/gpt-oss-20b-GGUF/resolve/main/gpt-oss-20b-Q5_K_S.gguf"
.\llamafile.exe -m .\gpt-oss.gguf
```

只要模型是兼容的 GGUF 即可换成本机已有的权重；多模态模型用外部权重时通常还需要通过 `--mmproj` 提供配套的投影权重文件，具体取决于模型。官方支持文档还提到可以在 WSL 中运行 llamafile，这也让大于 4 GB 的文件能在 Windows 机器上运行；WSL 涉及单独的 APE loader、binfmt 与互操作设置，本文未展开也未实测。

## 核心使用流程

llamafile 有三类显式模式：`--server`、`--chat`、`--cli`；不加时是前文的默认组合模式。帮助信息按模式划分，`llamafile --help`、`llamafile --server --help`、`llamafile --chat --help`、`llamafile --cli --help` 覆盖的选项不同，某个模式出现的参数不保证在另一个模式可用。下面的预打包示例都使用 `.\Qwen3.5-0.8B-Q8_0.llamafile.exe`；若用独立运行时，把命令开头的文件名换成 `.\llamafile.exe -m .\模型文件名.gguf`，再接同样的模式参数。

### 只在终端对话

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe --chat
```

显式加 `--chat` 只进入终端聊天模式，不会同时启动 HTTP 服务。官方文档说明聊天模式有上下文管理、文件上传、把对话导出到输出文件等 `/` 命令，输入 `/help` 能看到完整列表。前文的无参数组合模式则同时保留终端聊天和浏览器界面；只想在浏览器里使用，可以改用后面的 `--server`。

### 单次生成提示词

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe --cli -p "Write a story about llamas"
```

`--cli` 根据 `-p` 给出的提示词做单次生成，不进入交互会话；官方文档还列出了供多模态模型使用的 `--image` 参数，模型是否接受图片取决于权重本身。把示例提示词换成任何文本均可，这整段示例未在本机执行。

### 启动本地 HTTP 服务

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe --server --host 127.0.0.1 --port 8080
```

`--server` 只启动 HTTP 服务。默认服务基址是 `http://127.0.0.1:8080`，`--host` 与 `--port` 可改监听地址和端口。服务在 `/v1` 下提供 OpenAI 兼容接口，在 `/v1/messages` 提供 Anthropic Messages 兼容接口，另有 llama.cpp 原生端点；支持字段取决于该版本捆绑的 llama.cpp。官方强烈建议保持只监听本机的默认做法；只有确实需要其他机器访问时才改绑定地址，并且应通过 `--api-key` 或 `--api-key-file` 启用认证。

### 用本地 API 发起一次对话

保持服务监听 `127.0.0.1:8080` 且未配置 API key 时，在另一个 PowerShell 窗口发出 OpenAI 风格的 Chat Completions 请求：

```powershell
$body = @{
    model    = "local-model"
    messages = @(@{ role = "user"; content = "Write a limerick about llamas." })
} | ConvertTo-Json -Depth 5

Invoke-RestMethod -Method Post `
    -Uri "http://127.0.0.1:8080/v1/chat/completions" `
    -ContentType "application/json" `
    -Body $body
```

官方 API 文档说明，`model` 字段在 OpenAI 风格请求中必填，即使只加载了一个模型，客户端通常使用 `local-model` 这类占位名，也可以用 `--alias` 固定模型名；没有配置 API key 时不需要认证头。成功响应的生成文本位于 `choices[0].message.content`。若启动服务时配置了 `--api-key`，请求需带 `Authorization: Bearer <你的密钥>` 或 `X-Api-Key: <你的密钥>` 头。官方还提示，若要把服务接到 AI agent 或 agentic 框架，可加 `--jinja` 并把上下文设得足够大但仍能放进内存。

## 验证方法

本文没有在 Windows 上运行过下面的验证，只列出官方文档提供的检查手段和应记录的结果；不要把它当成已经通过的实测清单。

### 核对文件与版本

下载后的 SHA-256 校验见上文。官方参数表把 `--version` 列为通用参数；帮助入口按模式区分：

```powershell
.\llamafile.exe --version
.\llamafile.exe --server --help
.\llamafile.exe --chat --help
```

本文未执行这些命令，因此不给出预期输出。官方命令行文档说明，当前可执行文件打印的 `--help` 才是它接受哪些参数的最终依据；上游 llama.cpp 文档跟踪的是开发版，个别选项可能与本版本不同。

### 检查本地服务是否就绪

服务启动后，在另一个 PowerShell 窗口检查：

```powershell
curl.exe -s http://127.0.0.1:8080/health
curl.exe -s http://127.0.0.1:8080/v1/models
```

官方 API 文档把 `GET /health`（别名 `/v1/health`）列为报告就绪状态的端点，把 `GET /v1/models` 列为列出模型元数据与能力的端点。若浏览器能打开 <http://localhost:8080/>，`/v1/chat/completions` 也能返回 `choices[0].message.content`，就说明下载、加载、本地服务和生成这条流程在该机器上可以正常走完。这属于读者可重复的验证步骤，本次没有任何实机观察结果。

### 确认是否真的用了 GPU

官方支持文档提醒：GPU 后端无法配置时，llamafile 会静默回退到 CPU，因此能回答不等于已经用上 GPU。它给出的检查方法是：对 NVIDIA 与 AMD 用 `-ngl 999` 请求最大卸载；用 `--gpu nvidia`、`--gpu amd` 或 `--gpu vulkan` 强制指定后端，让原本安静的回退变成明确的启动错误；查看启动日志中关于构建或加载 GPU 模块的信息，如果看不到，就说明正在用 CPU。

Intel 核显没有专用后端，可尝试的是通用 Vulkan。完整版 `llamafile` 附带 Vulkan 的 Windows DLL，官方 GPU 支持表列出以下调用方式：

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe --gpu vulkan -ngl 999
```

启动日志显示 Vulkan 模块已加载并能生成，只说明该后端在这台机器上被选中；是否比 CPU 更快、是否稳定，要实测同一提示词下的生成速度与内容。要明确排除 GPU、只走 CPU，可用文档列出的 CPU-only 取值 `--gpu disable`；不加参数时则让它在 GPU 不可用时自动回退 CPU。

### 记录速度、内存与上下文

在本次查阅的官方文档中，没有针对各预打包模型在 Windows 上的最低内存表，也没有 Iris Xe 的生成速度数据。唯一直接给出的速度参考是官方预打包页的一句说明：作为没有 GPU 也能运行的参考，Qwen3.5 0.8B Q8 在 Raspberry Pi 5 上生成约 8 tokens/sec。这是项目方给出的参考数字，不是本文实测，也不能直接当作普通 x86 机器或 Iris Xe 的成绩。

读者要补测，建议固定提示词并记录：首次加载耗时、生成阶段的 tokens/s、输出内容是否正常、Windows 任务管理器中 llamafile 进程的内存占用，以及当时的上下文长度。官方参数表列有聊天与 CLI 可用的 `--show-timings`、`--no-show-timings`；服务器可用 `--metrics` 启用 `/metrics`。上下文窗口由 `-c` 或 `--ctx-size` 设置，参数表注明 `0` 表示使用模型默认值；官方提醒上下文应足够大并且仍能放进内存。

## 限制、风险与未验证项

### Windows 的 4 GB 可执行文件上限

官方 README 给出的规则是：Windows 上只有小于 4 GB 的可执行文件能运行，超过 4 GB 的 llamafile 不能直接运行。Troubleshooting 与支持文档重复了这条限制，支持文档还把 WSL 列为在 Windows 机器上运行大于 4 GB 文件的途径。这是 PE 可执行文件的体积限制，不是模型大小的上限，也不是内存限制；独立运行时加载外部 GGUF 同样可以绕开它。

这一点的官方表述存在需要留意的出入：预打包页顶部列出多个低于 4 GB 的新文件，页面下方却仍有旧说明称这些示例全都超过 4 GB；`Qwen3.5-4B-Q5_K_S` 又被表格标为 4.1 GB，而 Hugging Face 元数据是 3,912,129,461 字节。稳妥判断方式是只把字节数明确低于上限的预打包文件作为候选，并以实际下载文件的字节数和本机测试为准。本文只列出前三个低于 4 GB 的候选，并未在 Windows 实机确认它们都能运行。

### 内存、磁盘与上下文

单文件只改变分发和启动方式，不减少模型对内存的需求。官方支持文档把“权重放得进内存”列为 ARM64 CPU 可以运行的前提，运行文档也建议上下文要足够大但必须放得进内存。因此，磁盘上要容得下所选文件：预打包路线是上表的单个 `.llamafile`；外部权重路线是运行时与 GGUF 两个文件。运行时还必须有足够可用内存容纳权重、上下文所需的 KV 缓存与工作内存。文件大小不等于进程内存占用，官方没有给出各预打包模型的最低内存数值，本文不做换算或估算。

### Intel Iris Xe 与 16GB 内存：未验证

本文没有在一台配备 Intel Iris Xe 核显和 16GB 内存的 Windows 机器上做过任何测试。官方 GPU 支持表把 Vulkan 列为可用于“Any (incl. Intel)”，并说明没有 Intel oneAPI/SYCL 后端；同一份文档明确说 0.10.* 尚未在所有 GPU 和平台上测试，AMD 与 Windows 路径尤其按 best-effort 对待。由此只能得出：完整版附带的 Vulkan 库为 Intel 核显提供了一条可以尝试的路径，官方并没有 Iris Xe 具体型号的验证结果或性能数据，不能据此承诺它会启用 GPU 加速，也不能给出生成速度或显存数字。

内存方面，官方同样没有针对 16GB 机器的结论。Qwen3.5 0.8B Q8_0 是官方列出的最小预打包文件，官方选择它的理由是它最可能直接工作；但本文不知道它在一台具体的 Iris Xe、16GB 机器上启动要多久、进程要占多少内存、能设多长上下文、生成有多快。可复现的补测方式是先以 `--gpu disable` 建立 CPU 基线，记录速度与内存占用，再按上一节尝试 `--gpu vulkan -ngl 999` 并在相同提示词、相同上下文下对比；这些数据本次全部缺失。

### 沙箱、内置工具与来源风险

官方安全文档说明，llamafile 的自沙箱依赖 Cosmopolitan Libc 的 `pledge()` 与可选的 `unveil()`；在 Windows 上这些调用是空操作，不提供沙箱保护。GPU 模式会跳过沙箱，默认组合模式也会跳过；只有支持沙箱的平台上使用 CPU 的 `--server` 才会启用。因此不要把官方文档的沙箱描述当作 Windows 上的防护。

服务器还继承了 llama.cpp 的实验性内置本地工具和可选 MCP proxy。它们默认关闭，可用 `--server --tools all` 或逗号分隔的工具名启用；启用后工具按 llamafile 进程的操作系统权限运行，有的可以读写本地文件或执行 shell 命令。官方警告只启用需要的工具、不要在不可信网络暴露启用工具的服务器，并指出 Web UI 的交互确认不是服务端授权：能访问 `/tools` 并满足已配置 API key 的客户端可直接调用已启用的工具。本文没有启用或测试这些功能。

最后，来源安全需要自己把关。官方安全文档指出，沙箱是 llamafile 自行施加的，来源不可信的 llamafile 作者完全可以修改成不执行沙箱；运行不可信文件时，应放在虚拟机等外部隔离环境中。SHA-256 校验只能确认你拿到的是官方发布的那份文件，不能把第三方文件变成官方文件。

### 许可与官方资料、本文实测的分界

代码许可方面，项目 README 说明 llamafile 项目本身采用 Apache 2.0，对 llama.cpp 与 whisper.cpp 的修改采用 MIT；模型权重是另一层许可，由官方预打包表与 Hugging Face 模型卡分别给出。本文只核对，不构成法律意见。

| 项目 | 状态 |
| --- | --- |
| v0.10.7 的资产名称、字节数、SHA-256；预打包模型的字节数与模型许可 | 已从 GitHub Release API、官方文档与 Hugging Face 元数据核对（2026-12-26）；哈希未在本地重算 |
| 平台要求、AVX、4 GB 限制、命令与参数、GPU 表、Raspberry Pi 5 约 8 tokens/sec | 来自官方 README、Quickstart、运行、支持、安全、排障与 API 文档；速度是官方参考数字 |
| 本文实测 | **无。未在 Windows 本机下载、计算哈希、启动、生成、测速或测内存** |
| 待补测 | Iris Xe 上 Vulkan 能否加载及速度、16GB 内存下的进程占用与可用上下文长度、启动耗时、外部 GGUF、WSL、内置工具与各 GPU 后端 |

## 卸载或回退

官方 Windows 文档把 llamafile 当作便携可执行文件，没有安装向导或系统级卸载程序。按官方文档描述，清理主要是停止进程并删除自己下载的文件：

1. 在运行它的终端按 `Ctrl+C` 停止；如果它在后台运行，先关闭对应进程。
2. 删除下载的预打包文件或独立运行时；如果使用了外部 GGUF，也一并删除那份权重文件。放在专用目录时，可以直接删除整个目录。以本文的两个文件名举例：

```powershell
Remove-Item .\Qwen3.5-0.8B-Q8_0.llamafile.exe
Remove-Item .\llamafile.exe
```

3. 如果曾经把完整版、thin 或两个模型放在同一目录，请逐个确认只删除自己下载的文件，不要连带删除其他文件。

回退分为两种情况。若是 GPU 后端引起启动失败或输出异常，同一文件加 `--gpu disable` 即可强制只用 CPU，不需要卸载或重新下载；自动回退本来也是默认行为。若是新版本身有兼容性问题，可以从 [Releases](https://github.com/mozilla-ai/llamafile/releases) 下载先前版本的资产：官方说明旧版本（包括 0.9.* 的 classic experience）一直保留在发布页。回退旧版时仍要重新核对那个版本的 SHA-256，并注意旧版预打包模型同样可能受到 Windows 4 GB 可执行文件上限的约束；本文没有比较各版本在 Iris Xe 上的差异。

本次未实机检查 Windows 上是否留下其他用户目录缓存或临时文件；官方 Windows 文档没有给出这类位置的清理步骤，因此这里只写有文档依据的删除文件流程。

## 结论

llamafile 想解决的是分发与启动：把 llama.cpp 运行时、可选的模型权重和默认参数合并成一个本地可执行文件，减少安装和配置环节。它不改变模型本身的体积、内存需求、CPU 指令集要求和 GPU 后端条件。按 v0.10.7 官方资料，Windows 上的路线清楚：低于 4 GB 的官方预打包文件可以直接尝试运行；更大的模型改为下载 `llamafile-0.10.7` 运行时并让它加载外部 GGUF；WSL 是官方提到的另一条途径。

对于一台 Intel Iris Xe 核显、16GB 内存的机器，官方只提供了通用 Vulkan 这条可尝试的路径与 Qwen3.5 0.8B 这个最小预打包候选，没有该核显的验证结果，也没有内存或速度承诺；本文没有实机数据。先校验文件，再用 CPU-only 完成一次终端对话或本地 API 调用，记录实际内存、速度与上下文，然后才考虑尝试 Vulkan，才能得到属于这台机器而非引用来的结论。
