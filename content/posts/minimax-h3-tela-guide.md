---
title: "用 Tela 在本地跑 MiniMax H3，先做一段角色替换短片"
date: 2026-12-25T23:00:00+08:00
summary: "RTX 30、40 系可以先下约 29.9GB 的 W4A8 权重。用一张角色图和两三秒参考视频试跑，确认画面、动作和原声，再决定要不要装图形界面。"
tags: ["AI", "MiniMax H3", "Tela", "本地部署", "量化"]
recommend: 56
cover: "/images/minimax-h3-tela-guide/cover.jpg"
pinned: false
---

手里有一张角色图，想让图里的人照着一段视频做动作，还要保留原声，可以用 [Tela](https://github.com/sfumato-ai/tela) 在 NVIDIA 显卡上运行 MiniMax H3 的 Ref2VA 模型。推理不需要 Python 深度学习框架，但装完引擎还得另下几十 GB 权重。

第一次建议只截两三秒有声音的参考视频。这个长度就能看出角色像不像、动作跟不跟得上，也能知道自己的显卡跑一段要等多久。

以下按 2026 年 12 月 23 日的 Tela `v0.5.26` 整理。该版本仍在 beta 阶段，本文未实机渲染，显存数字来自项目方。

## 先看显卡，再选要下载的权重

预编译包支持 RTX 30、40、50 系。RTX 20 系（`sm_75`）要从源码编译，指定 `-DCMAKE_CUDA_ARCHITECTURES=75`。A100（`sm_80`）、AMD 显卡和 Mac 不适用。

**RTX 30、40 系先选 W4A8**，主模型和文本编码器都用 4-bit，一套比默认 INT8 少下约 22GB。RTX 50 系也能用这套，想试 Blackwell 专用的 NVFP4 再单独下载。

![MiniMax H3 三档量化选择：INT8、INT4 W4A8、NVFP4 的磁盘、显存和内存建议](/images/minimax-h3-tela-guide/tela-h3-quantization.png)

下表的磁盘空间只算 Ref2VA 主模型、Qwen3-VL 32B 编码器和音视频 VAE，不含 LoRA、缓存和成片。显存取自[官方同场测试](https://github.com/sfumato-ai/tela/blob/v0.5.26/README.md)：RTX PRO 6000 Blackwell 生成 3 秒、736×1312 的参考视频。

| 量化 | 一套权重占盘 | 这次测试的峰值显存 | 建议系统内存 |
|---|---:|---:|---:|
| W4A8（INT4） | 约 29.9GB | 17.17GiB | 32GB |
| NVFP4 | 约 31.9GB | 18.15GiB | 32GB |
| INT8（默认） | 约 51.5GB | 23.84GiB | 64GB |

**16GB 显卡也要给视频设显存预算。** 官方用 W4A8 在 RTX 4090 生成 16.82MP 静帧只用了约 13GiB，但上表同一档量化做视频已经超过 16GiB。显存紧张时，先看下文的预算设置。

## 安装 Tela 并检查环境

更新显卡驱动，把 FFmpeg 和 ffprobe 加入 `PATH`。从 [Releases](https://github.com/sfumato-ai/tela/releases) 选择驱动支持的 `cu134`（CUDA 13.4）或 `cu128`（CUDA 12.8）包，例如 `tela-windows-x86_64-cu134.zip` 或 `tela-linux-x86_64-cu134.tar.gz`。解压后把程序目录也加入 `PATH`。

也可用官方脚本自动选包。脚本会直接执行远程代码，运行前先查看内容。

- Windows PowerShell：`irm https://raw.githubusercontent.com/sfumato-ai/tela/main/install.ps1 | iex`
- Linux x86_64：`curl -fsSL https://raw.githubusercontent.com/sfumato-ai/tela/main/install.sh | sh`

运行 `tela --version` 和 `tela doctor`，检查显卡架构、模型目录、内存分配方案和 FFmpeg。还没下载权重时，先处理驱动和 FFmpeg 的报错。

## 下载 W4A8 权重和 Pika LoRA

用 `tela pull --list` 查看配方和保存位置。下面明确指定主模型和编码器的量化：这个版本的 [`--gpu auto` 配方](https://github.com/sfumato-ai/tela/blob/v0.5.26/native/presets/recipes.json) 只为 RTX 30、40 系自动选择 W4A8，RTX 50 系会回到默认的 51.5GB INT8。

```bash
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes
```

默认目录是 `~/.tela/models`。下载完成后，把命令末尾的 `--yes` 换成 `--offline` 再跑一次，按同一配方核对文件。主模型在 `diffusion_models/`，编码器在 `text_encoders/`，音视频 VAE 在 `vae/`。

这套配方还缺换人示例用的 Pika Flex LoRA。到 [Comfy-Org/MiniMax-H3](https://huggingface.co/Comfy-Org/MiniMax-H3) 下载 `pika_h3_flex_ref2va_v1_bf16.safetensors` 放进 `loras/`，或用装好 Python 的 `huggingface-cli` 下载。另留空间给缓存和临时文件。

```bash
huggingface-cli download Comfy-Org/MiniMax-H3 loras/pika_h3_flex_ref2va_v1_bf16.safetensors --local-dir "$HOME/.tela/models"
```

## 用两三秒参考视频检查角色、动作和原声

把角色设定图 `sheet.png`、带原声的参考视频 `guide.mp4` 和提示词文件 `swap_prompt.txt` 放到当前目录。参考视频决定动作、运镜和剪辑节奏，角色图指定换成谁。

提示词按 [MiniMax H3 官方指南](https://huggingface.co/MiniMaxAI/MiniMax-H3) 分六段写：主体定义、画面摘要、保留项分析、详细描述、环境声、配乐描述。把要替换的人物写进主体定义，把不想改变的动作、镜头和背景写进保留项。

下面是 Bash 命令。在 Windows 上可以用 Git Bash 或 WSL；原生 PowerShell 要去掉每行末尾的 `\`，拼成一行。

```bash
# 运行官方 Ref2VA 换人示例
tela render \
  --checkpoint minimax-h3-ref2va-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --quant vae-video-dec=int8 --spark on \
  --lora pika_h3_flex_ref2va_v1_bf16.safetensors:1.0:branch \
  --ref sheet.png:0.92mp --ref guide.mp4 --audio forced --seed 1489 \
  --prompt @swap_prompt.txt -o swap_w4a8.mp4
```

打开 `swap_w4a8.mp4`，先对照人物外观，再找一个转身或切镜的位置，对比原片的动作和声音。`--audio forced` 保留参考视频原声。如果还没出片就在加载 LoRA 时报错，检查最后的 `:branch`：4-bit 预量化权重需要它，INT8 常用的 `:fold` 在这里会报错。

## 显存不足时先改哪一项

出现 OOM，先缩短片段或降低分辨率。还不够，就在 `tela render` 命令里加显存上限，例如 `--vram-budget 8gb`。Tela 会分批载入权重，系统内存也不够时，还需要高速 NVMe 固态盘暂存数据，来回传输会增加等待时间。

官方用全套 INT8 加 `--vram-budget 3gb --ram-budget 8gb` 生成过 8 秒视频。**测试用的是 RTX 4090 和 3090，3GB 是人为设定的预算**，不能据此推断一台只有 3GB 显存、8GB 内存的电脑也能达到同样的速度。

## 只做静帧需要换哪些文件

没有参考视频，只想拿 `face.png` 生成一张人像，可以复用 W4A8 的 `qwen3vl_32b_minimax_h3_int4.safetensors` 编码器。另下两个文件：

- [INT4 仓库](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4) 的 `minimax-h3-image-int4.safetensors` 放进 `diffusion_models/`，不要多套一层 `dit/`。
- [Ostris 2D Image VAE](https://huggingface.co/ostris/ostris_h3_image_vae) 的 `ostris_h3_image_vae_fp16.safetensors`（约 1.11GB）放进 `vae/`。

```bash
tela render \
  --checkpoint minimax-h3-image-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --lora none --image-vae auto \
  --ref face.png:640x768 --size 3552x4736 --seed 303 \
  --prompt "Candid 35mm portrait of the woman from <Picture 1> in a golden-hour marble hallway." \
  -o portrait_16mp.png
```

这里输出约 16.82MP，第一次可把 `--size` 调小。其他版本见 [H3-Image](https://huggingface.co/Comfy-Org/MiniMax-H3-Image) 和 [Blackwell NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)。若要指定视频首尾帧，另下 `minimax-h3-fl2va-int4.safetensors`，按 [CLI 手册](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md) 的 FL2VA 示例运行。

## 什么时候值得装图形界面

只做偶尔几次替换，复用上面的命令，换素材就够了。已经用 ComfyUI 的，可以装官方 [`comfyui/` 插件](https://github.com/sfumato-ai/tela/tree/main/comfyui)，用 `tela serve` 在本机提供 OpenAI 兼容服务。下面三款是第三方项目，安装前请检查脚本和许可。

**想用中文界面管模型、排队出片**，选 [Tela Studio](https://github.com/panxxpan/Tela-H3-Studio)。[v0.5.8](https://github.com/panxxpan/Tela-H3-Studio/releases) 支持 Windows 10/11，Linux 版公测中。把 `studio/`、`run_tela.py` 和启动脚本放进解压后的 Tela 目录，就能扫描已有 ComfyUI 模型。项目要求至少 6GB 显存，建议预留 40GB 磁盘；内存不超过 32GB 时建议把页面文件设为 45～65GB。

**需要把几段视频接起来**，选 [Tela Workspace](https://github.com/mangfufu/tela-workspace)。它能检查切点、处理接缝、对比 RelayVSR 和 SeedVR2 超分结果。解压 [发布包](https://github.com/mangfufu/tela-workspace/releases)，Windows 运行 `start.bat`，Linux 运行 `./start.sh`，浏览器打开 `http://127.0.0.1:17861/`。脚本会补齐引擎和 Python 依赖，权重自备。

![Tela Workspace 中文界面：项目素材库、视频预览与右侧渲染参数](/images/minimax-h3-tela-guide/tela-workspace-zh.webp)

**想保留旧版本，单独重拍某一镜**，选 [Tela WebUI](https://github.com/MarsSovereign/Tela-WebUI)。从上一镜的结尾建一个分支，就能比较两版，不必重算整条视频。它支持 Windows 10/11 和 RTX 30/40/50 系，最低 6GB 显存。把[发布包](https://github.com/MarsSovereign/Tela-WebUI/releases)里的 `studio/`、`run_tela.py` 和启动脚本放到 Tela 目录。

![Tela WebUI 的故事板分支界面：主版本与改拍支线并存](/images/minimax-h3-tela-guide/tela-webui-storyboard.webp)

## 商用前分别核对引擎和权重许可

[Tela 引擎](https://github.com/sfumato-ai/tela/blob/v0.5.26/LICENSE) 用 BUSL-1.1。商业生产用途要核对营收、融资和预算门槛；代客户托管、对外提供通用推理 API 也有限制。

[MiniMax H3 权重许可](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/LICENSE) 另有地域限制，涉及欧盟、英国、韩国和美国。视频与图像模型的商用和托管授权条件不同，部署前按实际使用的模型确认。
