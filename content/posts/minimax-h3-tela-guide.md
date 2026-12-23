---
title: "本地跑 MiniMax H3：用 Tela 绕开节点图，量化选型与 WebUI 全指南"
date: 2026-12-23T23:50:00+08:00
summary: "不想折腾 Python 环境与满屏连线？用 C++/CUDA 原生推理引擎 Tela 在本地跑通 MiniMax H3：涵盖环境体检、权重拉取、INT8 / W4A8 / NVFP4 硬件账本与三款热门 WebUI 对比。"
tags: ["AI", "MiniMax H3", "Tela", "本地部署", "量化"]
cover: "/images/minimax-h3-tela-guide/cover.jpg"
draft: false
pinned: false
---

想在自家显卡上跑 MiniMax H3，又一看到满屏交错的 Python 节点图和依赖报错就头疼？最近冒出来的 **Tela** 算是一条相当清爽的捷径。先纠个常犯的口误：好多人顺嘴把它念成「Tala」，人家正经名字叫 **Tela**（命令行和仓库名都是小写的 `tela`）。

说白了，Tela 是 [sfumato-ai/tela](https://github.com/sfumato-ai/tela) 用纯 C++20 和 CUDA 搓出来的本地推理引擎，它自己是「发动机」，不带「油」——真正干活的模型权重，还得去拉 MiniMax H3 官方或社区做好的量化包。

它最招人喜欢的一点就是**纯粹**：单文件原生二进制，完全不用预装那套娇气的 Python 深度学习全家桶，就能直接出 H3 的音画同步视频和 16.82MP 超清大图；既能敲命令行单跑，也能起一个兼容 OpenAI 协议的常驻服务。当然丑话也得说在前头：整个项目还在一天三更的 beta 狂飙期，再加上 H3 全套权重动辄几十个 GB，指望「几分钟下完双击开玩」还是不太现实。

> **时效说明**：文中数据与版本号核对截至 **2026 年 12 月 23 日**（Tela 引擎为 `v0.5.26`，主流前端 Tela Studio 为 `v0.5.8`）。开源社区迭代极快，具体文件名与参数变动请以各自仓库的 Releases 为准。

## 懒人先看牌桌：你的显卡该拉哪一档？

- **RTX 30 / 40 系主力卡（16～24GB 显存）**：闭眼选 **INT4 · W4A8**（连带那颗 32B 的 Qwen3-VL 文本编码器一块儿用 4-bit）。体积砍掉近一半，画质和兼容性最甜点。
- **RTX 50 系（Blackwell 架构）**：可以尝鲜独占的原生 **NVFP4**，当然跑 W4A8 也毫无压力；要是手头是 16GB 显存的型号，渲染长视频时记得手动加上显存预算参数兜底。
- **24GB 大显存 + 64GB 内存富余党**：懒得琢磨量化损耗的话，直接留用默认的 **INT8**；或者只把最吃内存的文本编码器换成 INT4 给系统松松绑。
- **8GB 及以下小显存**：官方确实秀过压到 3GB 显存硬跑的极限流式方案，但那得拿海量系统内存、巨型虚拟内存页面文件和高速 NVMe 固态的疯狂读写去换时间——能跑通图个乐，真谈不上日常生产力。

## 第一关：装引擎与硬件体检

### 先摸清自家机器底细

- **只认 N 卡（NVIDIA CUDA）**：官方打好的预编译包直接覆盖了 RTX 30 系（`sm_86`）、40 系（`sm_89`）以及 50 系 Blackwell（`sm_120`），提供 `cu134`（CUDA 13）和 `cu128`（CUDA 12.8）两套构建。
- **老卡与异构避坑**：**RTX 20 系（Turing `sm_75`）** 没塞进通用预编译 fatbin 里，得自己拉源码加 `-DCMAKE_CUDA_ARCHITECTURES=75` 现编；计算卡里的 **A100（`sm_80`）明确不支持**；A 卡和 Mac 用户就不用折腾了。
- **外围依赖极简**：显卡驱动更到能跑对应 CUDA 的版本，再把 **FFmpeg / ffprobe** 塞进系统环境变量 `PATH` 里就齐活了。推理全程不沾 Python；只有你习惯用 `huggingface-cli` 拉模型时才用得上 Python——嫌麻烦的话，直接用 Tela 自带的 `tela pull` 连这一步都能省掉。

### 必备书签

- 引擎主仓库与文档：[https://github.com/sfumato-ai/tela](https://github.com/sfumato-ai/tela)
- 预编译包下载（Releases）：[https://github.com/sfumato-ai/tela/releases](https://github.com/sfumato-ai/tela/releases)
- CLI 参数、服务端与提示词手册：[https://github.com/sfumato-ai/tela/blob/main/docs/cli.md](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md)
- INT4 量化权重仓：[https://huggingface.co/sfumato-ai/MiniMax-H3-INT4](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4)
- Blackwell 专属 NVFP4 权重仓：[https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)

### 一行命令装好并跑体检

Windows 下开 PowerShell 贴这一句：

```powershell
irm https://raw.githubusercontent.com/sfumato-ai/tela/main/install.ps1 | iex
```

Linux x86_64 终端贴这一句：

```bash
curl -fsSL https://raw.githubusercontent.com/sfumato-ai/tela/main/install.sh | sh
```

脚本会自动挑对口的 CUDA 预编译包拉下来，落地后顺手替你跑一遍 `tela doctor`。要是你不放心在线脚本、偏爱手装，直接去 Releases 拖 `tela-windows-x86_64-cu134.zip`（或 `cu128`）/ `tela-linux-x86_64-cu134.tar.gz`，解压后把目录添进 `PATH` 效果完全一样。平时换了驱动或搬了目录，随时敲两句复查：

```bash
tela doctor
tela --version
```

`doctor` 这步千万别省——它会把显卡架构代号、模型存放路径、内存驻留策略以及 FFmpeg 能不能调通挨个验一遍。先把绿灯看齐了再去拖那几十 GB 的大权重，能少走太多冤枉路。

## 第二关：把几十 GB 的 H3 权重搬回家

Tela 默认认 `~/.tela/models` 当模型大本营，里头按职责分了五个抽屉：

```text
~/.tela/models/
├── diffusion_models/   DiT 生成主模型
├── text_encoders/      Qwen3-VL 32B 文本编码器
├── vae/                视频 / 音频 / 2D 静帧各自的 VAE
├── loras/              提速与画风 LoRA
└── refmods/            可复用的参考特征模块（按需）
```

> 小提示：后头贴的多行长命令用了 Bash 的反斜杠 `\` 折行；如果你在 Windows 原生 PowerShell 里跑，要么把反斜杠删掉拼成一行，要么切到 Git Bash / WSL 里粘贴。下面紧接着的两句 `tela pull` 本身就是单行，哪儿都能直接敲。

### 最省心的拉法：直接 `tela pull`

```bash
tela pull --list
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes
```

第一句会给你列张清单，把内置配方从哪个仓库拉、存到哪、SHA-256 是多少、占多少字节写得明明白白；第二句则会一口气把 **W4A8 版 Ref2VA 主模型、INT4 版 Qwen3-VL 32B 编码器，外加视频与音频双 VAE** 全套拉回对应抽屉，边下边核对 LFS 哈希。未下完的文件会挂着 `.part` 后缀，校验过了才原子改名转正——半路断网了直接重敲同一句就能续上。

不过要注意两点现阶段的细节：

1. **内置配方只管 Ref2VA 核心栈**：如果你想玩纯文生视频 / 首尾帧控制的 **FL2VA**、直出 16.82MP 大图的 **H3-Image**，或者挂载加速 LoRA，还得自己动手补几块拼图——比如把 `minimax-h3-fl2va-int4.safetensors`、`minimax-h3-image-int4.safetensors` 丢进 `diffusion_models/`，把 `qwen3vl_32b_minimax_h3_int4.safetensors` 放进 `text_encoders/`，玩静帧再给 `vae/` 添一颗 Ostris 的 2D Image VAE。**特别留神**：直接去 Hugging Face 网页或 CLI 拖下来的文件，外头常常套着一层 `dit/` 文件夹前缀，落盘后一定要手动挪进 Tela 认准的那几个子目录，原封不动扔进去是扫不到的。
2. **别盲信自动档 `--gpu auto`**：目前 `pull` 里的自动匹配只给 RTX 30/40 系（Ampere / Ada）做好了向 W4A8 的映射，遇到 RTX 50 系 Blackwell 反而因为没配映射表而傻傻退回 50 多 GB 的默认 INT8。想省硬盘，老老实实像上面那样手写 `--quant` 最稳妥。

### 各路权重仓库指路

- Comfy-Org 官方汇总仓（含 INT8 / BF16、编码器、双 VAE 与加速 LoRA）：[https://huggingface.co/Comfy-Org/MiniMax-H3](https://huggingface.co/Comfy-Org/MiniMax-H3)
- INT4 量化仓（Ref2VA / FL2VA / H3-Image 三颗 DiT + 14.73GB 编码器）：[https://huggingface.co/sfumato-ai/MiniMax-H3-INT4](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4)
- NVFP4 量化仓（Blackwell 专用三颗 DiT）：[https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4](https://huggingface.co/sfumato-ai/MiniMax-H3-NVFP4)
- H3-Image 官方权重仓：[https://huggingface.co/Comfy-Org/MiniMax-H3-Image](https://huggingface.co/Comfy-Org/MiniMax-H3-Image)
- Ostris 2D 静帧专用 VAE（强烈推荐，约 1.11GB）：[https://huggingface.co/ostris/ostris_h3_image_vae](https://huggingface.co/ostris/ostris_h3_image_vae)
- MiniMax H3 原始母仓与提示词写法指南：[https://huggingface.co/MiniMaxAI/MiniMax-H3](https://huggingface.co/MiniMaxAI/MiniMax-H3)

要是你习惯敲 `huggingface-cli download ... --local-dir` 自己拖，**千万给硬盘留出双倍以上的缓冲空间**：HF CLI 默认的缓存机制加上临时 `.part` 文件，下载高峰期吃掉的容量常常直接翻番。没特殊癖好的话，用 `tela pull` 或者后面几款 WebUI 内置的模型管家直落目标目录要清爽得多。

## 算笔硬件账：INT8、W4A8 与 NVFP4 到底吃多少资源？

![MiniMax H3 三档量化选择：INT8、INT4 W4A8、NVFP4 的磁盘、显存和内存建议](/images/minimax-h3-tela-guide/tela-h3-quantization.png)

看表之前先对齐单位口径：**硬盘体积按十进制 GB 算，显存水位按二进制 GiB 算**。底下列的硬盘占用只算**单套 Ref2VA 视频最小闭环**（一颗 DiT + 一颗 32B 编码器 + 视音频双 VAE），没把 FL2VA、静帧模型、LoRA 和你跑出来的成片算进去。显存峰值引自官方在 RTX 4090 / RTX PRO 6000 上公开的基准测试，换了分辨率和帧数肯定会浮动；系统内存建议则是把编码器驻留和显存溢出卸载都算进去后的「舒心线」。

| 量化档位 | 单套 Ref2VA 占盘 | 官方实测显存水位与推荐显卡 | 系统内存建议 | 一句话定位 |
|---|---:|---|---|---|
| **INT8（默认）** | **约 51.5GB** | PRO 6000 跑 3 秒视频约 23.84GiB；24GB 卡刚好全塞下，再小就得开流式预算 | **建议 64GB**（32GB 得靠卸载或大虚拟内存顶着） | 画质参考系，不折腾量化的省心之选 |
| **INT4 · W4A8** | **约 29.9GB** | 4090 出 16.82MP 大图约 13.0GiB；PRO 6000 跑 3 秒视频约 17.17GiB。**16GB 加预算能跑，24GB 游刃有余** | **建议 32GB**（16GB 也能苟，得配预算和页面文件） | **30 / 40 系绝对主力**，50 系亦通吃，体积近乎腰斩 |
| **NVFP4** | **约 31.9GB** | 16.82MP 大图约 14GiB；3 秒视频约 18GiB。**16GB 需挂预算，24GB+ 最舒坦** | **建议 32GB**（16GB 需配合显存预算） | **RTX 50 / Blackwell 专属玩具**，吃满原生 FP4 低延迟红利 |

把这几个总数的账单拆开看就更直观了：

- **INT8 账单**：Ref2VA 主模型 20.97GB + INT8 编码器 27.14GB + 视频 VAE 2.81GB + 音频 VAE 0.605GB ≈ **51.53GB**。往后你每多装一颗同精度的 FL2VA 或 H3-Image 主模型，硬盘就得多划出去 21GB 左右。
- **INT4 W4A8 账单**：主模型瘦身到 11.77GB + INT4 编码器 14.73GB + 同款双 VAE ≈ **29.91GB**。**划个极易报错的重点**：在预量化的 4-bit 权重上挂 LoRA，后缀必须写成 `:branch`（而 INT8 上大伙习惯写 `:fold`），写错了直接罢工。
- **NVFP4 账单**：主模型 12.83GB + 官方 NVFP4-AWQ 编码器 15.69GB + 同款双 VAE ≈ **31.93GB**。个头比 W4A8 稍微胖一圈，换来的是 Blackwell 硬件级 FP4 加速通道；追求画质细节可以切 `--quant dit=nvfp4a8`，想再榨一点速度还能把注意力层也压下去（`--quant attn=fp4`）。
- **双修党的硬盘警告**：虽说 W4A8 把显存门槛打下来了一大截，落到盘上照样是三十来个 GB 的大家伙。要是你想留一套 INT8 一套 INT4 对比画质，先低头看看固态硬盘还剩没有百来个 GB 的富裕。

### 小显存硬跑到底是什么体验？

官方仓库里确实晒过拿全套 **INT8** 挂上 `--vram-budget 3gb --ram-budget 8gb` 憋出 8 秒视频的战绩。背后的路数也不神秘：把庞大的 DiT、文本编码器和 VAE 切成碎块轮流往显存里倒腾，内存也装不下时干脆走 NVMe 的 `O_DIRECT` 直通通道拿高速固态当临时显存使。

但物理定律不会骗人——每一次跨总线搬运和落盘吞吐都是在拿时间换空间，出片速度跟 24GB 全驻留根本不在一个次元。所以平时正经玩还是尽量照着上表留足余量；真撞上爆显存（OOM），先老实缩一点分辨率和秒数，或者加上 `--vram-budget` 限流，别一上来就怀疑人生。

## 第三关：亲手跑出第一条片子

权重落袋之后，最稳的开荒姿势是跟着官方的 W4A8 最小闭环跑一轮。假定你手头已经备好了三样素材：角色设定图 `sheet.png`、提供动作参考的实拍短片 `guide.mp4`，外加写好提示词的文本文件 `swap_prompt.txt`：

```bash
# 1. 先做最后一次体检（确保 ffmpeg / ffprobe 已在 PATH 中）
tela doctor

# 2. 拉齐 W4A8 视频核心栈（约 29.9GB）
tela pull ref2va --quant dit=w4a8 --quant text=w4a8 --yes

# 3. 补一颗官方示例用到的 Pika Flex 提速 LoRA（内置 pull 配方没打包它）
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

拆解一下这串参数在干嘛：`--ref guide.mp4` 负责喂给模型人物动作、运镜轨迹与剪辑节奏，`sheet.png` 告诉它把里头的人换成谁，而 `--audio forced` 则把原参考片里的声音原封不动保下来。这里有个新手极容易踩的软坑：**`Ref2VA` 非常吃提示词的结构**——要是你偷懒只塞半句大白话，模型十有八九会偷懒把参考视频原样描一遍交差；照着官方推荐的「六段式八股」（主体定义、画面摘要、保留项分析、细节铺陈、环境底噪、配乐描述）写全了，换人效果才会脱胎换骨。

要是手头一时半会儿没合适的参考视频，只想先出一张静态大图验验成色，走 H3-Image 的 INT4 路线更快。提前把 `minimax-h3-image-int4.safetensors` 和 Ostris 那颗 `ostris_h3_image_vae_fp16.safetensors` 归置到位，敲下面这句就行：

```bash
tela render \
  --checkpoint minimax-h3-image-int4.safetensors \
  --quant dit=w4a8 --quant text=w4a8 --lora none --image-vae auto \
  --ref face.png:640x768 --size 3552x4736 --seed 303 \
  --prompt "Candid 35mm portrait of the woman from <Picture 1> in a golden-hour marble hallway." \
  -o portrait_16mp.png
```

头一回点火千万别贪大求全，先拿低分辨率小图或两三秒的短片探探路，摸清自家显卡的耗时脾气再往上加码。要是打算把引擎挂在后台给别的工具调，敲 `tela serve` 就能起一个 OpenAI 兼容的接口服；更多花式参数组合，去翻官方 [CLI 手册](https://github.com/sfumato-ai/tela/blob/main/docs/cli.md) 里的 Recipes 章节最解渴。

## 懒得敲命令行？三款热门社区 WebUI 怎么选

先叠个甲：底下聊的这三套界面全是社区用爱发电的第三方作品，**跟 Tela 官方团队没有隶属绑定关系**。它们干的是「管家兼中控台」的活儿——替你可视化管模型、点选参数、排任务队列、防爆显存，但底层的 `tela` 引擎和几十 GB 权重还是得按规矩备好；部分启动脚本带了一键补齐运行库或模型的功能，双击前花半分钟扫一眼脚本内容与开源协议总是没错的。

### 1. Tela Studio（综合完成度最高，新手首选）

[panxxpan/Tela-H3-Studio](https://github.com/panxxpan/Tela-H3-Studio) 是眼下社区里人气最旺、更版最勤快的图形前端（写稿时已更到 `v0.5.8`）。它相当于给冷冰冰的命令行套上了一整座本地创作工坊，自带简中、繁中与英文界面，还贴心地拆出了 **Beginner（新手） / Pro（专业）** 两套面板。

- **功能全乎**：角色替换、FL2VA 首尾帧视频、超清静帧、多镜分镜、局部重绘、尾帧续拍、任务队列以及可视化「模型管家」一应俱全。
- **不占双份硬盘**：设置里指一下你原有的 ComfyUI 模型目录，它就能只读扫描直接复用，省得把几十 GB 文件拷来拷去；多卡机器也能用 `--device` 点名让哪张卡干活。
- **硬件门槛**：支持 Windows 10/11 与 Linux（公测），N 卡 **6GB 显存起步**（预编译包同样认 30/40/50 系，20 系得自己编引擎）。官方建议硬盘至少留出 **40GB+**，内存要是只有 32GB 或更小，最好手动划出 45～65GB 的虚拟内存页面文件防崩。
- **怎么装**：它仓库里只放了纯前端壳子。先把官方 Tela 预编译包解压好，再把 Studio 的 `studio/` 目录、`run_tela.py` 和启动脚本丢进同一个文件夹，双击跑起来后进「模型管家」扫盘或在线拉权重就妥了。

如果你主力玩角色替换、出静帧和排简单分镜，又想在 Windows 上要个省心的中文向导，从它起步最稳。

直达：[GitHub 仓库](https://github.com/panxxpan/Tela-H3-Studio) · [Releases 下载](https://github.com/panxxpan/Tela-H3-Studio/releases)

### 2. Tela Workspace（长片剪辑、修接缝与超分对比利器）

[mangfufu/tela-workspace](https://github.com/mangfufu/tela-workspace) 已经被 Tela 官方 README 翻牌收录进社区推荐清单，挂着宽松的 Apache-2.0 协议，通吃 Windows、Linux、WSL2 乃至无头服务器（headless）部署。把 Release 包拖下来解压，Windows 双击 `start.bat`、Linux 跑 `./start.sh`，脚本会自动帮你把 Tela 引擎本体和 Python 胶水依赖补齐（模型权重照例自备），跑起来后浏览器直奔 `http://127.0.0.1:17861/` 即可。

![Tela Workspace 中文界面：项目素材库、视频预览与右侧渲染参数](/images/minimax-h3-tela-guide/tela-workspace-zh.webp)

它真正的杀手锏在**多镜头后期衔接**：按段切片渲染、前后段重叠运动延续、智能找切点、过渡接缝抹平、运动引导调色，甚至内建了 RelayVSR / SeedVR2 超分放大后的同屏拉帘对比。同样支持零拷贝借用 ComfyUI 模型库，还顺手暴露了本地 MCP 端口方便接 AI Agent 自动化跑批。你要是不满足于单抽三五秒素材，而是想正经拼一条连贯短片，这套工作台会非常趁手。

直达：[GitHub 仓库](https://github.com/mangfufu/tela-workspace) · [Releases 下载](https://github.com/mangfufu/tela-workspace/releases)

### 3. Tela WebUI（主打树状分支的故事板重拍）

[MarsSovereign/Tela-WebUI](https://github.com/MarsSovereign/Tela-WebUI) 同样躺在官方 README 的收录名单里。它早先是从 Tela Studio `v0.5.1` 分叉出来的，如今已经独立长出了自己的脾气——核心卖点是一棵**可随时分叉的长视频故事板树**：拍长片时要是第三镜动作崩了，直接从第二镜末尾劈出一根新树枝重抽，既不会覆盖老版本，也不用傻乎乎把整条长片推倒重算。

![Tela WebUI 的故事板分支界面：主版本与改拍支线并存](/images/minimax-h3-tela-guide/tela-webui-storyboard.webp)

门槛同样标在 **6GB 显存**，内置了 8 / 12 / 16GB 三档省心内存预设；装法跟 Studio 如出一辙，把 `studio/`、`run_tela.py` 和启动脚本塞进官方 Tela 目录就行，不过目前只照顾 Windows 10/11 加 RTX 30/40/50 系显卡。简单说：冲着「多段续拍 + 随时悔棋开支线」去的选它；图模型管家全面、紧跟上游最新特性的，还是回看上面的 Tela Studio。

直达：[GitHub 仓库](https://github.com/MarsSovereign/Tela-WebUI) · [Releases 下载](https://github.com/MarsSovereign/Tela-WebUI/releases)

> **老 ComfyUI 玩家留步**：其实也不用跟原来的工作流一刀两断——Tela 官方仓库自带了一个极轻量的 [`comfyui/` 插件目录](https://github.com/sfumato-ai/tela/tree/main/comfyui)，装上后能直接把画布里的 H3 推理活儿甩给本机后台的 `tela serve` 跑，既有原生 C++ 的爽快，又不耽误你接前后的老节点。

## 看看上限在哪：官方 Showcase 精选样片

底下挑的几支样片全部出自引擎作者维护的公开数据集 [sfumato-ai/tela-showcase](https://huggingface.co/datasets/sfumato-ai/tela-showcase)（非我本机跑出）。人家测的时候主力卡是 RTX 4090 乃至租来的 RTX PRO 6000，每条片子的采样步数、帧数和提示词精细度也不一样，看个能力边界就好，别直接跟自家小显存的耗时硬比：

- **[单张立绘驱动 5.17 秒全身动作（W4A8）](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/videos/dama_steps5s_w4a8.mp4)**：把二次元插画姑娘无缝塞进真人实拍动作里，连音轨一块儿留住。一眼就能看懂 Ref2VA 是干嘛的，还能顺手跟同目录的 INT8 原版对比看看 4-bit 到底丢没丢细节。
- **[双参考视频、多角色咖啡馆对戏](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/multi-video/cara_and_dama_cafe_out.mp4)**：同时喂进去两段动作参考和两套人设，演示双人同框交互与口型对白同步，已经有点微型虚拟剧组的意思了。
- **[FL2VA 首尾帧脑补过渡](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/videos/fl2va_first_last_ugc.mp4)**：只给第一帧和最后一帧，中间怎么运镜、发什么声全交由模型自己圆回来，拿来做创意转场或无缝循环壁纸是一绝。
- **[15 秒长镜头窗口续写与显存预热](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/warmup/dama_15s_warmup4_5.mp4)**：展示怎么靠滑动窗口把单镜头一路续到十五秒，同时把显存水位稳稳摁住不炸。
- **[6GB 显存预算硬跑 8 秒换人](https://huggingface.co/datasets/sfumato-ai/tela-showcase/blob/main/vram_3gb/cara_8s_6gb.mp4)**：低显存流式模式的活教材。成片画质能打消不少顾虑，至于背后多熬了多少读盘时间，心里有数就行。
- **[去官方 Showcase 翻全集](https://huggingface.co/datasets/sfumato-ai/tela-showcase/tree/main)**：仓库里还躺着 16.82MP 超清人像、分镜、局部重绘和超分对比等一众原片。

## 商用前先踩一脚刹车：协议与合规红线

**先说引擎：Tela 不是 MIT / Apache 那种随便白嫖商用的宽松开源。** 它挂的是 **BUSL-1.1** 协议——自己玩、搞科研、公司内部技术摸底，或者年营收 / 融资额没过 100 万美元的小团队商用，统统免费放行；但凡跨过了百万美元这道坎、想包一层壳对外卖托管推理 API，或者找作者定制底层 CUDA / Blackwell 内核，都得正经去谈商业授权。况且官方也把话挑明了：v1.0 正式版落地前全是 beta，更版偶尔带出点新 bug 纯属正常。

**再说权重：模型本身还背着另一套紧箍咒。** MiniMax H3 走的是专属社区许可，模型卡上白纸黑字列着地域限制条款（涉及欧盟、英国、韩国、美国等司法辖区，动用前需核实是否有额外授权），对对外提供托管服务及超额营收同样卡了门槛。咱这篇纯粹是玩家视角的技术折腾笔记，不构成任何法律建议；真打算搬进公司业务线或上线赚钱的产品里，务必先把 [INT4 权重仓里的 LICENSE 原文](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/LICENSE) 逐条啃透、找法务把好关。

---

最后收束成一条最不折腾的开荒路线：**先敲 `tela doctor` 把环境绿灯凑齐 → 对号入座拉一套最小权重（30/40 系拿 W4A8，50 系尝鲜 NVFP4，24G 显存配 64G 内存直接留 INT8） → 命令行跑通第一支三秒短片**。等底子确定稳了，再挑顺眼的 WebUI 往上叠分镜和长片，一步一个脚印最舒坦。
