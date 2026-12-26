---
title: "Qwen4-35B-A3B 本地怎么跑：24GB 内存起步，16GB 显卡要降级"
date: 2026-12-26T07:50:00+08:00
summary: "Qwen4-35B-A3B 是 35B 总参数、3B 激活的 MoE 模型，原生 1M 上下文，主打 agentic coding 和视觉。Unsloth 的本地指南给了各档量化对应的内存/显存门槛：24GB 用 UD-IQ4_XS，18GB 用 3-bit，16GB 显卡用 2/3-bit，12GB 用 UD-IQ2_XXS。"
tags:
  - AI
  - Qwen4
  - 本地推理
  - Unsloth
  - 量化
  - Hugging Face
cover: /images/qwen4-35b-a3b-local/cover.svg
recommend: 70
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

## 该不该本地跑

- **有 24GB 以上显卡/统一内存**：值得试 4-bit，能兼顾质量和速度。
- **16GB 显卡**：能跑，但要接受 2/3-bit 的质量损失和更长上下文下的内存压力。
- **12GB 设备**：只能算“能启动”，别期待和 4-bit 一样稳。
- **想跑 1M 上下文**：内存/显存和 SSD 都要留足，实际能开多长要看你的量化档位。

一句话：**Qwen4-35B-A3B 的 MoE 架构让它比稠密 35B 更适合本地，但“能跑”和“跑得舒服”之间，差的是量化档位和内存。**
