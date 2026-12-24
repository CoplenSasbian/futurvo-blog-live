---
title: Strata 上手指南：在本机运行本地大模型的桌面与终端引擎
date: 2026-12-24T00:00:00+08:00
summary: Strata 是面向 NVIDIA、AMD、Intel、Apple 等硬件的本地大模型引擎，提供桌面 App、终端监控、模型与量化选择，以及 OpenAI/Anthropic 兼容 API。本文介绍安装方式、硬件支持、模型选型与工具接入，实测数据待独显机补充。
tags:
  - AI
  - Strata
  - 本地部署
  - 大模型
  - GGUF
draft: true
cover: /images/strata-local-llm-guide/cover.svg
---

想在本地跑大模型，但不想先配 Python、CUDA、推理框架和一堆环境变量？Strata 把桌面 App、终端启动器、模型下载与推理引擎打包在一起，目标是在 Windows、Linux 和 macOS 上按显卡自动准备运行时。

本文核对日期：2026 年 12 月 24 日。GitHub 最新 Release 为 **v0.2.41**（2026 年 12 月 23 日发布），仓库为 [Niko1221/Strata](https://github.com/Niko1221/Strata)，代码采用 MIT 许可证。本文是公开资料整理的草稿，尚未在独显机器上实测。

## 先看适不适合

| 你的需求 | 建议 |
| --- | --- |
| 想用桌面界面聊天、看代码预览 | 可以选 Strata 桌面 App |
| 想用终端启动并监控模型 | 安装后运行 `strata launch` |
| 想把本地模型接给 Claude Code、Codex CLI、OpenCode 等工具 | 查看 `strata connect` 的接入说明 |
| 使用 NVIDIA RTX 20–50、部分 GTX 10/Pascal/P40/V100、AMD RDNA 2–4、Ryzen AI Max、Intel Arc、Apple Silicon M1+ 或 DGX Spark | 官方 README 列出了对应硬件指南 |
| 只想跑 Tela 的 MiniMax H3 视频/图像任务 | 那是另一类专用负载，不要拿两者直接比 tok/s |

## 安装

从 [Strata Releases](https://github.com/Niko1221/Strata/releases/latest) 下载对应系统的安装包。v0.2.41 提供：

- `Strata-0.2.41-windows-x64-setup.exe`
- `Strata-0.2.41-linux-x86_64.AppImage`
- `Strata-0.2.41-macos-arm64.dmg`

桌面 App 首次启动时会按显卡下载引擎。也可以使用终端安装脚本：

**Linux / macOS**

```sh
curl -fsSL --connect-timeout 15 --max-time 120 https://github.com/Niko1221/Strata/releases/latest/download/install.sh -o install.sh && sh install.sh
```

**Windows PowerShell**

```powershell
irm -TimeoutSec 120 https://github.com/Niko1221/Strata/releases/latest/download/install.ps1 | iex
```

Windows 安装后打开新终端，再运行：

```sh
strata launch
```

## 硬件与模型选择

官方 README 列出的支持范围包括 NVIDIA GeForce RTX 20/30/40/50、GTX 10/Pascal/P40/V100、AMD RDNA 2/3/4、Ryzen AI Max、Intel Arc Pro B70/B 系列、Apple Silicon M1+ 和 DGX Spark。不同硬件需要不同的引擎包，首次启动会自动选择。

模型方面，README 列出 DeepSeek-V4.1-Flash-1214 与 Meta Muse-Glimmer 1.5 30B 等。以 Muse-Glimmer 1.5 30B 为例，GSQ-RCO 量化档位包括 IQ2_XS 10.23 GiB、IQ2_S 10.99 GiB、IQ3_XXS 11.76 GiB、IQ3_S 12.52 GiB；NVFP4 为 15.24 GiB，Q4_K_XL 为 14.61 GiB。

DeepSeek-V4.1-Flash-1214 的 IQ1_S 权重为 96.71 GiB，另有 IQ1_M 112.73 GiB、IQ2_XXS 129.27 GiB。README 称它可在 12 GiB 以上显卡上通过 RAM overflow 与 hot-expert VRAM pool 运行，但这不等于 96.71 GiB 权重能装进 12 GiB 显存；系统内存、磁盘和速度都会成为限制。

选模型前建议先看官方 [MODELS.md](https://github.com/Niko1221/Strata/blob/main/docs/MODELS.md) 的按内存选型说明，并区分“能启动”和“能流畅使用”。

## 工具接入与 API

README 列出 Claude Code、Codex CLI、OpenCode、oh-my-pi、pi.dev、Hermes Agent、OpenClaw 等工具，并提供 OpenAI 与 Anthropic 兼容 API。运行 `strata connect` 可查看当前工具的接入方式。

## 局限与注意事项

- 项目迭代很快，版本号、模型列表和安装包名称会变化；安装前以 Releases 和 README 为准。
- 量化档位越激进，模型质量损失越需要单独评估；不要只看速度。
- Strata 代码采用 MIT 许可证，但各模型权重有各自的许可，下载和再分发前查看对应 model card。
- 与 Ollama、llama.cpp 比较时，应使用同一模型、同一量化、同一上下文和相同硬件；没有对照数据时只写定位差异。
- 本文没有实测数据，不把 README 的硬件支持或模型大小写成实际运行结果。

## 待独显机补充

> TODO(实测)：在独显机器上记录安装包大小、首次启动下载引擎耗时、桌面 App 与 `strata launch` 界面、模型 A/B 的 TTFT、tok/s、显存与内存占用、`strata connect` 接入结果、稳定性与失败案例。

本文依据 [Niko1221/Strata README](https://github.com/Niko1221/Strata) 与 [v0.2.41 Release](https://github.com/Niko1221/Strata/releases/tag/v0.2.41) 整理，未进行实机验证。
