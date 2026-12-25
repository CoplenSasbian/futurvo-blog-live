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

以下按 2026 年 12 月 24 日的 [v0.2.41 版本说明](https://github.com/Niko1221/Strata/blob/v0.2.41/README.md) 整理，未实机测试。

## 12 GiB 显卡先试哪份 GGUF

如果只是想让模型读一段代码，建议先试 **Meta Muse-Glimmer 1.5 30B 的 IQ2_XS**。这份权重 10.23 GiB，假设显存全空，装进去还剩 1.77 GiB。换成 11.76 GiB 的 IQ3_XXS，就只剩 0.24 GiB，桌面显示、推理引擎和对话上下文还没算进去。

小文件也有代价。低比特量化可能影响回答质量。先找一段你熟悉的代码，让模型解释一个边界条件。答得不好，机器又有余量，再换量化版本，用同一道题比较。

那 **DeepSeek-V4.1-Flash-1214** 呢？最小的 IQ1_S 也有 96.71 GiB。即使把 12 GiB 全留给它，还有 84.71 GiB 放不进显存。Strata 会把常用专家权重留在显存，其余借用系统内存。下载前先对照 [模型选型表](https://github.com/Niko1221/Strata/blob/main/docs/MODELS.md) 看可用内存，否则即便能启动，也可能把时间花在反复读盘上。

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
