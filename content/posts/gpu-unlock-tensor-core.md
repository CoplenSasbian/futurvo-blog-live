---
title: gpu-unlock 上手指南：解锁 GeForce RTX 20/30/40 的 Tensor 算力
date: 2026-12-24T00:00:00+08:00
summary: gpu-unlock 是在 Linux 启动早期解锁 GeForce RTX 20/30/40 系列 FP16、BF16、TF32 Tensor 吞吐的内核模块。本文介绍支持范围、原理、安装与验证步骤、卸载回退和风险；实测数据待独显 Linux 环境补充。
tags:
  - AI
  - 本地部署
  - gpu-unlock
  - NVIDIA
  - Linux
draft: true
cover: /images/gpu-unlock-tensor-core/cover.svg
---

同一代 GeForce 显卡在游戏里表现正常，跑 FP16/BF16 矩阵运算时却可能只有专业卡一半的 Tensor 吞吐。gpu-unlock 是一个面向 Linux 的内核模块项目，目标是在 NVIDIA 驱动加载前解除 GeForce RTX 20/30/40 系列上的这项限制。

本文核对日期：2026 年 12 月 24 日。项目 README 标注版本 2.0.0，仓库为 [Zagitta/gpu-unlock](https://github.com/Zagitta/gpu-unlock)。本文是公开资料整理的草稿，尚未在独显 Linux 机器上实测。

## 先看适不适合

| 你的情况 | 建议 |
| --- | --- |
| 使用 Windows 或 macOS | 不适合；官方只支持 Linux |
| 使用 RTX 50 系（Blackwell） | 不支持 |
| 使用 RTX 20/30/40 桌面卡并愿意使用 Linux | 可以继续阅读；30 系为 Stable，20/40 系为 Experimental |
| 使用笔记本独显 | 只有部分型号在支持表内，且独显断电后解锁可能失效 |
| 主要跑量化 GGUF、INT8/FP8/INT4 或游戏 | 收益有限或没有变化，不必为此折腾 |

官方支持表把 RTX 30 系桌面卡列为 Stable（100+ user reports），RTX 40 系与 RTX 20 系列为 Experimental；RTX 50 系明确不支持。笔记本只列出 RTX 3070/3080 Laptop GPU，并要求独显不能完全断电。

## 它解决什么问题

项目说明称，GeForce 显卡在 FP16、BF16、TF32 且 FP32 累加的矩阵运算上被限制为半速；gpu-unlock 在驱动加载前写入速度选择位并执行 FLR，之后仍加载原版 NVIDIA 驱动。它不修改 VBIOS，也不替换驱动，因此驱动更新后不需要重新打补丁。

官方 README 给出的典型收益包括：LLM prefill / prompt processing 约 +25–55%，BF16 LoRA 与全量微调约 +25–50%，FP16/BF16 图像生成约 +30–55%。同时明确列出：量化 GGUF（llama.cpp/Ollama）约 0–15%，LLM decode/token 生成基本不变，INT8/FP8/INT4 模型不变，游戏与 FP32 CUDA 不变。

这些数字来自项目 README 与用户报告，不是本文实测。实际收益还取决于显卡功耗墙、散热和负载中矩阵运算的占比。

## 安装前准备

- 确认显卡在官方支持列表内，并准备可回退的启动方式。
- 备份重要数据；了解如何进入 bootloader 编辑内核命令行，以及如何卸载软件包。
- 检查 Secure Boot 与发行版支持情况；项目 README 对 Arch、Debian/Ubuntu、Fedora/RHEL、systemd-boot 和 UKI 给出不同说明。
- 准备 Live USB 或恢复环境，避免启动参数写错后无法进入系统。

## 下载与安装

从 [GitHub 仓库](https://github.com/Zagitta/gpu-unlock) 获取源码，按 README 执行：

```sh
git clone https://github.com/Zagitta/gpu-unlock
cd gpu-unlock
make install
```

然后把 `gpu_unlock.targets=all` 加到内核命令行，保留原有参数：

- **GRUB（Debian/Ubuntu/Mint）**：编辑 `/etc/default/grub` 的 `GRUB_CMDLINE_LINUX_DEFAULT`，再执行 `sudo update-grub`。
- **GRUB（Arch/CachyOS）**：编辑后执行 `sudo grub-mkconfig -o /boot/grub/grub.cfg`。
- **Fedora/RHEL**：执行 `sudo grubby --update-kernel=ALL --args="gpu_unlock.targets=all"`。
- **systemd-boot**：在启动项的 `options` 行追加参数，可用 `bootctl status` 查看位置。
- **UKI / 自动生成启动项**：写入 `/etc/kernel/cmdline` 后重新生成启动镜像或启动项。

## 验证与回退

重启后查看内核日志：

```sh
journalctl -k -b | grep gpu_unlock
```

再用 `lspci -nnk -s 0000:[ID]:00.0` 确认 NVIDIA 驱动绑定正常。项目说明称 suspend to RAM 后恢复时会重新解锁，hibernation 不覆盖；这些行为需要在目标机器上验证。

要关闭解锁，可临时在 bootloader 编辑界面删除 `gpu_unlock.targets=` 参数；长期关闭则从内核命令行移除该参数，或卸载软件包。

## 风险与限制

- 项目作者称伤卡概率很低，但解锁可能略增发热；标准功耗墙与降频机制仍生效。
- 仅支持 Linux；README 提到第三方 Windows 移植，但非官方维护，不建议使用来源不明的安装器。
- RTX 50 系不支持；笔记本独显断电后可能失效。
- 内核模块与本地打包代码采用 GPL-2.0-only，firmware 另有 NOTICE。

## 待独显 Linux 环境补充

> TODO(实测)：在桌面 RTX 20/30/40 + Linux 环境记录发行版、内核、驱动、Secure Boot 状态；完成解锁前后 BF16 GEMM、LLM prefill、图像生成、量化负对照、功耗温度与 suspend/resume 验证。

本文依据 [Zagitta/gpu-unlock README](https://github.com/Zagitta/gpu-unlock) 整理，未进行实机验证。
