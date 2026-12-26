---
title: "用 Tela 在本地运行 MiniMax H3：按参考视频替换角色并保留原声"
date: 2026-12-25T23:00:00+08:00
summary: "在 NVIDIA 显卡上安装 Tela、选择 Ref2VA 权重，用角色图和一段有声短片试跑。附 W4A8 下载与渲染命令、显存预算、静帧模型和商用许可说明。"
tags: ["AI", "MiniMax H3", "Tela", "本地部署", "量化"]
recommend: 56
cover: "/images/minimax-h3-tela-guide/cover.jpg"
pinned: false
---

想让自己画的角色照着一段实拍视频转身、举手，同时留下原片的敲门声，可以用 MiniMax H3 的 Ref2VA 模型。给它一张角色图、一段参考视频和文字说明，它会参考图里的人物外观、视频里的动作和镜头重新生成画面。

[Tela](https://github.com/sfumato-ai/tela) 是在本机运行 H3 的推理引擎。用它的命令行渲染，不必安装 Python 深度学习框架。引擎和模型分开下载，换角色的例子还要单独准备一个叫 Pika Flex 的 LoRA。只想生成一张照片，装好引擎后直接看[静帧需要的文件](#生成静帧需要哪些文件)，不用先下载视频主模型。

以下按 2026 年 12 月 23 日的 Tela `v0.5.26` 整理。这个版本仍在 beta 阶段。本文未实机渲染，显存、内存和测试数据均来自项目方。

## 按显卡选择 Ref2VA 权重

预编译包支持 RTX 30、40、50 系。RTX 20 系（`sm_75`）要从源码编译，指定 `-DCMAKE_CUDA_ARCHITECTURES=75`。A100（`sm_80`）、AMD 显卡和 Mac 不适用。

同一个模型有不同的量化版本。量化用更少的位数存储每个权重，能减少下载量和加载时占用的显存。**RTX 30、40 系建议先用 W4A8**，主模型和文本编码器都用 4-bit，比默认 INT8 少下约 22GB。RTX 50 系也能用 W4A8，另有 Blackwell 专用的 NVFP4。

![MiniMax H3 三档量化选择：INT8、INT4 W4A8、NVFP4 的磁盘、显存和内存建议](/images/minimax-h3-tela-guide/tela-h3-quantization.png)

下表的磁盘空间只算 Ref2VA 主模型、Qwen3-VL 32B 编码器和音视频 VAE，不含 LoRA、缓存和成片。显存来自[官方同场测试](https://github.com/sfumato-ai/tela/blob/v0.5.26/README.md)，测试卡是 RTX PRO 6000 Blackwell，视频长 3 秒，分辨率 736×1312。

| 量化 | 一套权重占盘 | 这次测试的峰值显存 | 建议系统内存 |
|---|---:|---:|---:|
| W4A8（INT4） | 约 29.9GB | 17.17GiB | 32GB |
| NVFP4 | 约 31.9GB | 18.15GiB | 32GB |
| INT8（默认） | 约 51.5GB | 23.84GiB | 64GB |

如果显卡有 16GB 显存，建议第一次就[设好显存预算](#加载报错或显存不足时怎么改)。官方在 RTX 4090 上用 W4A8 生成一张 16.82MP 静帧用了约 13GiB，但上表同一档量化做视频，峰值已经超过 16GiB。

## 安装 Tela，检查驱动和 FFmpeg

更新显卡驱动，把 FFmpeg 和 ffprobe 加入 `PATH`。从 [Releases](https://github.com/sfumato-ai/tela/releases) 选择驱动支持的 `cu134`（CUDA 13.4）或 `cu128`（CUDA 12.8）包，例如 `tela-windows-x86_64-cu134.zip` 或 `tela-linux-x86_64-cu134.tar.gz`。解压后把程序目录也加入 `PATH`。

也可以用官方安装脚本自动选包。下面两条命令都会直接执行远程代码，先查看与你的系统对应的脚本，再决定是否运行。

- Windows PowerShell：`irm https://raw.githubusercontent.com/sfumato-ai/tela/main/install.ps1 | iex`
- Linux x86_64：`curl -fsSL https://raw.githubusercontent.com/sfumato-ai/tela/main/install.sh | sh`

打开新终端，运行 `tela --version` 确认版本，再用 `tela doctor` 检查显卡架构、模型目录、内存分配方案和 FFmpeg。此时还没有权重，先处理驱动、FFmpeg 和 ffprobe 相关的报错。

## 下载 W4A8 和示例用的 LoRA

用 `tela pull --list` 查看下载配方和保存位置。一套 Ref2VA 配方包括三部分：文本编码器把提示词转成生成条件，主模型根据这些条件和参考素材生成内容，音视频 VAE 负责编解码画面和声音。

下载时明确指定主模型 `dit` 和编码器 `text` 都用 W4A8。这个版本的 [`--gpu auto` 配方](https://github.com/sfumato-ai/tela/blob/v0.5.26/native/presets/recipes.json) 只为 RTX 30、40 系自动选 W4A8，RTX 50 系会回到默认的 51.5GB INT8。

```bash
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes
```

默认目录是 `~/.tela/models`。下载完成后，把命令末尾的 `--yes` 换成 `--offline` 再跑一次，按同一配方核对文件。主模型在 `diffusion_models/`，编码器在 `text_encoders/`，音视频 VAE 在 `vae/`。

LoRA 是叠加在主模型上的附加权重。这条配方不包含示例用的 Pika Flex LoRA。到 [Comfy-Org/MiniMax-H3](https://huggingface.co/Comfy-Org/MiniMax-H3) 下载 `pika_h3_flex_ref2va_v1_bf16.safetensors`，放进模型目录下的 `loras/`。另为缓存和临时文件预留空间。

如果已经安装了 Python 和 `huggingface-cli`，也可以用下面的命令下载同一个文件：

```bash
huggingface-cli download Comfy-Org/MiniMax-H3 loras/pika_h3_flex_ref2va_v1_bf16.safetensors --local-dir "$HOME/.tela/models"
```

## 准备一段能对照动作和声音的短片

第一次只截两三秒。比如用一段固定机位的镜头：一个人先背对镜头，听到两下敲门声，回头举起右手。这样既有明确的动作，也有一个能用来核对时间的声音。把下面三个文件放到运行命令的目录里：

- `sheet.png`：要换进去的角色设定图，例如一名戴红帽、穿蓝外套的角色。
- `guide.mp4`：带原声的参考视频，提供动作、运镜和剪辑节奏。
- `swap_prompt.txt`：提示词，写清哪些地方要换，哪些地方要保留。

按 [MiniMax H3 官方指南](https://huggingface.co/MiniMaxAI/MiniMax-H3) 的六段结构，上面这段镜头可以这样分配信息：

1. **主体定义**：画面中的人换成角色图里戴红帽、穿蓝外套的角色。
2. **画面摘要**：角色听见敲门声，回头举手。
3. **保留项分析**：保留原片的背景、固定机位、人物位置和动作时间。
4. **详细描述**：角色一开始背对镜头，第二声敲门后转头，抬起右手。
5. **环境声**：两下敲门声和屋内的背景声。
6. **配乐描述**：这段参考视频没有配乐。

## 渲染并检查角色、动作和原声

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

这里的 `--audio forced` 指定保留参考视频原声。打开 `swap_w4a8.mp4`，先看角色转身前后是不是都戴着红帽、穿着蓝外套，再把原片和成片停在第二声敲门的位置，比较人物什么时候转头、举手，机位有没有变。声音相同，画面里的动作仍可能提前或落后。

## 加载报错或显存不足时怎么改

**加载 LoRA 就报错**，先检查文件名后面的 `:1.0:branch`。4-bit 预量化权重需要 `:branch`，把 INT8 常用的 `:fold` 写在这里会报错。

**显存不足（OOM）**，可先缩短片段或降低分辨率。如果要保留时长和画幅，就在 `tela render` 命令里加显存上限，例如 `--vram-budget 8gb`。Tela 会分批载入权重。系统内存也不够时，还需要高速 NVMe 固态盘暂存数据，来回传输会增加等待时间。

官方用全套 INT8 加 `--vram-budget 3gb --ram-budget 8gb` 生成过 8 秒视频。**测试用的是 RTX 4090 和 3090，3GB 是人为设定的预算**，不能据此推断一台只有 3GB 显存、8GB 内存的电脑也能达到同样的速度。

## 生成静帧需要哪些文件

根据 `face.png` 生成一张人像，改用 H3-Image。下面的示例需要三份文件，放在 `~/.tela/models` 的不同子目录里：

- 从 [INT4 仓库](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4) 下载编码器 `qwen3vl_32b_minimax_h3_int4.safetensors`，放进 `text_encoders/`。如果已经下过前面的 W4A8 配方，可以直接复用。
- 同一仓库的图像主模型 `minimax-h3-image-int4.safetensors` 放进 `diffusion_models/`，不要多套一层 `dit/`。
- [Ostris 2D Image VAE](https://huggingface.co/ostris/ostris_h3_image_vae) 的 `ostris_h3_image_vae_fp16.safetensors`（约 1.11GB）放进 `vae/`。

```bash
tela render \
  --checkpoint minimax-h3-image-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --lora none --image-vae auto \
  --ref face.png:640x768 --size 3552x4736 --seed 303 \
  --prompt "Candid 35mm portrait of the woman from <Picture 1> in a golden-hour marble hallway." \
  -o portrait_16mp.png
```

这条命令用 `--ref` 指定参考图，`--size 3552x4736` 指定输出约 16.82MP 的 `portrait_16mp.png`，第一次可把 `--size` 调小。其他权重版本见 [H3-Image](https://huggingface.co/Comfy-Org/MiniMax-H3-Image) 和 [Blackwell NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)。

如果目标是生成一段视频，并且已经准备好了开头和结尾两张图，改用 FL2VA。另下 `minimax-h3-fl2va-int4.safetensors`，按 [CLI 手册](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md) 的 FL2VA 示例运行。

## 按剪辑和排队需求选图形界面

偶尔做一次替换，换掉命令引用的素材和提示词即可。已有 ComfyUI 工作流，可以装官方 [`comfyui/` 插件](https://github.com/sfumato-ai/tela/tree/main/comfyui)，用 `tela serve` 在本机提供 OpenAI 兼容服务。下面三款都是第三方项目，安装前请检查脚本和许可。它们标出的最低显存要求不代表每种视频都能按默认设置渲染。

**想用中文界面管模型、排队出片**，选 [Tela Studio](https://github.com/panxxpan/Tela-H3-Studio)。[v0.5.8](https://github.com/panxxpan/Tela-H3-Studio/releases) 支持 Windows 10/11，Linux 版公测中。把 `studio/`、`run_tela.py` 和启动脚本放进解压后的 Tela 目录，就能扫描已有 ComfyUI 模型。项目要求至少 6GB 显存，建议预留 40GB 磁盘；内存不超过 32GB 时建议把页面文件设为 45～65GB。

**需要把几段视频接起来**，选 [Tela Workspace](https://github.com/mangfufu/tela-workspace)。它能检查切点、处理接缝、对比 RelayVSR 和 SeedVR2 超分结果。解压 [发布包](https://github.com/mangfufu/tela-workspace/releases)，Windows 运行 `start.bat`，Linux 运行 `./start.sh`，浏览器打开 `http://127.0.0.1:17861/`。脚本会补齐引擎和 Python 依赖，权重自备。

![Tela Workspace 中文界面：项目素材库、视频预览与右侧渲染参数](/images/minimax-h3-tela-guide/tela-workspace-zh.webp)

**想保留旧版本，单独重拍某一镜**，选 [Tela WebUI](https://github.com/MarsSovereign/Tela-WebUI)。从上一镜的结尾建一个分支，就能比较两版，不必重算整条视频。它支持 Windows 10/11 和 RTX 30/40/50 系，最低 6GB 显存。把[发布包](https://github.com/MarsSovereign/Tela-WebUI/releases)里的 `studio/`、`run_tela.py` 和启动脚本放到 Tela 目录。

![Tela WebUI 的故事板分支界面：主版本与改拍支线并存](/images/minimax-h3-tela-guide/tela-webui-storyboard.webp)

## 部署前分别核对引擎和权重许可

[Tela 引擎](https://github.com/sfumato-ai/tela/blob/v0.5.26/LICENSE) 用 BUSL-1.1。商业生产要合并计算自己和关联方的年营收、累计外部融资和年度运营预算，三项中最高的一项须低于 100 万美元，才符合免费生产授权的财务条件。替达到门槛的客户提供托管，或对外提供与许可方竞争的通用推理 API，还有单独限制。

[MiniMax H3 权重许可](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/LICENSE) 另算。视频和图像模型的社区许可均排除欧盟、英国、韩国和美国，部署前先确认所在地区和服务范围。两个模型要求另行取得书面授权的条件也不同：

- **Ref2VA 和 FL2VA 视频模型**：商业产品与服务年收入超过 2000 万美元时，需事先获得 MiniMax 书面授权。
- **[H3-Image 图像模型](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/licenses/MiniMax-H3-Image-LICENSE.txt)**：本人或关联方的年化收入超过 100 万美元，或向第三方提供托管服务，任一条件成立就需要事先获得书面授权。
