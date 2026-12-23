---
title: "本地跑 MiniMax H3：Tela 下载、量化选型、WebUI 与 Demo"
date: 2026-12-23T23:50:00+08:00
summary: "想在本地跑 MiniMax H3？本文以 C++/CUDA 推理引擎 Tela 为例，整理下载安装、最小可用命令，以及 INT8、INT4 W4A8、NVFP4 三档量化所需的硬盘、内存与显存，并附 WebUI 和官方 Demo。"
tags: ["AI", "MiniMax H3", "Tela", "本地部署", "量化"]
cover: "/images/minimax-h3-tela-guide/cover.jpg"
draft: false
pinned: false
---

想在本地跑 MiniMax H3，又不想先从一整张 Python 节点图搭起，**Tela** 是近期值得关注的一条路线。引擎的名字常被误记成“Tala”，正确拼写是 **Tela**，命令和 GitHub 仓库都写作 `tela`。它是 [sfumato-ai/tela](https://github.com/sfumato-ai/tela) 用 C++20 和 CUDA 写的本地推理引擎，并不是模型本身；真正要下载的权重，是 MiniMax H3 及其社区量化版本。

它讨喜的地方在于：引擎本体是一个原生二进制，不需要先搭一套 Python 节点图，就能跑 MiniMax H3 的视频、同步音频和 16.82MP 静帧，也提供命令行和 OpenAI 兼容服务端。代价是项目仍在高频更新的 beta 期，而且 H3 权重动辄几十 GB，绝不是“下载完双击就能玩”的体量。

> 本文资料核对时间为 **2026 年 12 月 23 日**。截至当时，Tela 最新版本是 `v0.5.26`，社区常用的 Tela Studio 是 `v0.5.8`。这类项目迭代很快，实际文件名、界面和参数请以 Releases 为准。

## 先说结论：引擎选 Tela，量化怎么选？

- **RTX 30 / 40 系、16～24GB 显存**：优先 **INT4 · W4A8**，包括 4-bit 的 Qwen3-VL 32B 文本编码器。它是兼容面和体积之间最均衡的选择。
- **RTX 50 系 Blackwell**：可以试 **NVFP4**，但仅限 Blackwell；W4A8 同样能跑。显存只有 16GB 时，长视频记得配合显存预算。
- **显存 24GB 级、内存 64GB、追求省心**：直接用默认 **INT8**，或者只把文本编码器换成 INT4 来给内存减负。
- **8GB 及以下显存**：官方确实演示了低至 3GB 显存的流式方案，但更吃系统内存、页面文件和 NVMe，适合尝鲜，不是舒适区。

下面把安装、下载、运行和选型拆开讲。

## 下载与安装 Tela

### 先确认显卡与系统

- 仅支持 **NVIDIA CUDA GPU**。官方预编译包覆盖 RTX 30 系（`sm_86`）、RTX 40 系（`sm_89`）、RTX 50 系 Blackwell（`sm_120`），发布页提供 `cu134`（CUDA 13）与 `cu128`（CUDA 12.8）两个构建。
- **RTX 20 系 Turing（`sm_75`）** 需要从源码构建，官方说明编译时加 `-DCMAKE_CUDA_ARCHITECTURES=75`；预编译通用 fatbin 不含这一档。**A100（`sm_80`）明确不支持**，AMD 显卡和 macOS 也不在范围内。
- 还需要可用的 NVIDIA 驱动，以及位于 `PATH` 中的 **FFmpeg / ffprobe**。模型推理本身不依赖 Python，但下载权重用的 `huggingface-cli` 需要 Python 环境；图省事可以直接用 `tela pull`。

### 重要链接

- 项目与完整 README：[https://github.com/sfumato-ai/tela](https://github.com/sfumato-ai/tela)
- 全部版本与手动下载包：[https://github.com/sfumato-ai/tela/releases](https://github.com/sfumato-ai/tela/releases)
- CLI、服务端与提示词文档：[https://github.com/sfumato-ai/tela/blob/main/docs/cli.md](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md)
- INT4 权重仓库：[https://huggingface.co/sfumato-ai/MiniMax-H3-INT4](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4)
- Blackwell NVFP4 权重仓库：[https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)

### 一行安装，再体检

Windows 打开 PowerShell：

```powershell
irm https://raw.githubusercontent.com/sfumato-ai/tela/main/install.ps1 | iex
```

Linux x86_64：

```bash
curl -fsSL https://raw.githubusercontent.com/sfumato-ai/tela/main/install.sh | sh
```

安装器会下载对应 CUDA 版本的预编译包，然后自动跑一次 `tela doctor`。想手动装，就去 Releases 下载 `tela-windows-x86_64-cu134.zip`（或 `cu128`）/ `tela-linux-x86_64-cu134.tar.gz`，解压后把可执行文件加入 `PATH`。装完随时可以复查：

```bash
tela doctor
tela --version
```

`doctor` 会检查显卡与计算能力、模型目录、内存驻留方案，以及 FFmpeg/ffprobe 是否可用。先过这一关，再花时间下几十 GB 权重。

## 下载 MiniMax H3 权重

默认模型根目录是 `~/.tela/models`，里面按类型分目录：

```text
~/.tela/models/
├── diffusion_models/   DiT 主模型
├── text_encoders/      Qwen3-VL 32B 文本编码器
├── vae/                视频 / 音频 / 2D 图像 VAE
├── loras/              加速与风格 LoRA
└── refmods/            可复用参考模块（按需）
```

> 下方多行 CLI 示例采用 Bash 续行写法；Windows PowerShell 用户可以合并成单行执行，或者使用 Git Bash / WSL。两条 `tela pull` 命令本身不需要续行，可直接运行。

### 最省事：用内置 pull 下载 Ref2VA 核心栈

```bash
tela pull --list
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes
```

第一条命令列出配方、来源仓库、目标文件、SHA-256 和字节数；第二条把 **W4A8 版 Ref2VA DiT、INT4 版 Qwen3-VL 32B 编码器、视频 VAE、音频 VAE** 下到模型目录，并逐文件校验 LFS 哈希。下载走 `.part` 临时文件，校验通过后再原子改名，中断了可以重试。

目前配方主要覆盖 **Ref2VA 视频核心栈**。想跑纯文生视频 / 首尾帧的 FL2VA、16.82MP 的 H3-Image，或者加加速 LoRA，还要另下对应文件：把 INT4 的 DiT（文件名形如 `minimax-h3-fl2va-int4.safetensors`、`minimax-h3-image-int4.safetensors`）放进 `diffusion_models/`，把 `qwen3vl_32b_minimax_h3_int4.safetensors` 放进 `text_encoders/`；H3-Image 另需 Ostris 的 2D Image VAE。手动从 Hugging Face 下的文件通常带 `dit/` 前缀，需要你挪到 Tela 认识的位置，别直接原样丢进去。

另外，当前 `pull` 配方的 `--gpu auto` 只会把 Ampere/Ada（RTX 30/40）映射到 W4A8；未映射的 Blackwell 会回退到默认 INT8。想确保拿到小体积版本，直接像上面这样显式写 `--quant`，别只靠自动档。

### 其余权重去哪里下

- Comfy-Org 官方整理版（INT8 / BF16、文本编码器、VAE、加速 LoRA）：[https://huggingface.co/Comfy-Org/MiniMax-H3](https://huggingface.co/Comfy-Org/MiniMax-H3)
- INT4 仓库（Ref2VA / FL2VA / H3-Image 的 DiT + 14.73GB 编码器）：[https://huggingface.co/sfumato-ai/MiniMax-H3-INT4](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4)
- NVFP4 仓库（Blackwell 专用三个 DiT）：[https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)
- H3-Image 官方权重：[https://huggingface.co/Comfy-Org/MiniMax-H3-Image](https://huggingface.co/Comfy-Org/MiniMax-H3-Image)
- Ostris 2D Image VAE（静帧推荐，约 1.11GB）：[https://huggingface.co/ostris/ostris_h3_image_vae](https://huggingface.co/ostris/ostris_h3_image_vae)
- MiniMax H3 原模型与提示词指南：[https://huggingface.co/MiniMaxAI/MiniMax-H3](https://huggingface.co/MiniMaxAI/MiniMax-H3)

用 `huggingface-cli download ... --local-dir` 手动下载时，注意留足额外空间：临时目录、`.part` 文件和 Hugging Face 缓存可能让占用翻倍。用 `tela pull` 或后文 WebUI 的模型管家直接下到目标目录更省心。

## 量化怎么选：硬盘、内存、显存一张表

![MiniMax H3 三档量化选择：INT8、INT4 W4A8、NVFP4 的磁盘、显存和内存建议](/images/minimax-h3-tela-guide/tela-h3-quantization.png)

先约定口径：**磁盘按官方十进制 GB，显存峰值用 GiB**；磁盘只算一套 **Ref2VA 视频核心栈**，即一个 DiT、一个 Qwen3-VL 32B 编码器、Video VAE 和 Audio VAE，不含 FL2VA、H3-Image、LoRA、输出文件及临时缓存。显存数字来自官方在 RTX 4090 或 RTX PRO 6000 上的公开实测，不是每张卡、每个分辨率的保证值。系统内存的“建议”则是按编码器体积和是否需要卸载留出的实用余量。

| 方案 | 单套 Ref2VA 核心磁盘 | 官方实测峰值与推荐显存 | 系统内存建议 | 适合谁 |
|---|---:|---|---|---|
| **INT8 默认** | **约 51.5GB** | RTX PRO 6000 上 3 秒 Ref2VA 约 23.84GiB；24GB 级显卡可全驻留，更低需流式预算 | **建议 64GB**；32GB 需卸载或大页面文件 | 画质基线，兼容性优先，不想碰量化 |
| **INT4 · W4A8** | **约 29.9GB** | H3-Image 16.82MP 静帧约 13.0GiB（4090）；3 秒视频约 17.17GiB（PRO 6000）。**16GB 可配合预算运行，24GB 更从容** | **建议 32GB**；16GB 可跑但需预算或页面文件 | RTX 30/40 主力，Blackwell 也兼容，体积几乎砍半 |
| **NVFP4** | **约 31.9GB** | 16.82MP 静帧约 14GiB；3 秒视频约 18GiB（PRO 6000）。**16GB 需预算，24GB+ 更从容** | **建议 32GB**；16GB 需显存预算 | 仅 RTX 50 / Blackwell，追求原生 FP4 与更低延迟 |

这些数字是怎么来的？拆开看更清楚：

- **INT8**：Ref2VA DiT 20.97GB + INT8 Qwen3-VL 32B 27.14GB + 视频 VAE 2.81GB + 音频 VAE 0.605GB ≈ **51.53GB**。再装一个 FL2VA 或 H3-Image 的 INT8 DiT，磁盘大约还要各加 21GB。
- **INT4 W4A8**：DiT 11.77GB + INT4 编码器 14.73GB + 同上的两个 VAE ≈ **29.91GB**。LoRA 在预量化 4-bit 权重上要用 `:branch`，而不是 INT8 常用的 `:fold`。
- **NVFP4**：DiT 12.83GB + 官方 NVFP4-AWQ 编码器 15.69GB + 同上的两个 VAE ≈ **31.93GB**。它比 W4A8 略大，但换来 Blackwell 的原生 FP4 路径；`--quant dit=nvfp4a8` 可提高保真度，`--quant attn=fp4` 可进一步加速注意力。
- **别只看下载体积**：官方 30/40 系上的 W4A8 静态显存已经比 INT8 明显下降，但它仍是一套几十 GB 的模型栈。想同时保留 INT8 和 INT4 做画质对比，磁盘自然也要双份。

### 低显存能跑到什么程度？

官方确实用 **INT8 栈**在 `--vram-budget 3gb --ram-budget 8gb` 下生成了 8 秒片段，手段是 DiT、文本编码器和 VAE 分块流式，以及极紧时把部分数据经 NVMe 的 `O_DIRECT` 溢出，并配合快速 SSD。它不是魔法：读盘、搬运和切分都会换时间，低显存设置也不代表和 24GB 全驻留同样快。日常建议仍然是把显卡和系统内存留出上表对应余量；遇到 OOM 先降分辨率、帧数或加 `--vram-budget`，别只怪量化。

## 最小可用流程：从第一条命令到第一条视频

下载完成后，先用官方给 W4A8 的短流程熟悉一下。下面的示例需要你的角色参考图 `sheet.png`、驱动视频 `guide.mp4`，以及单独的提示词文件 `swap_prompt.txt`：

```bash
# 1. 确认引擎已识别到模型（先配好 ffmpeg / ffprobe）
tela doctor

# 2. 下载核心权重（约 29.9GB）
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes

# 3. 4-bit 示例使用的 Pika Flex 加速 LoRA；pull 配方不包含它，需要补下
huggingface-cli download Comfy-Org/MiniMax-H3 \
  loras/pika_h3_flex_ref2va_v1_bf16.safetensors \
  --local-dir "$HOME/.tela/models"
```

然后执行官方仓库给出的 W4A8 Ref2VA 示例。这条命令显式启用了 W4A8；4-bit 权重上的 LoRA 必须用 `:branch`：

```bash
tela render \
  --checkpoint minimax-h3-ref2va-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --quant vae-video-dec=int8 --spark on \
  --lora pika_h3_flex_ref2va_v1_bf16.safetensors:1.0:branch \
  --ref sheet.png:0.92mp --ref guide.mp4 --audio forced --seed 1489 \
  --prompt @swap_prompt.txt -o swap_w4a8.mp4
```

这里 `--ref guide.mp4` 提供运动、镜头与节奏参考，角色图决定替换成谁，`--audio forced` 保留引导视频音轨。`Ref2VA` 不适合只写一句很短的话：官方建议用六段式结构化提示词（主体定义、摘要、保留分析、详细描述、环境声、配乐），否则容易退化成把引导视频原样抄一遍。

如果更想先生成一张图验证环境，H3-Image 的 INT4 示例是另一条路：另外准备好 `minimax-h3-image-int4.safetensors`，并让 Ostris 的 `ostris_h3_image_vae_fp16.safetensors` 位于 `vae/`：

```bash
tela render \
  --checkpoint minimax-h3-image-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --lora none --image-vae auto \
  --ref face.png:640x768 --size 3552x4736 --seed 303 \
  --prompt "Candid 35mm portrait of the woman from <Picture 1> in a golden-hour marble hallway." \
  -o portrait_16mp.png
```

第一次跑建议别直接挑战 16.82MP 或长视频。先出一张小图或短片，观察 `tela doctor` 的显存提示和实际耗时，再逐步加分辨率、帧数。需要服务化时，`tela serve` 提供持久化的 OpenAI 兼容接口；命令行参数很多，建议直接对照 [CLI 文档](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md) 的 Recipes 一节。

## WebUI：不想敲命令，可以先用这些

WebUI 都是社区维护的第三方项目，**不是 Tela 官方绑定软件**。它们能帮你管理模型、选择参数、看队列和防止 OOM，但引擎与权重仍需单独准备；部分界面提供一键下载 CUDA 运行时、FFmpeg 或模型，运行前最好读一遍安装脚本和许可证。

### Tela Studio：对新手最友好的一套

[panxxpan/Tela-H3-Studio](https://github.com/panxxpan/Tela-H3-Studio) 是目前社区里热度最高、更新最勤快的 WebUI 之一，当前为 `v0.5.8`。它在 Tela 外面包了一层本地创作中台，提供英文、简体、繁体界面，以及 **Beginner / Pro** 双工作区。

- 覆盖角色替换、FL2VA 视频、超清静帧，以及分镜、局部重绘、尾帧续拍、模型管理与任务队列。
- 设置里可以直接扫描并只读复用现有 ComfyUI 模型目录，不用复制一份；多显卡可指定 `--device`。
- 项目 README 给出的要求是 Windows 10/11 或 Linux（Public Beta）、NVIDIA 显卡最低 **6GB 显存**；预编译引擎面向 RTX 30/40/50，RTX 20 需自行编译引擎。官方文档建议预留 **40GB+** 模型空间，32GB 及以下内存配 45～65GB 页面文件。
- 仓库只含界面层，不带 `tela` 引擎和权重。安装思路是先把官方 Tela 压缩包解压到一个目录，再把 Studio 的 `studio/`、`run_tela.py` 和启动脚本放进去，双击启动；接着打开 **模型管家**，让程序扫描本地模型或按需下载。

链接：[项目仓库](https://github.com/panxxpan/Tela-H3-Studio) · [Releases](https://github.com/panxxpan/Tela-H3-Studio/releases)

适合：不想研究一堆 CLI 参数、希望有中文界面和模型下载向导、主要跑角色替换 / 静帧 / 分镜的 Windows 用户。

### Tela Workspace：偏多段剪辑、转场修复和放大对比

[mangfufu/tela-workspace](https://github.com/mangfufu/tela-workspace) 被 Tela 官方 README 列为社区 WebUI，许可证是 Apache-2.0，支持 Windows、Linux 和 WSL2，也提供 headless 模式。下载 Release 解压后，Windows 双击 `start.bat`、Linux 运行 `./start.sh`，启动器会补齐 Tela 引擎和 Python 依赖（模型单独准备），默认在 `http://127.0.0.1:17861/` 打开。

![Tela Workspace 中文界面：项目素材库、视频预览与右侧渲染参数](/images/minimax-h3-tela-guide/tela-workspace-zh.webp)

它的差异化在视频工作流：按段渲染、片段间重叠与运动延续、智能切点、接缝修复、运动引导配色，以及 RelayVSR / SeedVR2 放大后的同步对比。也能在设置里复用 ComfyUI 的模型目录，并通过本地 MCP 端口把任务和设置交给 Agent。

链接：[项目仓库](https://github.com/mangfufu/tela-workspace) · [Releases](https://github.com/mangfufu/tela-workspace/releases)

适合：要做多镜头、长视频续接、局部修复或超分对比，愿意接受较新社区项目的用户。

### Tela WebUI：专注分支式长视频故事板

[MarsSovereign/Tela-WebUI](https://github.com/MarsSovereign/Tela-WebUI) 同样被官方 README 收录。它基于 Tela Studio `v0.5.1` 的界面继续开发，和上游是两个独立项目；优势是 **多段长视频的故事板树**：某一镜不满意，可以从任意片段分支重拍，保留原版本，只重算受影响的片段。

![Tela WebUI 的故事板分支界面：主版本与改拍支线并存](/images/minimax-h3-tela-guide/tela-webui-storyboard.webp)

项目标称从 **6GB 显存**起可用，并提供 8 / 12 / 16GB 档的内存设置。安装方式与 Studio 类似：准备官方 Tela 发布包，把仓库的 `studio/`、`run_tela.py` 和启动脚本放进去，用模型管理功能选择本地模型或下载。当前仅面向 Windows 10/11 与预编译 RTX 30/40/50。

链接：[项目仓库](https://github.com/MarsSovereign/Tela-WebUI) · [Releases](https://github.com/MarsSovereign/Tela-WebUI/releases)

适合：重点就是多段续写和“从某一帧起改一版”，愿意用较年轻的社区分支的用户。想要更全的模型管理与上游新功能，优先看 Tela Studio。

> 已经在用 ComfyUI？官方还提供轻量 `comfyui/` 节点，把工作流里的 H3 节点转交给本机 `tela serve`，而不是要求你把整套节点图完全抛弃。入口在 [Tela 仓库的 comfyui 目录](https://github.com/sfumato-ai/tela/tree/main/comfyui)。

## 一些值得看的 Demo

下面链接全部来自 Tela 作者的官方演示数据集 [sfumato-ai/tela-showcase](https://huggingface.co/datasets/sfumato-ai/tela-showcase)，不是本文实机生成。官方多数对比跑在 RTX 4090 或租用的 RTX PRO 6000 上，帧数、提示词和采样设置各不相同，看效果时也要看条件。

- **[同一张角色设定图，驱动 5.17 秒全身动作（W4A8）](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/videos/dama_steps5s_w4a8.mp4)**：把绘画中的女性角色替换进真人运动参考，保留动作与音频。这是理解 Ref2VA 最直观的样例，也能和官方 INT8 版直接对照量化差距。
- **[双视频、多人物咖啡馆对话](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/multi-video/cara_and_dama_cafe_out.mp4)**：同时喂入两段参考视频和角色设定，展示多人运动、自然互动与同步声音，比单人换脸更接近“小剧组”用法。
- **[FL2VA 首尾帧控制](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/videos/fl2va_first_last_ugc.mp4)**：给定开场和收尾画面，让模型补齐中间运动和声音。适合广告转场、镜头衔接与循环素材。
- **[15 秒长视频续写与显存温水测试](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/warmup/dama_15s_warmup4_5.mp4)**：观察官方如何用窗口续写长片并稳定显存，适合想拍超过一个镜头长度的用户。
- **[6GB 显存预算下的 8 秒人物替换](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/vram_3gb/cara_8s_6gb.mp4)**：官方低显存系列的一例，可与 24GB 档位并排比较速度与质量；再次提醒这是流式预算模式，不是“6GB 等于 24GB 体验”。
- **[官方完整 Showcase](https://huggingface.co/datasets/sfumato-ai/tela-showcase/tree/main)**：还包含 16.82MP 静帧、首尾帧循环、分镜、局部重绘、参考模块和超分等。

## 入坑前要知道的许可证与边界

**Tela 引擎不是 MIT 那类随便商用的许可。** 它采用 BUSL-1.1：个人、学术、评估以及年收入/融资低于 100 万美元的商用可免费使用；达到门槛的生产商用、对外提供托管推理 API，或需要定制 CUDA/Blackwell 内核，需要另行取得商业授权。项目自己也说 v1.0 前仍是 beta，升级可能带来回归。

**模型权重还有自己的许可。** MiniMax H3 使用社区许可，模型卡明确列出地域限制（包括欧盟、英国、韩国、美国等地，需看是否另行取得授权），并对托管服务、年收入达到门槛的商业用途设有限制。本文只介绍技术，不构成法律意见；真要在公司或线上产品里用，请读 [INT4 仓库的 LICENSE](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/LICENSE) 并咨询合规。

最后给你一条省流路线：**RTX 30/40 系从 W4A8 + 4-bit 编码器入门；RTX 50 系可用 NVFP4，但别忽视 16GB 的视频显存门槛；有 24GB 显存和 64GB 内存、又不想折腾，就保留 INT8。** 先让 `tela doctor` 通过、下好一套最小栈、跑出一个短片，再考虑 WebUI、分镜和长视频。
