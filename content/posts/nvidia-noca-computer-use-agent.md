---
title: NVIDIA NOCA 上手指南：用 API 让 AI 代理操作隔离的 Ubuntu 桌面
date: 2026-12-24T00:00:00+08:00
summary: NVIDIA NOCA 是开源的 computer-use agent 与 CLI，可在隔离目标机上操作桌面、浏览器和终端。本文介绍它的架构、Windows 上需要准备的 WSL2、Docker、OpenShell 与独立 Ubuntu 桌面、模型 API 配置和首次任务流程；实测待环境补齐。
tags:
  - AI
  - NOCA
  - Agent
  - 电脑操作代理
  - NVIDIA
draft: true
cover: /images/nvidia-noca-computer-use-agent/cover.svg
---

让 AI 代理替你操作电脑，听起来只需要一个模型 API；真正跑起来时，难点往往在隔离环境、目标桌面、凭据和审批。NVIDIA NOCA（Open Computer Agent）是一个面向桌面、浏览器和终端工作流的 computer-use agent 与 CLI，目标是把这些环节拆开管理。

本文核对日期：2026 年 12 月 24 日。GitHub 最新 Release 为 **v0.0.2**（2026 年 12 月 23 日发布），仓库为 [NVIDIA/NOCA](https://github.com/NVIDIA/NOCA)，代码采用 Apache-2.0 许可证。本文是公开资料整理的草稿，尚未完成环境实测。

## 先看适不适合

| 你的情况 | 建议 |
| --- | --- |
| 想了解 computer-use agent 的架构与安全边界 | 可以先读本文和官方文档 |
| 有 WSL2、Docker、API Key，并有一台独立 Ubuntu 桌面可 SSH | 可以按官方 Quickstart 尝试 |
| 只有 Windows 本机，没有额外 Ubuntu 桌面 | 先准备目标桌面，否则无法完成官方 Windows 路径 |
| 想操作生产环境、真实支付或公司账号 | 不适合；应使用隔离测试机和一次性数据 |

## NOCA 是什么

NOCA 的定位是让 AI 代理跨多个桌面执行任务。它把操作端、模型路由、沙箱和目标桌面分开：operator 通过 CLI 发起任务，模型 API 负责规划与执行，agent 在 OpenShell 沙箱中运行，目标 Ubuntu 桌面通过控制器接收屏幕、鼠标、键盘、浏览器和终端操作。

官方 README 强调隔离目标机、工具审批、录屏/动作记录、可替换模型和多 VM 并行。它不是把模型权重内置在本地，也不要求本机有独立 GPU；模型通过 OpenAI 兼容端点调用，按量计费。

## Windows 上需要准备什么

官方 Windows 路径以 WSL2 Ubuntu 为控制端，并需要一台独立、SSH 可达、有活动 X11 会话的 Ubuntu 桌面作为目标机。Windows/WSL2 路径不会在 WSL2 里用 Multipass 创建目标 VM，因此需要提前准备 Hyper-V/VMware 虚拟机或另一台 Ubuntu 桌面。

控制端检查清单：

- WSL2 Ubuntu，且 `ps -p 1 -o comm=` 显示 `systemd`。
- Linux Docker 引擎可用，`docker info` 能看到 Linux Server。
- `cosign`、`lsof`、`curl`、`tar`、`sha256sum` 等工具可用。
- 可用的 Secret Service 凭据后端，用于保存 API Key。
- 目标 Ubuntu 桌面可通过 SSH 登录，有活动 X11 会话，sudo 可用，控制器端口 8000、8001、8002 可达。

模型侧需要准备 OpenAI 兼容端点与 API Key。官方 Quickstart 示例使用 NVIDIA API catalog，并要求 planner 与 general 模型支持 Chat Completions 和 forced tool calls；general 模型还需要能接收截图。实际模型 ID、价格和限流以官方文档为准。

## 首次部署流程

1. 按官方 [Quickstart](https://nvidia-noca.docs.buildwithfern.com/noca/docs/quickstart) 安装 NOCA CLI 与 gateway，并确认 `noca version`、`noca gateway status` 正常。
2. 配置模型 provider 与 route，使用 Secret Service 保存 API Key，不要把明文 Key 写进脚本或截图。
3. 准备并注册目标 Ubuntu 桌面，确认控制器端口可达、X11 会话存在。
4. 运行官方 Quickstart 的低风险任务，例如让代理观察桌面并描述当前界面。
5. 查看任务输出、事件日志、操作截图和审批记录，再尝试 `examples/demos` 中不涉及真实账号或支付的任务。

具体命令和字段会随版本变化，本文不复制未经当前版本核对的完整命令；请以 v0.0.2 对应的官方 Quickstart 和 CLI Reference 为准。

## 安全边界

- 目标桌面会截图并发给模型提供方；不要在目标机登录真实邮箱、银行、支付或公司账号。
- 使用一次性测试数据和恢复快照；禁用不必要的宿主共享目录。
- 即使有 OpenShell 沙箱和审批机制，NOCA 仍是实验性研究工具，不应操作生产环境。
- API 调用可能产生费用，先设置预算和额度上限。
- 官方 benchmark 与多 VM 演示属于官方数据，不能写成自己的实测结果。

## 待环境补齐后实测

> TODO(实测)：记录 WSL2、Docker、cosign、NOCA CLI、gateway 状态；配置 Secret Service 与模型路由；注册独立 Ubuntu 桌面；完成 Quickstart 任务与 2–3 个低风险 demo，记录耗时、步数、人工审批次数、成败、失败原因与费用估算。

本文依据 [NVIDIA/NOCA README](https://github.com/NVIDIA/NOCA)、[v0.0.2 Release](https://github.com/NVIDIA/NOCA/releases/tag/v0.0.2) 与选题资料整理，未完成实机验证。
