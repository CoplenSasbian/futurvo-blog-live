---
title: "用 Strata 运行本地模型并接入 OpenCode，验证对话和工具调用"
date: 2026-12-24T20:00:00+08:00
summary: "从选模型、启动服务到写入 OpenCode 配置，分别检查普通问答和工具调用。附 12GB 显卡搭配 32GB 内存运行 Qwen4 Compact、Balanced 的速度与占用实测。"
tags:
  - AI
  - Strata
  - 本地部署
  - 大模型
  - GGUF
recommend: 36
cover: /images/strata-local-llm-guide/cover.svg
pinned: false
---

想让 OpenCode 帮你解释项目里的代码，可以让它把请求发给自己电脑上的模型。[Strata](https://github.com/Niko1221/Strata) 负责按显卡下载推理引擎、加载模型，再通过兼容 OpenAI 和 Anthropic 的接口接收请求。你不必手动配置 Python 和 CUDA。

在聊天框里贴一段代码，模型只要能读懂并回答就够了。让 OpenCode 自己去项目里找文件，还多了一步：模型得按约定告诉 OpenCode 要调用哪个工具、传什么参数，OpenCode 才能在权限允许时执行并把结果交回模型。接入时要分开检查**能否对话**和**能否调用工具**，通过后再改 OpenCode 配置。

![Strata 的入口、引擎、模型、硬件后端和本地 API 层次](/images/strata-local-llm-guide/local-stack.svg)

安装和接入步骤依据 2026 年 12 月 24 日的 [v0.2.41 版本说明](https://github.com/Niko1221/Strata/blob/v0.2.41/README.md)。文末是 2026-12-26 补测的 Qwen4-35B-A3B，实测使用的终端和引擎版本单独列出。

## 选择桌面版或终端版

先确认硬件支持。Windows 和 Linux 支持 RTX 20～50 系、部分 GTX 10、P40、V100、AMD RDNA 2～4、Ryzen AI Max 和 Intel Arc B 系列。Mac 需要 Apple Silicon M1 或更新机型。具体型号与 DGX Spark 的安装要求见版本说明。

只想聊天或粘贴代码提问，到 [Strata Releases](https://github.com/Niko1221/Strata/releases/latest) 下载桌面版。Windows x64 选 `setup.exe`，Linux x86_64 选 `AppImage`，Mac 选 `arm64.dmg`。首次打开保持联网，等引擎下载完成，再从目录里选模型。

准备接入 OpenCode，建议用终端版，方便查看服务状态和最近收到的请求。下面的命令会下载并执行最新安装脚本，版本可能与文中的不同。请先检查对应平台的官方脚本内容，确认可信后再运行，不要使用来源不明的整合包。

**Linux / macOS**

```sh
curl -fsSL --connect-timeout 15 --max-time 120 https://github.com/Niko1221/Strata/releases/latest/download/install.sh -o install.sh && sh install.sh
```

**Windows PowerShell**

```powershell
irm -TimeoutSec 120 https://github.com/Niko1221/Strata/releases/latest/download/install.ps1 | iex
```

Windows 安装完成后新开一个终端。运行 `strata launch`，按提示选择模型、上下文长度和并发数。先用短文本问答试运行，可以把上下文设为 4096、并发设为 1。接入编程工具后，工具说明和文件内容也会占用上下文，需要按实际请求长度调整。只在本机使用，访问范围选 `127.0.0.1`。

## 给模型和编程工具留出内存

选模型时，除了看显卡型号，还要看下载大小和运行时剩余的系统内存。以 12 GiB 显卡为例，下面三种选择需要的空间差别很大。

**用 GGUF 格式的模型读代码**，可以从 Meta Muse-Glimmer 1.5 30B 的 `IQ2_XS` 开始。权重 10.23 GiB，假设显存全空，放进去还剩 1.77 GiB。换成 11.76 GiB 的 `IQ3_XXS` 就只剩 0.24 GiB，桌面显示、引擎和上下文缓存还没算进去。低比特量化可能影响回答质量，换档时最好用同一道题比较。

**要用 Qwen4-35B-A3B**，12–16GB 显卡建议先试 Compact。文末实测的 12GB 显卡加 32GB 内存能启动 Compact 和 Balanced，但在 Balanced 运行期间，系统可用余量一度只剩约 0.37 GiB。还要开编辑器和编程工具时，我会选 Compact。

**想跑 DeepSeek-V4.1-Flash-1214**，先对照 [模型选型表](https://github.com/Niko1221/Strata/blob/main/docs/MODELS.md) 查看可用内存。它最小的 `IQ1_S` 也有 96.71 GiB。即便显卡的 12 GiB 全给模型，仍有 84.71 GiB 放不进去。Strata 会把常用的专家权重留在显存，其余借用系统内存。内存也不够时，反复读盘会拖慢响应。

## 先检查服务，再写入 OpenCode 配置

保持模型服务运行，另开终端执行 `strata connect`，可以查看 Claude Code、Codex CLI、OpenCode 等工具的接入方式。以 OpenCode 为例，第一条命令查看服务地址、模型名和上下文长度，第二条模拟一次提示和一次工具调用：

```sh
strata connect opencode
strata connect opencode --check --output json
```

看 JSON 里的 `ok`。[两项检查](https://github.com/Niko1221/Strata/blob/v0.2.41/docs/TERMINAL_LAUNCH.md#connect-your-apps-strata-connect)都通过，它才会是 `true`。

- 连普通对话都不通，执行 `strata launch --status`，核对服务是否在运行、地址和端口是否与刚才看到的一致。
- 能对话，工具调用却失败，查看 `checks` 里失败项的 `detail`。先处理那项错误，再重新检查。
- 两项都通过，执行 `strata connect opencode --write`。确认后，Strata 会备份原配置并写入新设置。

### 在 OpenCode 里验证文件读取

在 OpenCode 里选好刚接入的模型。先贴一段你熟悉的函数，问「输入为空时返回什么？请指出决定结果的那行代码。」再打开一个可以让工具读取的测试项目，换个问题：「请读取 `main.py`，找出调用 `parse_config` 的地方，只列文件名和调用语句，不要修改文件。」把文件名和函数名换成项目里的实际名称。

在 Strata 监控界面按 `1`，查看最近请求。如果能找到刚才的提问，就能确认请求到达了这台电脑上的服务。第二个问题还要在 OpenCode 里检查是否真的调用了读取工具，并把回答中的调用语句与源文件核对。

比较两次请求的首字等待时间、生成速度和内存占用。按 `q` 退出监控；还要用 OpenCode 就让模型留在后台，用完执行 `strata launch --stop` 释放显存。

## 本机实测：Qwen4 Compact 和 Balanced

2026-12-26，我在同一台电脑上用两份 Qwen4 权重做了文本问答。测试环境是 Windows 11 专业版 Insider Preview 26H2（Build 26340）、Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存（31.16 GiB 可用）、RTX 3080 Ti 12 GB。Strata 终端版本为 0.1.78，引擎是 q4_lite 0.1.77（CUDA）。

`strata-engine/Qwen4-35B-A3B-Strata` 的 Compact 和 Balanced 各有一份 `.strata` 主模型，共用 PLE-Q4 表。PLE-Q4 和 Compact 主模型从 ModelScope 镜像下载，SHA-256 与 Strata 固定值一致。启动时用本地空 feed 跳过引擎更新检查，沿用已安装的引擎。

两次都设为 4096 上下文。Vision 和 MTP 没下载，用 `--vision off --mtp off` 关闭。下面是 Compact 的启动命令，路径是本机示例。多行命令用 Windows 命令提示符（`cmd.exe`）的 `^` 续行，`--no-tui` 关闭了交互监控界面：

```bat
strata launch --model-path "D:\h3\strata-data\models\qwen4-35b-a3b\Qwen4-35B-A3B-Compact.strata" ^
  --data-dir "D:\h3\strata-data" --context 4096 --vision off --mtp off ^
  --no-tui --yes --port 8080
```

![Strata 运行 Qwen4-35B-A3B Compact：回答 MoE 是什么，Prompt 214.7 tok/s，Generation 119.3 tok/s，GPU 11.29 GiB，RAM 22.46 GiB](/images/strata-local-llm-guide/strata-compact-terminal.png)

*本机运行截图。Compact 回答「什么是 MoE？请用一句话回答。」，底部是本次请求的 Prompt / Generation 速度和采样到的 GPU、内存占用。*

![Strata 运行 Qwen4-35B-A3B Balanced：回答 MoE 是什么，Prompt 150.4 tok/s，Generation 56.6 tok/s，GPU 11.26 GiB，RAM 30.79 GiB](/images/strata-local-llm-guide/strata-terminal.png)

*本机运行截图。Balanced 回答同一个问题，速度更低，系统内存已用到 30.79 GiB / 31.16 GiB。*

| 指标 | Compact | Balanced |
| --- | ---: | ---: |
| 主模型文件 | 10.70 GiB | 21.08 GiB |
| PLE-Q4 表 | 10.73 GiB | 10.73 GiB |
| 磁盘合计 | 21.43 GiB | 31.81 GiB |
| 首次启动（含文件校验） | 79.9 s | 161.8 s |
| 引擎加载 | 约 30–45 s | 约 90 s |
| 生成速度（256 / 512 tokens） | 111.9 / 113.1 t/s | 46.1 t/s（256 tokens） |
| 生成速度（短回答 33–64 tokens） | 91.4–119.3 t/s | 48.0–63.3 t/s |
| 填充速度（长 prompt） | 1841.8 t/s（3943 tokens） | 562.0 t/s（1864 tokens） |
| 填充速度（短 prompt 29–40 tokens） | 101.0–214.7 t/s | 69.5–150.4 t/s |
| GPU 显存（采样） | 11.19–11.29 GiB / 12.00 GiB | 11.16–11.26 GiB / 12.00 GiB |
| 系统内存已用（采样） | 21.55–22.46 GiB / 31.16 GiB | 30.53–30.79 GiB / 31.16 GiB |
| 进程工作集 | 13,749.5 MB | 11,498.7–12,682.6 MB |
| 进程私有内存 | 12,862.8 MB | 23,263.8 MB |

两档的显存占用都在 11.2 GiB 左右，差别主要出在系统内存。Compact 运行时整机已用约 22 GiB，Balanced 则用了 30.5–30.8 GiB，接近系统可用的 31.16 GiB。表里的进程工作集、私有内存和整机已用内存统计范围不同，不能相加。

速度取自 Strata 返回的 `timings`。填充速度（`prompt_per_second`）指处理输入的速度，生成速度（`predicted_per_second`）指逐个输出 token 的速度。短提示受固定开销影响较大，29–40 个 token 时两档的填充速度只有约 69–215 t/s。长提示（1864–3943 个 token）下，Compact 约 1842 t/s，Balanced 约 562 t/s。两次输入长度不同，不能当成同一道题的速度对比。

比较生成速度时要留意回答长度。Compact 生成 256 和 512 个 token 时约为 112–113 t/s，Balanced 有约 46–49 t/s 的记录，截图里的短回答则达到了 56.6 t/s。两次中文提示下，Balanced 还出现了答非所问的拒答，Compact 的几次回答正常。样本太少，无法确定原因是采样、量化还是其他差异。

这次只测了 Qwen4 文本问答，没测视觉、MTP、长上下文、并发或 OpenCode 完成整项编程任务的表现。Muse-Glimmer 30B IQ2_XS 没有下载，DeepSeek-V4.1-Flash-1214 也没有实测。

### 与同一台电脑上的 llama.cpp 记录对照

在 [llama.cpp 运行 Qwen4 的记录](/page/64e4271bc7e2.html)里，同一台机器用的是 2-bit `UD-IQ2_XXS`、Vulkan 后端、20 层放到显卡、4096 上下文。冷启动 78 s（Prompt 1.4 / Generation 7.4 t/s），热缓存 17.4 s（11.0 / 15.7 t/s），终端重跑 27.6 / 19.7 t/s。进程工作集 8.5–9.3 GB，私有内存 6.9–7.3 GB，GPU 显存 7.1–7.3 GB。

这次 Strata Compact 处理输入和生成回答都更快，也占用了更多显存。两边的模型格式、量化、推理引擎和显卡后端都不同，不能把速度差单独归因于 Strata。
