---
title: "12 GiB 显卡用 Strata 跑本地大模型，该下哪个版本？"
date: 2026-12-24T20:00:00+08:00
summary: "先用 Muse-Glimmer 试一段熟悉的代码，再看显存和系统内存够不够。想接入 OpenCode，还能单独检查工具调用。"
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

想让 OpenCode 用上自己电脑里的模型，又不想手动配 Python 和 CUDA，可以试试 [Strata](https://github.com/Niko1221/Strata)。它会按显卡下载推理引擎。真正要自己拿主意的是选模型：同样写着支持 12 GiB 显卡，有的权重只有 10.23 GiB，有的却要 96.71 GiB。

以下按 2026 年 12 月 24 日的 [v0.2.41 版本说明](https://github.com/Niko1221/Strata/blob/v0.2.41/README.md) 整理；2026-12-26 在本机补了 Qwen4-35B-A3B Compact / Balanced 的实测，见文末「本机实测」。

## 12 GiB 显卡先试哪份 GGUF

如果只是想让模型读一段代码，建议先试 **Meta Muse-Glimmer 1.5 30B 的 IQ2_XS**。这份权重 10.23 GiB，假设显存全空，装进去还剩 1.77 GiB。换成 11.76 GiB 的 IQ3_XXS，就只剩 0.24 GiB，桌面显示、推理引擎和对话上下文还没算进去。

小文件也有代价。低比特量化可能影响回答质量。先找一段你熟悉的代码，让模型解释一个边界条件。答得不好，机器又有余量，再换量化版本，用同一道题比较。

那 **DeepSeek-V4.1-Flash-1214** 呢？最小的 IQ1_S 也有 96.71 GiB。即使把 12 GiB 全留给它，还有 84.71 GiB 放不进显存。Strata 会把常用专家权重留在显存，其余借用系统内存。下载前先对照 [模型选型表](https://github.com/Niko1221/Strata/blob/main/docs/MODELS.md) 看可用内存，否则即便能启动，也可能把时间花在反复读盘上。

这次本机实测的是 Qwen4-35B-A3B 的 Compact 和 Balanced（不是 Muse-Glimmer）：Compact 在 12GB 显卡 + 32GB 内存上生成约 112–113 t/s、填充约 1842 t/s，系统内存约 22 GiB；Balanced 生成约 46–49 t/s、填充约 562 t/s，系统内存约 30.5–30.8 GiB，几乎吃满 32GB。12GB 显卡应选 Compact，不要照搬 Balanced。详见文末「本机实测」。

## 选桌面版还是终端版

![Strata 的入口、引擎、模型、硬件后端和本地 API 层次](/images/strata-local-llm-guide/local-stack.svg)

Windows 和 Linux 支持 RTX 20～50 系、部分 GTX 10、P40、V100、AMD RDNA 2～4、Ryzen AI Max 和 Intel Arc B 系列。Mac 需要 Apple Silicon M1 或更新机型。具体型号与 DGX Spark 的安装要求见版本说明。

**只想聊天、预览代码**，到 [Strata Releases](https://github.com/Niko1221/Strata/releases/latest) 下载桌面版。Windows x64 选 `setup.exe`，Linux x86_64 选 `AppImage`，Mac 选 `arm64.dmg`。首次打开保持联网，等引擎下载完成，再从目录里选模型。

**要接编程工具**，用终端版更方便查看请求。以下脚本会下载并执行最新版本，请先检查脚本内容，不要使用来历不明的整合包。

**Linux / macOS**

```sh
curl -fsSL --connect-timeout 15 --max-time 120 https://github.com/Niko1221/Strata/releases/latest/download/install.sh -o install.sh && sh install.sh
```

**Windows PowerShell**

```powershell
irm -TimeoutSec 120 https://github.com/Niko1221/Strata/releases/latest/download/install.ps1 | iex
```

Windows 安装后新开终端。运行 `strata launch`，选择模型、上下文长度和并发数。只在本机用，访问范围选 `127.0.0.1`。

## 确认 OpenCode 调到的是本机模型

保持服务运行，另开终端执行 `strata connect`，可以查看 Claude Code、Codex CLI、OpenCode 等工具的接入方式。Strata 支持 OpenAI 和 Anthropic 兼容接口。

以 OpenCode 为例，先查看地址、模型名和上下文长度，再模拟它发出一次提示和一次工具调用：

```sh
strata connect opencode
strata connect opencode --check --output json
```

[两项检查](https://github.com/Niko1221/Strata/blob/v0.2.41/docs/TERMINAL_LAUNCH.md#connect-your-apps-strata-connect)都通过，`ok` 才是 `true`。连不上就用 `strata launch --status` 核对服务地址；能聊天却调不了工具，查看 `checks` 里的 `detail`。

通过后执行 `strata connect opencode --write`，确认后会备份旧配置并写入新设置。打开 OpenCode 问刚才那道代码题，在 Strata 监控界面按 `1`。最近请求里出现这次提问，就能对照首字等待时间、生成速度和内存占用，判断这份模型是否适合日常用。

退出监控按 `q`。还要用 OpenCode 就让模型留在后台；用完执行 `strata launch --stop` 释放显存。

## 本机实测：12GB 显卡 + 32GB 内存，Compact 和 Balanced 差多少

2026-12-26 在这台机器上补了实测：Windows 11 专业版 Insider Preview 26H2（Build 26340）、Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存（31.16 GiB 可用）、RTX 3080 Ti 12 GB。Strata 终端 0.1.78，引擎 q4_lite 0.1.77（CUDA）。模型是 `strata-engine/Qwen4-35B-A3B-Strata` 的 Compact 和 Balanced，加上共享的 PLE-Q4 表；Vision 和 MTP 没下载，启动时用 `--vision off --mtp off`，上下文 4096。

文章开头推荐的 Muse-Glimmer 30B IQ2_XS 这次没有下载；本机已有的是 Qwen4-35B-A3B 的 Compact 和 Balanced，所以下面测的是这两档。它们也说明同一个模型不同档位的差距。

启动命令（以 Compact 为例）：

```powershell
strata launch --model-path "D:\h3\strata-data\models\qwen4-35b-a3b\Qwen4-35B-A3B-Compact.strata" ^
  --data-dir "D:\h3\strata-data" --context 4096 --vision off --mtp off ^
  --no-tui --yes --port 8080
```

本机用已安装的 q4_lite 0.1.77 引擎；启动时用本地空 feed 跳过引擎更新检查。PLE-Q4 和 Compact 主模型从 ModelScope 镜像下载，SHA-256 与 Strata 固定值一致。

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

这里的「填充速度」是 prompt 处理速度（`prompt_per_second`），「生成速度」是 decode 速度（`predicted_per_second`），都取自 Strata 返回的 `timings`。短 prompt 的填充速度受固定开销影响，29–40 tokens 只有 69–215 t/s；prompt 拉长到 1864–3943 tokens 后，Compact 到 1841.8 t/s，Balanced 到 562.0 t/s。

和前面 llama.cpp 跑 Qwen4-35B-A3B UD-IQ2_XXS 的记录比：llama.cpp 用 Vulkan、20 层 offload、4096 上下文，冷启动 78 s（Prompt 1.4 / Generation 7.4 t/s），热缓存 17.4 s（11.0 / 15.7 t/s），终端重跑 27.6 / 19.7 t/s；进程工作集 8.5–9.3 GB，私有内存 6.9–7.3 GB，GPU 显存 7.1–7.3 GB。Strata Compact 的生成和填充速度都明显更高，但 GPU 显存接近 11.2 GiB、系统内存约 22 GiB，占用也更高。两者量化和引擎不同（Strata 是 Compact `.strata` + PLE-Q4，llama.cpp 是 2-bit UD-IQ2_XXS），不能当作同条件排名。

几个限制：

- 只测了 Qwen4-35B-A3B Compact / Balanced，没测文章开头推荐的 Muse-Glimmer 30B IQ2_XS，也没测 DeepSeek-V4.1-Flash-1214。
- 只测了文本、4096 上下文、`--vision off --mtp off`；没测视觉、MTP、长上下文、并发。
- Balanced 在两次中文提示上出现答非所问的拒答，Compact 的几次回答正常；这可能是采样/量化差异，不能据此断言模型质量，但说明 12GB 显卡上 Balanced 不只是慢，回答稳定性也要留意。
- 12GB 显卡 + 32GB 内存跑 Balanced 虽然能启动和生成，但系统内存已用 30.5–30.8 GiB / 31.16 GiB，几乎没有余量；文章建议 12–16GB 显卡选 Compact，这次实测支持这个建议。
