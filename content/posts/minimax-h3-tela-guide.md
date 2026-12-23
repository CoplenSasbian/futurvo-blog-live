---
title: "用 Tela 在本地运行 MiniMax H3：安装、量化与 WebUI"
date: 2026-12-23T23:50:00+08:00
summary: "介绍 Tela 的安装方式、MiniMax H3 权重下载、INT8 / W4A8 / NVFP4 的硬件需求、基本运行命令和三款社区 WebUI。"
tags: ["AI", "MiniMax H3", "Tela", "本地部署", "量化"]
cover: "/images/minimax-h3-tela-guide/cover.jpg"
draft: false
pinned: false
---

**Tela** 是一个用 C++20 和 CUDA 编写的本地推理引擎，可用于运行 MiniMax H3。本文介绍安装、下载模型权重、选择量化版本和运行模型的基本步骤。

Tela 的代码和文档在 [sfumato-ai/tela](https://github.com/sfumato-ai/tela)。引擎本身不包含模型权重；运行 MiniMax H3 前，需要另外下载官方或社区提供的权重文件。

Tela 提供原生二进制文件，运行推理时不需要安装 Python 深度学习框架。它支持命令行运行，也可以启动兼容 OpenAI API 的服务。项目仍处于 beta 阶段；模型权重文件较大，下载和配置需要一些时间。

> **时效说明**：文中数据与版本号核对截至 **2026 年 12 月 23 日**（Tela 引擎为 `v0.5.26`，主流前端 Tela Studio 为 `v0.5.8`）。开源社区迭代极快，具体文件名与参数变动请以各自仓库的 Releases 为准。

## 按显卡选择量化版本

- **RTX 30 / 40 系（16～24GB 显存）**：可选 **INT4 · W4A8**，文本编码器也使用 4-bit 版本。相较 INT8，文件体积更小。
- **RTX 50 系（Blackwell 架构）**：可以使用 **NVFP4**，也支持 W4A8。16GB 显存型号运行长视频时，可通过显存预算参数限制显存使用。
- **24GB 显存、64GB 内存**：可以使用默认的 **INT8**；也可以只将文本编码器换成 INT4，以减少内存占用。
- **8GB 及以下显存**：官方展示过使用 3GB 显存预算运行模型的流式方案，但需要较多系统内存、较大的页面文件和高速 NVMe 固态。该方案会增加读盘时间，实际速度低于将模型留在显存中的运行方式。

## 安装 Tela 并检查硬件

### 查看电脑配置

- **显卡要求**：当前预编译包支持 NVIDIA RTX 30 系（`sm_86`）、40 系（`sm_89`）和 50 系 Blackwell（`sm_120`），提供 `cu134`（CUDA 13）和 `cu128`（CUDA 12.8）构建。
- **其他显卡**：RTX 20 系（Turing，`sm_75`）不包含在通用预编译包中，需要从源码编译并指定 `-DCMAKE_CUDA_ARCHITECTURES=75`。A100（`sm_80`）不受支持；AMD 显卡和 Mac 目前也不在支持范围内。
- **依赖**：安装支持对应 CUDA 版本的显卡驱动，并将 **FFmpeg / ffprobe** 加入系统环境变量 `PATH`。推理过程不需要 Python。使用 `huggingface-cli` 下载模型时才需要 Python，也可以改用 Tela 提供的 `tela pull`。

### 项目与下载链接

- 引擎主仓库与文档：[https://github.com/sfumato-ai/tela](https://github.com/sfumato-ai/tela)
- 预编译包下载（Releases）：[https://github.com/sfumato-ai/tela/releases](https://github.com/sfumato-ai/tela/releases)
- CLI 参数、服务端与提示词手册：[https://github.com/sfumato-ai/tela/blob/main/docs/cli.md](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md)
- INT4 量化权重仓：[https://huggingface.co/sfumato-ai/MiniMax-H3-INT4](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4)
- Blackwell 专属 NVFP4 权重仓：[https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)

### 使用脚本安装并检查环境

Windows 下开 PowerShell 贴这一句：

```powershell
irm https://raw.githubusercontent.com/sfumato-ai/tela/main/install.ps1 | iex
```

Linux x86_64 终端贴这一句：

```bash
curl -fsSL https://raw.githubusercontent.com/sfumato-ai/tela/main/install.sh | sh
```

脚本会根据 CUDA 版本下载对应的预编译包，并运行 `tela doctor`。如果要手动安装，可从 Releases 下载 `tela-windows-x86_64-cu134.zip`（或 `cu128`）或 `tela-linux-x86_64-cu134.tar.gz`。解压后将目录加入 `PATH`。更换驱动或移动安装目录后，可重新运行以下命令检查：

```bash
tela doctor
tela --version
```

建议先运行 `tela doctor`。它会检查显卡架构、模型存放路径、内存驻留策略和 FFmpeg。确认这些项目正常后，再下载模型权重。

## 下载 MiniMax H3 权重

Tela 默认将模型保存在 `~/.tela/models`，并按用途分为五个目录：

```text
~/.tela/models/
├── diffusion_models/   DiT 生成主模型
├── text_encoders/      Qwen3-VL 32B 文本编码器
├── vae/                视频 / 音频 / 2D 静帧各自的 VAE
├── loras/              提速与画风 LoRA
└── refmods/            可复用的参考特征模块（按需）
```

> 小提示：后头贴的多行长命令用了 Bash 的反斜杠 `\` 折行；如果你在 Windows 原生 PowerShell 里跑，要么把反斜杠删掉拼成一行，要么切到 Git Bash / WSL 里粘贴。下面紧接着的两句 `tela pull` 本身就是单行，哪儿都能直接敲。

### 使用 `tela pull` 下载

```bash
tela pull --list
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes
```

第一条命令会显示内置配方的来源仓库、保存位置、SHA-256 和文件大小。第二条命令会下载 **W4A8 版 Ref2VA 主模型、INT4 版 Qwen3-VL 32B 编码器，以及视频和音频 VAE**，并检查 LFS 哈希。未下载完成的文件使用 `.part` 后缀；校验通过后才会改为正式文件名。下载中断时，可以重新运行命令继续下载。

使用内置配方时，需要注意以下两点：

1. **内置配方只管 Ref2VA 核心栈**：如果你想玩纯文生视频 / 首尾帧控制的 **FL2VA**、直出 16.82MP 大图的 **H3-Image**，或者挂载加速 LoRA，还得自己动手补几块拼图——比如把 `minimax-h3-fl2va-int4.safetensors`、`minimax-h3-image-int4.safetensors` 丢进 `diffusion_models/`，把 `qwen3vl_32b_minimax_h3_int4.safetensors` 放进 `text_encoders/`，玩静帧再给 `vae/` 添一颗 Ostris 的 2D Image VAE。**特别留神**：直接去 Hugging Face 网页或 CLI 拖下来的文件，外头常常套着一层 `dit/` 文件夹前缀，落盘后一定要手动挪进 Tela 认准的那几个子目录，原封不动扔进去是扫不到的。
2. **别盲信自动档 `--gpu auto`**：目前 `pull` 里的自动匹配只给 RTX 30/40 系（Ampere / Ada）做好了向 W4A8 的映射，遇到 RTX 50 系 Blackwell 反而因为没配映射表而傻傻退回 50 多 GB 的默认 INT8。想省硬盘，老老实实像上面那样手写 `--quant` 最稳妥。

### 选择模型权重仓库

- Comfy-Org 官方汇总仓（含 INT8 / BF16、编码器、双 VAE 与加速 LoRA）：[https://huggingface.co/Comfy-Org/MiniMax-H3](https://huggingface.co/Comfy-Org/MiniMax-H3)
- INT4 量化仓（Ref2VA / FL2VA / H3-Image 三颗 DiT + 14.73GB 编码器）：[https://huggingface.co/sfumato-ai/MiniMax-H3-INT4](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4)
- NVFP4 量化仓（Blackwell 专用三颗 DiT）：[https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)
- H3-Image 官方权重仓：[https://huggingface.co/Comfy-Org/MiniMax-H3-Image](https://huggingface.co/Comfy-Org/MiniMax-H3-Image)
- Ostris 2D 静帧专用 VAE（强烈推荐，约 1.11GB）：[https://huggingface.co/ostris/ostris_h3_image_vae](https://huggingface.co/ostris/ostris_h3_image_vae)
- MiniMax H3 原始母仓与提示词写法指南：[https://huggingface.co/MiniMaxAI/MiniMax-H3](https://huggingface.co/MiniMaxAI/MiniMax-H3)

要是你习惯敲 `huggingface-cli download ... --local-dir` 自己拖，**千万给硬盘留出双倍以上的缓冲空间**：HF CLI 默认的缓存机制加上临时 `.part` 文件，下载高峰期吃掉的容量常常直接翻番。没特殊癖好的话，用 `tela pull` 或者后面几款 WebUI 内置的模型管家直落目标目录要清爽得多。

## 比较 INT8、W4A8 与 NVFP4 的资源需求

![MiniMax H3 三档量化选择：INT8、INT4 W4A8、NVFP4 的磁盘、显存和内存建议](/images/minimax-h3-tela-guide/tela-h3-quantization.png)

看表之前先对齐单位口径：**硬盘体积按十进制 GB 算，显存水位按二进制 GiB 算**。底下列的硬盘占用只算**单套 Ref2VA 视频最小闭环**（一颗 DiT + 一颗 32B 编码器 + 视音频双 VAE），没把 FL2VA、静帧模型、LoRA 和你跑出来的成片算进去。显存峰值引自官方在 RTX 4090 / RTX PRO 6000 上公开的基准测试，换了分辨率和帧数肯定会浮动；系统内存建议则是把编码器驻留和显存溢出卸载都算进去后的「舒心线」。

| 量化档位 | 单套 Ref2VA 占盘 | 官方实测显存水位与推荐显卡 | 系统内存建议 | 一句话定位 |
|---|---:|---|---|---|
| **INT8（默认）** | **约 51.5GB** | PRO 6000 跑 3 秒视频约 23.84GiB；24GB 卡刚好全塞下，再小就得开流式预算 | **建议 64GB**（32GB 得靠卸载或大虚拟内存顶着） | 画质参考；无需更换量化版本 |
| **INT4 · W4A8** | **约 29.9GB** | 4090 出 16.82MP 大图约 13.0GiB；PRO 6000 跑 3 秒视频约 17.17GiB。**16GB 加预算能跑，24GB 游刃有余** | **建议 32GB**（16GB 也能苟，得配预算和页面文件） | **30 / 40 系绝对主力**，50 系亦通吃，体积近乎腰斩 |
| **NVFP4** | **约 31.9GB** | 16.82MP 大图约 14GiB；3 秒视频约 18GiB。**16GB 需挂预算，24GB+ 最舒坦** | **建议 32GB**（16GB 需配合显存预算） | **RTX 50 / Blackwell 专属玩具**，吃满原生 FP4 低延迟红利 |

把这几个总数的账单拆开看就更直观了：

- **INT8 账单**：Ref2VA 主模型 20.97GB + INT8 编码器 27.14GB + 视频 VAE 2.81GB + 音频 VAE 0.605GB ≈ **51.53GB**。往后你每多装一颗同精度的 FL2VA 或 H3-Image 主模型，硬盘就得多划出去 21GB 左右。
- **INT4 W4A8 账单**：主模型瘦身到 11.77GB + INT4 编码器 14.73GB + 同款双 VAE ≈ **29.91GB**。**划个极易报错的重点**：在预量化的 4-bit 权重上挂 LoRA，后缀必须写成 `:branch`（而 INT8 上大伙习惯写 `:fold`），写错了直接罢工。
- **NVFP4 账单**：主模型 12.83GB + 官方 NVFP4-AWQ 编码器 15.69GB + 同款双 VAE ≈ **31.93GB**。个头比 W4A8 稍微胖一圈，换来的是 Blackwell 硬件级 FP4 加速通道；追求画质细节可以切 `--quant dit=nvfp4a8`，想再榨一点速度还能把注意力层也压下去（`--quant attn=fp4`）。
- **双修党的硬盘警告**：虽说 W4A8 把显存门槛打下来了一大截，落到盘上照样是三十来个 GB 的大家伙。要是你想留一套 INT8 一套 INT4 对比画质，先低头看看固态硬盘还剩没有百来个 GB 的富裕。

### 使用较低显存预算运行模型

官方仓库里确实晒过拿全套 **INT8** 挂上 `--vram-budget 3gb --ram-budget 8gb` 憋出 8 秒视频的战绩。背后的路数也不神秘：把庞大的 DiT、文本编码器和 VAE 切成碎块轮流往显存里倒腾，内存也装不下时干脆走 NVMe 的 `O_DIRECT` 直通通道拿高速固态当临时显存使。

但物理定律不会骗人——每一次跨总线搬运和落盘吞吐都是在拿时间换空间，出片速度跟 24GB 全驻留根本不在一个次元。所以平时正经玩还是尽量照着上表留足余量；真撞上爆显存（OOM），先老实缩一点分辨率和秒数，或者加上 `--vram-budget` 限流，别一上来就怀疑人生。

## 运行 MiniMax H3

下载权重后，可以先按官方 W4A8 示例运行一次。以下命令假设已有三份素材：角色设定图 `sheet.png`、动作参考视频 `guide.mp4` 和提示词文件 `swap_prompt.txt`：

```bash
# 1. 先做最后一次体检（确保 ffmpeg / ffprobe 已在 PATH 中）
tela doctor

# 2. 下载 W4A8 视频模型文件（约 29.9GB）
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes

# 3. 下载官方示例使用的 Pika Flex LoRA（内置 pull 配方不包含此文件）
huggingface-cli download Comfy-Org/MiniMax-H3 \
  loras/pika_h3_flex_ref2va_v1_bf16.safetensors \
  --local-dir "$HOME/.tela/models"
```

齐活后直接开火渲染（再唠叨一遍：4-bit 模型挂 LoRA 尾巴上一定要写 `:branch`）：

```bash
tela render \
  --checkpoint minimax-h3-ref2va-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --quant vae-video-dec=int8 --spark on \
  --lora pika_h3_flex_ref2va_v1_bf16.safetensors:1.0:branch \
  --ref sheet.png:0.92mp --ref guide.mp4 --audio forced --seed 1489 \
  --prompt @swap_prompt.txt -o swap_w4a8.mp4
```

参数说明：`--ref guide.mp4` 负责喂给模型人物动作、运镜轨迹与剪辑节奏，`sheet.png` 告诉它把里头的人换成谁，而 `--audio forced` 则把原参考片里的声音原封不动保下来。需要注意：**`Ref2VA` 非常吃提示词的结构**——要是你偷懒只塞半句大白话，模型十有八九会偷懒把参考视频原样描一遍交差；照着官方推荐的「六段式八股」（主体定义、画面摘要、保留项分析、细节铺陈、环境底噪、配乐描述）写全了，换人效果才会脱胎换骨。

没有参考视频时，也可以使用 H3-Image 的 INT4 权重生成静态图片。提前把 `minimax-h3-image-int4.safetensors` 和 Ostris 那颗 `ostris_h3_image_vae_fp16.safetensors` 归置到位，敲下面这句就行：

```bash
tela render \
  --checkpoint minimax-h3-image-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --lora none --image-vae auto \
  --ref face.png:640x768 --size 3552x4736 --seed 303 \
  --prompt "Candid 35mm portrait of the woman from <Picture 1> in a golden-hour marble hallway." \
  -o portrait_16mp.png
```

第一次运行时，建议先生成低分辨率图片或两三秒的短片，再根据运行时间调整分辨率和时长。要是打算把引擎挂在后台给别的工具调，敲 `tela serve` 就能起一个 OpenAI 兼容的接口服；更多花式参数组合，去翻官方 [CLI 手册](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md) 里的 Recipes 章节最解渴。

## 选择 Tela 的图形界面

先叠个甲：底下聊的这三套界面全是社区用爱发电的第三方作品，**跟 Tela 官方团队没有隶属绑定关系**。它们干的是「管家兼中控台」的活儿——替你可视化管模型、点选参数、排任务队列、防爆显存，但底层的 `tela` 引擎和几十 GB 权重还是得按规矩备好；部分启动脚本带了一键补齐运行库或模型的功能，双击前花半分钟扫一眼脚本内容与开源协议总是没错的。

### Tela Studio

[panxxpan/Tela-H3-Studio](https://github.com/panxxpan/Tela-H3-Studio) 是眼下社区里人气最旺、更版最勤快的图形前端（写稿时已更到 `v0.5.8`）。它相当于给冷冰冰的命令行套上了一整座本地创作工坊，自带简中、繁中与英文界面，还贴心地拆出了 **Beginner（新手） / Pro（专业）** 两套面板。

- **功能全乎**：角色替换、FL2VA 首尾帧视频、超清静帧、多镜分镜、局部重绘、尾帧续拍、任务队列以及可视化「模型管家」一应俱全。
- **不占双份硬盘**：设置里指一下你原有的 ComfyUI 模型目录，它就能只读扫描直接复用，省得把几十 GB 文件拷来拷去；多卡机器也能用 `--device` 点名让哪张卡干活。
- **硬件要求**：支持 Windows 10/11，Linux 版本处于公测阶段。NVIDIA 显卡至少需要 **6GB 显存**；预编译包支持 RTX 30/40/50 系，RTX 20 系需要自行编译引擎。官方建议预留至少 **40GB** 磁盘空间。内存为 32GB 或更少时，建议设置 45～65GB 的虚拟内存页面文件。
- **怎么装**：它仓库里只放了纯前端壳子。先把官方 Tela 预编译包解压好，再把 Studio 的 `studio/` 目录、`run_tela.py` 和启动脚本丢进同一个文件夹，双击跑起来后进「模型管家」扫盘或在线拉权重就妥了。

如果需要角色替换、静态图片生成和简单分镜功能，并希望使用 Windows 中文界面，可以试用 Tela Studio。

直达：[GitHub 仓库](https://github.com/panxxpan/Tela-H3-Studio) · [Releases 下载](https://github.com/panxxpan/Tela-H3-Studio/releases)

### Tela Workspace

[mangfufu/tela-workspace](https://github.com/mangfufu/tela-workspace) 已经被 Tela 官方 README 翻牌收录进社区推荐清单，挂着宽松的 Apache-2.0 协议，通吃 Windows、Linux、WSL2 乃至无头服务器（headless）部署。把 Release 包拖下来解压，Windows 双击 `start.bat`、Linux 跑 `./start.sh`，脚本会自动帮你把 Tela 引擎本体和 Python 胶水依赖补齐（模型权重照例自备），跑起来后浏览器直奔 `http://127.0.0.1:17861/` 即可。

![Tela Workspace 中文界面：项目素材库、视频预览与右侧渲染参数](/images/minimax-h3-tela-guide/tela-workspace-zh.webp)

它提供多镜头后期处理功能，包括分段渲染、前后片段运动衔接、切点检测、接缝处理和运动引导调色。也可对比 RelayVSR / SeedVR2 超分结果，并复用 ComfyUI 模型库。该工具提供本地 MCP 端口，可用于连接 AI Agent 批量处理任务。

直达：[GitHub 仓库](https://github.com/mangfufu/tela-workspace) · [Releases 下载](https://github.com/mangfufu/tela-workspace/releases)

### Tela WebUI

[MarsSovereign/Tela-WebUI](https://github.com/MarsSovereign/Tela-WebUI) 同样躺在官方 README 的收录名单里。它早先是从 Tela Studio `v0.5.1` 分叉出来的，如今已经独立长出了自己的脾气——核心卖点是一棵**可随时分叉的长视频故事板树**：拍长片时要是第三镜动作崩了，直接从第二镜末尾劈出一根新树枝重抽，既不会覆盖老版本，也不用傻乎乎把整条长片推倒重算。

![Tela WebUI 的故事板分支界面：主版本与改拍支线并存](/images/minimax-h3-tela-guide/tela-webui-storyboard.webp)

它同样要求至少 **6GB 显存**，提供 8 / 12 / 16GB 三档内存预设。安装时，将 `studio/`、`run_tela.py` 和启动脚本放进官方 Tela 目录。目前支持 Windows 10/11 和 RTX 30/40/50 系显卡。需要多段续拍和分支重拍时，可选择 Tela Workspace；需要模型管理和较新的上游功能时，可选择 Tela Studio。

直达：[GitHub 仓库](https://github.com/MarsSovereign/Tela-WebUI) · [Releases 下载](https://github.com/MarsSovereign/Tela-WebUI/releases)

> **老 ComfyUI 玩家留步**：其实也不用跟原来的工作流一刀两断——Tela 官方仓库自带了一个极轻量的 [`comfyui/` 插件目录](https://github.com/sfumato-ai/tela/tree/main/comfyui)，装上后能直接把画布里的 H3 推理活儿甩给本机后台的 `tela serve` 跑，既有原生 C++ 的爽快，又不耽误你接前后的老节点。

## 官方 Showcase 样片

底下挑的几支样片全部出自引擎作者维护的公开数据集 [sfumato-ai/tela-showcase](https://huggingface.co/datasets/sfumato-ai/tela-showcase)（非我本机跑出）。人家测的时候主力卡是 RTX 4090 乃至租来的 RTX PRO 6000，每条片子的采样步数、帧数和提示词精细度也不一样，看个能力边界就好，别直接跟自家小显存的耗时硬比：

- **[单张立绘驱动 5.17 秒全身动作（W4A8）](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/videos/dama_steps5s_w4a8.mp4)**：展示用单张插画生成全身动作，并保留音轨。可与同目录的 INT8 版本对比画面细节。
- **[双参考视频、多角色咖啡馆对戏](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/multi-video/cara_and_dama_cafe_out.mp4)**：同时喂进去两段动作参考和两套人设，演示双人同框交互与口型对白同步，已经有点微型虚拟剧组的意思了。
- **[FL2VA 首尾帧脑补过渡](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/videos/fl2va_first_last_ugc.mp4)**：只给第一帧和最后一帧，中间怎么运镜、发什么声全交由模型自己圆回来，拿来做创意转场或无缝循环壁纸是一绝。
- **[15 秒长镜头窗口续写与显存预热](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/warmup/dama_15s_warmup4_5.mp4)**：展示怎么靠滑动窗口把单镜头一路续到十五秒，同时把显存水位稳稳摁住不炸。
- **[6GB 显存预算硬跑 8 秒换人](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/vram_3gb/cara_8s_6gb.mp4)**：低显存流式模式的活教材。成片画质能打消不少顾虑，至于背后多熬了多少读盘时间，心里有数就行。
- **[去官方 Showcase 翻全集](https://huggingface.co/datasets/sfumato-ai/tela-showcase/tree/main)**：仓库里还躺着 16.82MP 超清人像、分镜、局部重绘和超分对比等一众原片。

## 许可与商用限制

Tela 引擎采用 **BUSL-1.1** 许可，不是 MIT 或 Apache-2.0 许可。 个人使用、研究和部分小团队商业使用可按许可条款进行；达到许可中规定的收入或融资门槛、提供托管推理 API，或定制底层 CUDA / Blackwell 内核时，需要确认是否应另行取得商业授权。项目 v1.0 发布前仍处于 beta 阶段，更新可能带来问题。具体条件以项目许可原文为准。

MiniMax H3 权重另有独立许可。 MiniMax H3 走的是专属社区许可，模型卡上白纸黑字列着地域限制条款（涉及欧盟、英国、韩国、美国等司法辖区，动用前需核实是否有额外授权），对对外提供托管服务及超额营收同样卡了门槛。模型卡列出了地域限制，也对托管服务和营收设置了条件。商业使用前，请阅读 [INT4 权重仓中的 LICENSE](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/LICENSE)，并确认适用条款。本文不构成法律建议。

---

建议按这个顺序开始：运行 `tela doctor` 检查环境，按显卡选择量化版本，下载一套最小权重，再用命令行生成短片。确认基础运行正常后，再安装图形界面并尝试更长的视频。
