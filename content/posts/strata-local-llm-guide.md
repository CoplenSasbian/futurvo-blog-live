---
title: 在个人电脑上运行本地大模型：Strata 安装、模型选择与工具接入
date: 2026-12-24T20:00:00+08:00
summary: "Strata 是本地大模型引擎，把桌面 App、终端启动、模型下载和推理运行时打包在一起。本文介绍下载安装、按显存和内存选模型、启动监控与工具接入；本次未实机验证。"
tags:
  - AI
  - Strata
  - 本地部署
  - 大模型
  - GGUF
cover: /images/strata-local-llm-guide/cover.svg
pinned: false
---

Strata 是本地大模型引擎，把桌面 App、终端启动器、模型下载和推理运行时打包在一起。它适合想在 Windows、Linux 或 macOS 个人电脑上跑本地语言模型、或把本地模型接入编程工具，又不想手动安装 Python、CUDA 和配置环境变量的人。

项目仓库为 [Niko1221/Strata](https://github.com/Niko1221/Strata)。本文资料核对至 2026 年 12 月 24 日，GitHub 最新 Release 为 v0.2.41（2026-12-23 发布）。本次未实机验证，速度、占用和安装耗时均未实测。

## 能用来做什么

- 在桌面界面聊天、查看代码预览：安装 Strata 桌面 App。
- 用终端启动并监控模型：安装后运行 `strata launch`。
- 把本地模型接入 Claude Code、Codex CLI、OpenCode 等工具：运行 `strata connect` 查看当前接入方式。

Strata 面向语言模型推理与编程 agent 工具；视频、图像生成不在本文的安装与选型范围内。

## 支持范围与硬件

![Strata 的入口、引擎、模型、硬件后端和本地 API 层次](/images/strata-local-llm-guide/local-stack.svg)

*图：Strata 把入口、推理引擎、模型量化、硬件后端和兼容 API 组织在本地环境中。*

官方 README 列出的支持范围（具体支持状态与限制以其为准）：

- 系统：Windows、Linux、macOS。
- NVIDIA：GeForce RTX 20/30/40/50，以及部分 GTX 10、Pascal、P40、V100。
- AMD：RDNA 2/3/4、Ryzen AI Max；Intel：Arc Pro B70 与 Arc B 系列。
- Apple：Apple Silicon M1 及更新机型；其他：DGX Spark。

不同硬件需要的引擎包不同，桌面版首次启动时会按检测到的显卡选择下载。

## 下载与安装

从 [Strata Releases](https://github.com/Niko1221/Strata/releases/latest) 下载对应系统的安装包。v0.2.41 提供 Windows x64 安装程序 `Strata-0.2.41-windows-x64-setup.exe`、Linux x86_64 应用包 `Strata-0.2.41-linux-x86_64.AppImage`、macOS Apple Silicon 磁盘映像 `Strata-0.2.41-macos-arm64.dmg`。版本会随 Release 更新，安装前以 Releases 页面的最新版本和文件名为准。

也可以用终端安装脚本，它从 `releases/latest` 获取最新版本：

**Linux / macOS**

```sh
curl -fsSL --connect-timeout 15 --max-time 120 https://github.com/Niko1221/Strata/releases/latest/download/install.sh -o install.sh && sh install.sh
```

**Windows PowerShell**

```powershell
irm -TimeoutSec 120 https://github.com/Niko1221/Strata/releases/latest/download/install.ps1 | iex
```

安装包应来自官方 GitHub Releases。第三方网盘、转载链接或整合包来源与完整性无法由本文保证，不要运行来源不明的安装包。

## 首次启动与引擎准备

桌面 App 首次打开时会按检测到的显卡下载对应引擎包，过程需要联网；引擎下载的确切耗时、体积与失败后的重试方式本次未实机验证。命令行方式安装完成后用 `strata launch` 启动。

## 选择模型与量化

官方 README 列出的模型包括 DeepSeek-V4.1-Flash-1214 与 Meta Muse-Glimmer 1.5 30B 等。以下体积均为 README 公布的权重文件大小，不是显存或内存占用实测值；实际运行占用还取决于上下文长度、视觉模块和系统内存。

- **Meta Muse-Glimmer 1.5 30B（GSQ-RCO 量化）**：IQ2_XS 10.23 GiB、IQ2_S 10.99 GiB、IQ3_XXS 11.76 GiB、IQ3_S 12.52 GiB、NVFP4 15.24 GiB、Q4_K_XL 14.61 GiB。
- **DeepSeek-V4.1-Flash-1214**：IQ1_S 96.71 GiB、IQ1_M 112.73 GiB、IQ2_XXS 129.27 GiB。

README 称 DeepSeek-V4.1-Flash-1214 可在 12 GiB 以上显存的显卡上，借助 RAM overflow（显存不足时使用系统内存）与 hot-expert VRAM pool 机制运行。这不等于 96.71 GiB 的 IQ1_S 权重能全部装进 12 GiB 显存；权重溢出到系统内存后，系统内存容量、磁盘读写和生成速度都会成为限制，需要区分“能启动”和“能流畅使用”。

选型前建议先看官方 [MODELS.md](https://github.com/Niko1221/Strata/blob/main/docs/MODELS.md) 的按内存选型说明，结合显存与系统内存确定档位。IQ1、IQ2 等激进量化体积更小，但质量损失需按具体模型评估。

## 启动、监控与工具接入

命令行安装完成后，Windows 需要打开一个新终端让环境变量生效，再运行 `strata launch` 启动模型并进入终端监控界面。桌面 App 提供聊天与代码实时预览；实际界面与字段以本机为准，本次未截图实测。

需要把模型接入编程工具时，运行 `strata connect` 查看当前接入方式。官方 README 列出的工具包括 Claude Code、Codex CLI、OpenCode、oh-my-pi、pi.dev、Hermes Agent 和 OpenClaw。Strata 同时提供 OpenAI 与 Anthropic 兼容的 API，可按对应工具的接口要求填写本地端点。

## 限制与未验证项

- **未验证项**：本次没有在目标机器上运行安装或模型，不引用 tok/s、TTFT 或资源占用数字作为本文结果。待验证的有安装与引擎下载的耗时和体积、桌面 App 与 `strata launch` 的实际界面和响应速度、RAM overflow 与 hot-expert VRAM pool 的真机表现、`strata connect` 的实际接入结果，以及切换模型、重启应用和重复请求时的稳定性。
- **版本与量化**：版本号、模型列表和安装包名称变化快，以官方 Releases 和 README 为准；速度与体积不是唯一指标，低比特量化的质量损失需按模型评估。
- **横向比较**：与 Ollama、llama.cpp 等引擎比较时，应使用同一模型、同一量化、同一上下文长度和相同硬件；没有对照数据时只说明定位差异，不给出速度排名。
