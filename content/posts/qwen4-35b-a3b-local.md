---
title: "Qwen4-35B-A3B 本地怎么跑：24GB 内存起步，16GB 显卡要降级"
date: 2026-12-26T11:50:00+08:00
summary: "Qwen4-35B-A3B 是 35B 总参数、3B 激活的 MoE 模型，原生 1M 上下文，主打 agentic coding 和视觉。Unsloth 的本地指南给了各档量化对应的内存/显存门槛：24GB 用 UD-IQ4_XS，18GB 用 3-bit，16GB 显卡用 2/3-bit，12GB 用 UD-IQ2_XXS。我在 12GB 独显 + 32GB 内存的 Windows 机器上用 llama.cpp 跑了 UD-IQ2_XXS，记录了冷/热启动速度和显存占用。"
tags:
  - AI
  - Qwen4
  - 本地推理
  - Unsloth
  - 量化
  - Hugging Face
cover: /images/qwen4-35b-a3b-local/cover.svg
recommend: 88
---

Qwen4-35B-A3B 是 Qwen 新一代 35B MoE 模型：**总参数 35B，每个 token 只激活约 3B**，原生上下文到 1M，主打 agentic coding 和视觉。Unsloth 在 2026 年 12 月 8 日更新了本地运行指南，给了比较具体的硬件门槛。

## 硬件门槛

Unsloth 的 Dynamic v3.1 GGUF 各档大致对应：

| 量化 | 内存/显存需求 |
| --- | ---: |
| 1-bit | 10–11 GB |
| 2-bit | 12–16 GB |
| 3-bit | 17–19 GB |
| 4-bit | 21–25 GB |
| 5-bit | 26–28 GB |
| 6-bit | 29–31 GB |
| 8-bit | 41 GB |

具体建议：

- **24GB 统一内存 Mac 或 24GB 显卡（RTX 4090 / RX 7900 XTX）**：从 4-bit `UD-IQ4_XS` 起步。
- **18GB 总内存**：用 3-bit `UD-IQ3_XXS`，上下文开短一点。
- **16GB 显卡（RTX 5080 / RX 9070 XT）**：用 2-bit 或 3-bit，比如 `UD-Q3_K_XL`。
- **12GB 内存+显存**：用 `UD-IQ2_XXS`。
- **32GB 以上**：可以上 `UD-Q4_K_XL`。

## Engram 放 SSD

Qwen4 把 n-gram embedding 表（engram）放在 SSD 上，Unsloth 会自动把它移到 SSD，官方说能省 30% 以上的 RAM/VRAM。这也是为什么 18GB 甚至 16GB 设备也能尝试跑起来。

代价是：SSD 慢、占用存储、频繁换入换出可能影响速度。它不是“免费省内存”，而是拿存储换内存。

## 性能与设置

- Qwen4-35B-A3B 在 DeepSWE v1.1 得 61.8，Terminal-Bench 4.1 得 21.2（Unsloth 引用的官方数据）。
- 2026 年 12 月 8 日更新了官方 MTP，Unsloth 说推理快 15–20%。
- 它是 hybrid thinking 模型：thinking 模式 temperature 1.0、top_p 0.95；non-thinking 模式 temperature 0.7、top_p 0.80。
- 小量化（UD-IQ1_S/M、UD-IQ2_XXS）有时会循环，Unsloth 建议 `min_p=0.01`、`presence_penalty=1.5`。

## 本机实测：12GB 显卡 + 32GB 内存跑 UD-IQ2_XXS

测试环境：Windows 11 专业版 Insider Preview 26H2（Build 26340）、AMD Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存、NVIDIA GeForce RTX 3080 Ti 12 GB（Vulkan0 报告 12084 MiB，开始时 11316 MiB 可用）。

模型：`unsloth/Qwen4-35B-A3B-GGUF` 的 `UD-IQ2_XXS`，两个分片共 21.79 GB（11.06 GB + 10.73 GB）。运行时：llama.cpp build `b1-525dba5`，Vulkan 后端，MSVC 19.44.35230、CMake 3.29.3、Ninja 1.12.0、Vulkan SDK 1.4.341.1。

命令：

```sh
llama-cli.exe -m Qwen4-35B-A3B-UD-IQ2_XXS-00001-of-00002.gguf ^
  -ngl 20 -c 4096 -n 64 -t 8 --temp 0.7 --top-p 0.80 --reasoning off -st ^
  -p "用一句话解释什么是 MoE。"
```

`-ngl 20` 把 20 层放到 Vulkan 显卡，其余层留在内存；`-c 4096` 是上下文长度，`--reasoning off` 关闭思考模式，`--temp 0.7 --top-p 0.80` 是上面 non-thinking 模式的设置。

![Windows Terminal 里运行 Qwen4-35B-A3B UD-IQ2_XXS：回答 MoE 是什么，Prompt 27.6 t/s，Generation 19.7 t/s](/images/qwen4-35b-a3b-local/qwen4-terminal.png)

*本机运行截图。Windows Terminal 里用 llama.cpp 的 Vulkan 后端运行 UD-IQ2_XXS，问「用一句话解释什么是 MoE。」，底部显示 Prompt 27.6 t/s、Generation 19.7 t/s。*

| 指标 | 本次运行 |
| --- | ---: |
| 模型文件 | 21.79 GB（两个分片） |
| 首次冷启动总耗时 | 78 s |
| 首次 Prompt / Generation | 1.4 / 7.4 t/s |
| 第二次（系统缓存已热）总耗时 | 17.4 s |
| 第二次 Prompt / Generation | 11.0 / 15.7 t/s |
| Windows Terminal 重跑 Prompt / Generation | 27.6 / 19.7 t/s |
| 进程工作集（采样） | 约 8.5–9.3 GB |
| 进程私有内存（采样） | 约 6.9–7.3 GB |
| GPU 显存（采样，Vulkan0） | 约 7.1–7.3 GB |

几个限制：

- 这台机器是 12GB 独显 + 32GB 内存，不是 12GB 总内存；UD-IQ2_XXS 能跑，不代表 12GB 总内存的设备也能照搬。
- 这是 2-bit 量化（IQ2_XXS，2.0625 bpw），不是 4-bit；生成速度在冷启动和热缓存之间波动很大（7.4–19.7 t/s），不能拿单次数字当稳定性能。
- 只测了 4096 上下文、文本、短回答；没有测 1M 上下文、视觉输入、MTP 或长文摘要。
- 模型文件 21.79 GB 是磁盘占用，不等于全部常驻显存或内存；llama.cpp 会把部分权重和 engram 表放在内存或磁盘映射里。

## 该不该本地跑

- **有 24GB 以上显卡/统一内存**：值得试 4-bit，能兼顾质量和速度。
- **16GB 显卡**：能跑，但要接受 2/3-bit 的质量损失和更长上下文下的内存压力。
- **12GB 设备**：本次 12GB 独显 + 32GB 内存用 UD-IQ2_XXS 跑通了，生成 7.4–19.7 t/s；但这是 2-bit，别期待和 4-bit 一样稳。
- **想跑 1M 上下文**：内存/显存和 SSD 都要留足，实际能开多长要看你的量化档位。

一句话：**Qwen4-35B-A3B 的 MoE 架构让它比稠密 35B 更适合本地，但“能跑”和“跑得舒服”之间，差的是量化档位和内存。**
