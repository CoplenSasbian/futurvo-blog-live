---
title: 在个人电脑上运行本地大模型：Strata 安装、模型选择与工具接入
date: 2026-12-24T00:00:00+08:00
summary: "在 Windows、Linux 或 macOS 个人电脑上安装运行 Strata 本地大模型引擎：桌面安装包与命令行脚本、首次引擎下载、按显存和内存选择模型与量化、用 strata launch 启动监控、strata connect 接入工具，以及 OpenAI/Anthropic 兼容 API。资料核对至 v0.2.41（2026-12-23 发布）；未在独显机器实测，速度与占用数据待补。"
tags:
  - AI
  - Strata
  - 本地部署
  - 大模型
  - GGUF
cover: /images/strata-local-llm-guide/cover.svg
pinned: false
---

读完本文，你可以在 Windows、Linux 或 macOS 个人电脑上安装 Strata，完成首次引擎准备，按显存和系统内存选择模型与量化档位，用 `strata launch` 启动并监控模型，再通过 `strata connect` 或 OpenAI/Anthropic 兼容 API 接入编程工具。

本文资料核对日期为 2026 年 12 月 24 日；GitHub 最新 Release 为 v0.2.41，发布于 2026 年 12 月 23 日。内容依据官方 README 与 Release 说明整理，尚未在独显机器上实机验证；安装耗时、模型速度与资源占用等项目待独显机补测，见文末。

## 适用范围与支持硬件

![Strata 的入口、引擎、模型、硬件后端和本地 API 层次](/images/strata-local-llm-guide/local-stack.svg)

*图：Strata 把入口、推理引擎、模型量化、硬件后端和兼容 API 组织在本地环境中。*

