---
title: "用 Tela 在本地运行 MiniMax H3：安装、量化与 WebUI"
date: 2026-12-25T23:00:00+08:00
summary: "想在 NVIDIA 显卡上本地运行 MiniMax H3：按显卡选 INT8、W4A8 或 NVFP4，安装 Tela、下载权重、运行命令，并选择社区图形界面。"
tags: ["AI", "MiniMax H3", "Tela", "本地部署", "量化"]
cover: "/images/minimax-h3-tela-guide/cover.jpg"
pinned: false
---

**Tela** 是一个用 C++20 和 CUDA 编写的本地推理引擎，用来在本机运行 MiniMax H3。它适合想在 NVIDIA 显卡上生成视频和静帧的读者：推理不需要 Python 深度学习框架，可以用命令行，也能启动兼容 OpenAI API 的本地服务。引擎本身不包含模型权重，运行前要另外下载。代码和文档在 [sfumato-ai/tela](https://github.com/sfumato-ai/tela)，预编译包在 [Releases](https://github.com/sfumato-ai/tela/releases)。

> 版本与数据核对截至 2026 年 12 月 23 日：Tela 引擎 `v0.5.26`，社区前端 Tela Studio `v0.5.8`。本次未实机验证；下文性能与显存数字均为官方公开数据，不是本文实测，文件名和参数以各仓库 Releases 为准。

## 显卡与依赖

- 预编译包支持 NVIDIA RTX 30 系（`sm_86`）、40 系（`sm_89`）和 50 系 Blackwell（`sm_120`），提供 `cu134`（CUDA 13）和 `cu128`（CUDA 12.8）两种构建。
- RTX 20 系（Turing，`sm_75`）不在通用预编译包里，需要从源码编译并指定 `-DCMAKE_CUDA_ARCHITECTURES=75`。A100（`sm_80`）、AMD 显卡和 Mac 目前不受支持。
- 安装对应 CUDA 版本的显卡驱动，并把 **FFmpeg / ffprobe** 加入 `PATH`。只有用 `huggingface-cli` 下载权重时才需要 Python，也可以用 `tela pull`。

## 按显卡选择量化版本

- **RTX 30 / 40 系（16～24GB 显存）**：选 **INT4 · W4A8**，文本编码器也用 4-bit，文件比 INT8 小。
- **RTX 50 系（Blackwell）**：可用 **NVFP4**，也支持 W4A8；16GB 显存型号跑长视频时，用显存预算参数限制占用。
- **24GB 显存、64GB 内存**：可用默认 **INT8**；也可只把文本编码器换成 INT4 来减少内存占用。
- **8GB 及以下显存**：官方展示过 3GB 显存预算的流式方案，但需要较多系统内存、较大页面文件和高速 NVMe 固态；读盘会增加耗时，速度低于把模型留在显存的跑法。

## 比较三档量化的资源需求

![MiniMax H3 三档量化选择：INT8、INT4 W4A8、NVFP4 的磁盘、显存和内存建议](/images/minimax-h3-tela-guide/tela-h3-quantization.png)

表中硬盘体积按十进制 GB、显存按二进制 GiB 计。占盘只算单套 Ref2VA 视频最小组合（一颗 DiT、Qwen3-VL 32B 文本编码器、视频和音频 VAE），不含 FL2VA、静帧模型、LoRA 和成片。显存水位来自官方在 RTX 4090 / RTX PRO 6000 上公开的单次测试记录，**不是基准，也不是本文实测**，会随分辨率、帧数浮动。

| 量化档位 | 单套 Ref2VA 占盘 | 官方显存水位 | 系统内存建议 |
|---|---:|---|---|
| **INT8（默认）** | 约 51.5GB | PRO 6000 跑 3 秒视频约 23.84GiB；24GB 卡可容纳，更小的显卡需开流式预算 | 建议 64GB（32GB 需靠卸载或大虚拟内存） |
| **INT4 · W4A8** | 约 29.9GB | RTX 4090 生成 16.82MP 大图约 13.0GiB；PRO 6000 跑 3 秒视频约 17.17GiB；16GB 需配合预算，24GB 及以上余量充足 | 建议 32GB（16GB 需预算和页面文件） |
| **NVFP4** | 约 31.9GB | 16.82MP 大图约 14GiB；3 秒视频约 18GiB；16GB 需开启显存预算，24GB 及以上更宽裕 | 建议 32GB（16GB 需配合显存预算） |

按文件拆分：**INT8** 为 Ref2VA 主模型 20.97GB + INT8 编码器 27.14GB + 视频 VAE 2.81GB + 音频 VAE 0.605GB，合计约 51.53GB，每多装一颗同精度的 FL2VA 或 H3-Image 主模型再占约 21GB；**W4A8** 为主模型 11.77GB + INT4 编码器 14.73GB + 同款双 VAE，约 29.91GB；**NVFP4** 为主模型 12.83GB + 官方 NVFP4-AWQ 编码器 15.69GB + 同款双 VAE，约 31.93GB。NVFP4 下还可切 `--quant dit=nvfp4a8`，或用 `--quant attn=fp4` 压缩注意力层。显存不够时，官方仓库展示过用全套 **INT8** 加 `--vram-budget 3gb --ram-budget 8gb` 生成 8 秒视频：把 DiT、文本编码器和 VAE 切块轮流载入显存，内存也装不下时用 NVMe `O_DIRECT` 让高速固态临时顶上。跨总线和读盘会增加耗时，速度低于把权重全部留在显存里。遇到爆显存（OOM），先降低分辨率或时长，或加上 `--vram-budget`。

## 安装 Tela

Windows 在 PowerShell 运行 `irm https://raw.githubusercontent.com/sfumato-ai/tela/main/install.ps1 | iex`；Linux x86_64 在终端运行 `curl -fsSL https://raw.githubusercontent.com/sfumato-ai/tela/main/install.sh | sh`。脚本会按 CUDA 版本下载预编译包并运行 `tela doctor`。手动安装可从 [Releases](https://github.com/sfumato-ai/tela/releases) 下载 `tela-windows-x86_64-cu134.zip`（或 `cu128`）或 `tela-linux-x86_64-cu134.tar.gz`，解压后把目录加入 `PATH`。首次运行先执行 `tela doctor` 和 `tela --version`：`tela doctor` 会检查显卡架构、模型存放路径、内存驻留策略和 FFmpeg，确认正常后再下载权重；更换驱动或移动安装目录后可重新运行。

## 下载 MiniMax H3 权重

Tela 默认将模型保存在 `~/.tela/models`，按用途分为 `diffusion_models/`（DiT 生成主模型）、`text_encoders/`（Qwen3-VL 32B 文本编码器）、`vae/`（视频、音频、2D 静帧各自的 VAE）、`loras/`（提速与画风 LoRA）和 `refmods/`（按需的参考特征模块）。`tela pull --list` 可查看内置配方的来源仓库、保存位置和文件大小。下面的命令会下载 **W4A8 版 Ref2VA 主模型、INT4 版 Qwen3-VL 32B 编码器和视频、音频 VAE**：

```bash
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes
```

内置配方只覆盖 Ref2VA 核心栈。要玩 FL2VA 首尾帧视频、直出 16.82MP 的 H3-Image，或挂加速 LoRA，要自行补齐文件：把 `minimax-h3-fl2va-int4.safetensors`、`minimax-h3-image-int4.safetensors` 放进 `diffusion_models/`，把 `qwen3vl_32b_minimax_h3_int4.safetensors` 放进 `text_encoders/`，做静帧再把 Ostris 的 2D Image VAE 放进 `vae/`。从 Hugging Face 网页或 CLI 直接下载的文件常带一层 `dit/` 文件夹前缀，要手动移进 Tela 认的子目录，原样放着会扫不到；下载中断时可重跑同一命令续传。

`tela pull` 的 `--gpu auto` 目前只为 RTX 30/40 系（Ampere / Ada）映射 W4A8，RTX 50 系 Blackwell 会退回 50 多 GB 的默认 INT8，想省硬盘就手写 `--quant`。用 `huggingface-cli download ... --local-dir` 自取时，默认缓存加临时 `.part` 文件会让占用容量翻倍，硬盘要留双倍以上空间；用 `tela pull` 或后文图形界面的模型管家可直接落到目标目录。

### 权重仓库

[Comfy-Org/MiniMax-H3](https://huggingface.co/Comfy-Org/MiniMax-H3)：INT8 / BF16、编码器、双 VAE 与加速 LoRA；[sfumato-ai/MiniMax-H3-INT4](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4)：Ref2VA / FL2VA / H3-Image 三颗 DiT 与 14.73GB 编码器；[sfumato-ai/MiniMax-H3-NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)：Blackwell 专用的三颗 NVFP4 DiT；[Comfy-Org/MiniMax-H3-Image](https://huggingface.co/Comfy-Org/MiniMax-H3-Image)：H3-Image 官方权重；[ostris/ostris_h3_image_vae](https://huggingface.co/ostris/ostris_h3_image_vae)：2D 静帧专用 VAE，约 1.11GB；[MiniMaxAI/MiniMax-H3](https://huggingface.co/MiniMaxAI/MiniMax-H3)：原始母仓与提示词写法指南。

## 运行 MiniMax H3

可以按官方 W4A8 示例运行一次。命令假设已有角色设定图 `sheet.png`、动作参考视频 `guide.mp4` 和提示词文件 `swap_prompt.txt`；内置配方不含官方示例用的 Pika Flex LoRA，先下载到默认模型目录：

```bash
huggingface-cli download Comfy-Org/MiniMax-H3 loras/pika_h3_flex_ref2va_v1_bf16.safetensors --local-dir "$HOME/.tela/models"
```

```bash
# 运行官方 Ref2VA 换人示例
tela render \
  --checkpoint minimax-h3-ref2va-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --quant vae-video-dec=int8 --spark on \
  --lora pika_h3_flex_ref2va_v1_bf16.safetensors:1.0:branch \
  --ref sheet.png:0.92mp --ref guide.mp4 --audio forced --seed 1489 \
  --prompt @swap_prompt.txt -o swap_w4a8.mp4
```

`--ref guide.mp4` 提供参考视频的人物动作、运镜轨迹和剪辑节奏，`sheet.png` 指定要把人物换成谁，`--audio forced` 保留参考视频的原声。`Ref2VA` 对提示词结构敏感，官方建议按六段写全：主体定义、画面摘要、保留项分析、细节铺陈、环境底噪、配乐描述。4-bit 预量化权重挂 LoRA 时，后缀必须写 `:branch`；INT8 权重通常写 `:fold`，写错会直接报错。多行命令用 Bash 的 `\` 折行，Windows 原生 PowerShell 要拼成一行，或改用 Git Bash / WSL。

没有参考视频时，可以用 H3-Image 的 INT4 权重生成静态图片。先把 `minimax-h3-image-int4.safetensors` 和 `ostris_h3_image_vae_fp16.safetensors` 放到对应目录，再运行：

```bash
tela render \
  --checkpoint minimax-h3-image-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --lora none --image-vae auto \
  --ref face.png:640x768 --size 3552x4736 --seed 303 \
  --prompt "Candid 35mm portrait of the woman from <Picture 1> in a golden-hour marble hallway." \
  -o portrait_16mp.png
```

第一次先出低分辨率图或两三秒的短片，再根据运行时间调整分辨率和时长。要把引擎挂在后台供其他工具调用，运行 `tela serve` 可启动 OpenAI 兼容接口服务；更多参数组合见 [CLI 手册](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md)。

## 选择第三方图形界面

下面三款都是社区第三方项目，与 Tela 官方团队没有隶属关系；底层仍要准备好 `tela` 引擎和模型权重。安装社区启动脚本前，建议先看一下脚本内容和开源协议。

### Tela Studio

[panxxpan/Tela-H3-Studio](https://github.com/panxxpan/Tela-H3-Studio) 写稿时已更新到 `v0.5.8`，提供简中、繁中和英文界面，分 **Beginner（新手）/ Pro（专业）** 两套面板。支持角色替换、FL2VA 首尾帧视频、超清静帧、多镜分镜、局部重绘、尾帧续拍、任务队列和可视化模型管家；设置里指向已有 ComfyUI 模型目录可只读扫描复用，多卡机器可用 `--device` 指定显卡。支持 Windows 10/11，Linux 版处于公测；NVIDIA 显卡至少 **6GB 显存**，预编译包支持 RTX 30/40/50 系（RTX 20 系需自行编译引擎），官方建议预留至少 **40GB** 磁盘空间；内存 32GB 或更少时，建议把虚拟内存页面文件设为 45～65GB。安装时先解压官方 Tela 预编译包，再把 Studio 的 `studio/` 目录、`run_tela.py` 和启动脚本放进同一个文件夹，双击运行后在模型管家扫盘或在线拉权重即可。要中文界面做角色替换、静帧和简单分镜，可选它。直达：[GitHub 仓库](https://github.com/panxxpan/Tela-H3-Studio) · [Releases](https://github.com/panxxpan/Tela-H3-Studio/releases)。

### Tela Workspace

[mangfufu/tela-workspace](https://github.com/mangfufu/tela-workspace) 被 Tela 官方 README 列入社区推荐，使用 Apache-2.0 许可，支持 Windows、Linux、WSL2 和无头服务器。它提供多镜头后期：分段渲染、前后片段运动衔接、切点检测、接缝处理和运动引导调色；也可对比 RelayVSR / SeedVR2 超分结果、复用 ComfyUI 模型库，并提供本地 MCP 端口供 AI Agent 批量处理任务。需要多镜后期或超分对比，可选它。下载 Release 包解压，Windows 双击 `start.bat`，Linux 运行 `./start.sh`；脚本会补齐 Tela 引擎本体和 Python 依赖，模型权重自备，启动后浏览器打开 `http://127.0.0.1:17861/`。直达：[GitHub 仓库](https://github.com/mangfufu/tela-workspace) · [Releases](https://github.com/mangfufu/tela-workspace/releases)。

![Tela Workspace 中文界面：项目素材库、视频预览与右侧渲染参数](/images/minimax-h3-tela-guide/tela-workspace-zh.webp)

### Tela WebUI

[MarsSovereign/Tela-WebUI](https://github.com/MarsSovereign/Tela-WebUI) 同样被官方 README 收录，早期从 Tela Studio `v0.5.1` 分叉而来。主要功能是可随时分叉的长视频故事板树：某一镜效果不理想时，可从上一镜末尾分出新支重抽，不覆盖旧版本，也不必重算整条长片。最低需要 **6GB 显存**，提供 8 / 12 / 16GB 三档内存预设；支持 Windows 10/11 和 RTX 30/40/50 系显卡。需要分支重拍时可选它。安装时将 `studio/`、`run_tela.py` 和启动脚本放进官方 Tela 目录。直达：[GitHub 仓库](https://github.com/MarsSovereign/Tela-WebUI) · [Releases](https://github.com/MarsSovereign/Tela-WebUI/releases)。

![Tela WebUI 的故事板分支界面：主版本与改拍支线并存](/images/minimax-h3-tela-guide/tela-webui-storyboard.webp)

原有用 ComfyUI 工作流的人，可以装官方仓库的 [`comfyui/` 插件目录](https://github.com/sfumato-ai/tela/tree/main/comfyui)，把画布里的 H3 推理交给本机后台的 `tela serve` 运行。

## 许可与商用限制

Tela 引擎采用 **BUSL-1.1** 许可，不是 MIT 或 Apache-2.0。个人使用、研究和部分小团队商业使用可按许可条款进行；达到许可规定的营收或融资门槛、提供托管推理 API，或定制底层 CUDA / Blackwell 内核时，需要确认是否另行取得商业授权。v1.0 发布前仍处于 beta 阶段，更新可能带来问题，具体以项目许可原文为准。MiniMax H3 权重另有独立的专属社区许可，模型卡列有地域限制（涉及欧盟、英国、韩国、美国等司法辖区），也对托管服务和营收设置了条件。商用前请阅读 [INT4 权重仓中的 LICENSE](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/LICENSE) 并确认适用条款；本文不构成法律建议。

建议按这个顺序开始：运行 `tela doctor` 检查环境，按显卡选量化版本，下载一套最小权重，用命令行生成短片；确认正常后再装图形界面或试更长视频。