Strata 是本地大模型引擎，把桌面 App、终端启动器、模型下载和推理运行时打包在一起。官方目标是在 Windows、Linux 和 macOS 上按显卡自动准备运行时，减少手动安装 Python、CUDA 和配置环境变量的步骤。项目仓库为 [Niko1221/Strata](https://github.com/Niko1221/Strata)。

| 你要做的事 | 对应方式 |
| --- | --- |
| 在桌面界面聊天、查看代码预览 | 安装 Strata 桌面 App |
| 用终端启动并监控模型 | 安装后运行 `strata launch` |
| 把本地模型接入 Claude Code、Codex CLI、OpenCode 等工具 | 运行 `strata connect` 查看当前接入方式 |

Strata 面向语言模型推理与编程 agent 工具；视频、图像生成是另一类专用负载，不在本文的安装与选型范围内。

官方 README 列出的支持范围如下，具体支持状态与限制以官方 README 和 Release 说明为准：

- 系统：Windows、Linux、macOS；
- NVIDIA：GeForce RTX 20/30/40/50，以及部分 GTX 10、Pascal、P40、V100；
- AMD：RDNA 2/3/4、Ryzen AI Max；
- Intel：Arc Pro B70 与 Arc B 系列；
- Apple：Apple Silicon M1 及更新机型；
- 其他：DGX Spark。

不同硬件需要的引擎包不同，桌面版首次启动时会按检测到的显卡选择下载。

## 下载与安装

从 [Strata Releases](https://github.com/Niko1221/Strata/releases/latest) 下载对应系统的安装包。v0.2.41 提供以下文件：

- `Strata-0.2.41-windows-x64-setup.exe`：Windows x64 安装程序；
- `Strata-0.2.41-linux-x86_64.AppImage`：Linux x86_64 应用包；
- `Strata-0.2.41-macos-arm64.dmg`：macOS Apple Silicon 磁盘映像。

版本会随 Release 更新，安装前以 Releases 页面的最新版本和资产文件名为准；历史版本保留在固定版本页面，例如 [v0.2.41 Release](https://github.com/Niko1221/Strata/releases/tag/v0.2.41)。

也可以使用终端安装脚本，脚本从 `releases/latest` 获取最新版本：

**Linux / macOS**

```sh
curl -fsSL --connect-timeout 15 --max-time 120 https://github.com/Niko1221/Strata/releases/latest/download/install.sh -o install.sh && sh install.sh
```

**Windows PowerShell**

```powershell
irm -TimeoutSec 120 https://github.com/Niko1221/Strata/releases/latest/download/install.ps1 | iex
```

安装包应来自官方 GitHub Releases。通过第三方网盘、转载链接或整合包获取的文件，其来源与完整性无法由本文保证；下载后请核对文件名与 Release 页面一致，不要运行来源不明的安装包。

## 首次启动与引擎准备

桌面 App 安装后首次打开时，会按检测到的显卡下载对应引擎包；不同硬件需要的引擎包不同，下载过程需要联网。引擎下载的耗时、体积与失败后的重试方式，本文未在独显或目标机器上实测。命令行方式在安装完成后通过 `strata launch` 启动，见下文“启动、监控与工具接入”。

## 选择模型与量化

官方 README 列出的模型包括 DeepSeek-V4.1-Flash-1214 与 Meta Muse-Glimmer 1.5 30B 等。以下体积均为 README 公布的权重文件大小，不是本文实测的显存或内存占用；实际运行占用还取决于上下文长度、视觉模块和系统内存。

**Muse-Glimmer 1.5 30B（GSQ-RCO 量化）**

| 量化档位 | 权重体积 |
| --- | --- |
| IQ2_XS | 10.23 GiB |
| IQ2_S | 10.99 GiB |
| IQ3_XXS | 11.76 GiB |
| IQ3_S | 12.52 GiB |
| NVFP4 | 15.24 GiB |
| Q4_K_XL | 14.61 GiB |

**DeepSeek-V4.1-Flash-1214**

| 量化档位 | 权重体积 |
| --- | --- |
| IQ1_S | 96.71 GiB |
| IQ1_M | 112.73 GiB |
| IQ2_XXS | 129.27 GiB |

README 称 DeepSeek-V4.1-Flash-1214 可在 12 GiB 以上显存的显卡上，借助 RAM overflow（显存不足时使用系统内存）与 hot-expert VRAM pool 机制运行。这是官方的能力口径，不等于 96.71 GiB 的 IQ1_S 权重能全部装进 12 GiB 显存；权重溢出到系统内存后，系统内存容量、磁盘读写和生成速度都会成为限制，需要区分“能启动”和“能流畅使用”。

选择模型前，建议先阅读官方 [MODELS.md](https://github.com/Niko1221/Strata/blob/main/docs/MODELS.md) 的按内存选型说明，结合显存与系统内存确定档位。IQ1、IQ2 等激进量化体积更小，但质量损失需要按具体模型评估，不能只看体积或速度。

## 启动、监控与工具接入

命令行安装完成后，Windows 需要打开一个新终端让环境变量生效，再运行 `strata launch` 启动模型并进入终端监控界面：

```sh
strata launch
```

桌面 App 提供聊天与代码实时预览；`strata launch` 在终端显示运行与监控信息，实际界面与字段以本机为准，本文未截图实测。

需要把模型接入编程工具时，运行 `strata connect` 查看当前接入方式：

```sh
strata connect
```

官方 README 列出的工具包括 Claude Code、Codex CLI、OpenCode、oh-my-pi、pi.dev、Hermes Agent 和 OpenClaw。Strata 同时提供 OpenAI 与 Anthropic 兼容的 API，可按对应工具的接口要求填写本地端点。

## 限制与许可

- **版本迭代**：项目发布节奏快，版本号、模型列表和安装包名称可能变化；安装与选型前以官方 Releases 和 README 为准。
- **量化质量**：低比特量化会带来质量损失，速度与体积不是唯一指标；具体损失需按模型和用途评估。
- **许可**：Strata 代码采用 MIT 许可证；各模型权重有各自的许可条款，下载、使用和再分发前查看对应 model card。
- **横向比较**：与 Ollama、llama.cpp 等引擎比较时，应使用同一模型、同一量化、同一上下文长度和相同硬件；没有对照数据时，只说明定位差异，不给出速度排名。

## 官方口径与待独显机验证

本文的版本号、安装包文件名、模型体积、硬件支持范围和运行机制说明，均来自官方 README 与 v0.2.41 Release 页面，属于官方资料口径，不是本文实测结果。本文没有在独显机器上运行安装或模型，以下项目待目标环境验证：

- 安装包实际大小、安装耗时，以及首次启动下载引擎的耗时与体积；
- 桌面 App 与 `strata launch` 的实际界面、首次响应时间（TTFT）、生成速度（tok/s）、显存与系统内存峰值；
- RAM overflow 与 hot-expert VRAM pool 在真实硬件上的表现，以及 `strata connect` 接入 Claude Code、Codex CLI 等工具的实际结果；
- 连续切换模型、重启应用和重复请求时的稳定性与报错。

实测数据补齐前，不引用 tok/s、TTFT 或资源占用数字作为本文结果；README 的模型大小与硬件支持清单不应被当作实际性能。

## 结论与回退

Strata 提供桌面 App 与命令行两种安装方式，官方目标是在 NVIDIA、AMD、Intel、Apple 等硬件上减少本地运行语言模型的环境配置步骤，并提供量化选择、`strata launch` 监控、`strata connect` 工具接入和 OpenAI/Anthropic 兼容 API。模型能否流畅运行取决于显存、系统内存和量化档位；本文的安装与选型依据官方资料，速度与占用待独显机实测。

**版本回退**：GitHub Releases 保留历史版本安装包。升级后如出现无法启动或下载异常，可从对应版本的 Release 页面（如 [v0.2.41](https://github.com/Niko1221/Strata/releases/tag/v0.2.41)）重新下载安装旧版本。跨版本的配置与已下载模型兼容性以官方 Release 说明为准，本文未验证降级过程。

**卸载**：Windows 桌面版可在「设置 → 应用」中卸载；Linux 的 AppImage 为单文件，删除下载的 `.AppImage` 文件即可移除程序主体；macOS 与命令行脚本安装的组件，按官方仓库说明移除。已下载的模型权重和引擎缓存会占用额外磁盘空间，删除前确认目录位置，避免误删其他工具共用的文件；本文不提供未在官方文档中核对的卸载命令。
