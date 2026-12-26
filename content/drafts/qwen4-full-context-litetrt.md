---
title: "Qwen4-35B 全上下文进 16GB：RTX 5080 和 M6 Mac 靠 LiteRT-LM 压到 10GiB"
date: 2026-12-26T11:00:00+08:00
summary: "Wccftech 报道，Google 的 LiteRT-LM 把 Qwen4-35B 压到约 10GiB GPU 内存，让 16GB RTX 5080 和 M6 Mac 也能跑全上下文。这是厂商/媒体口径，实际上下文长度、速度和画质还要看。"
tags:
  - AI
  - Qwen4
  - LiteRT-LM
  - 本地推理
  - 新闻
cover: /images/qwen4-full-context-litetrt/cover.svg
recommend: 26
---

Wccftech 报道，Google 的 **LiteRT-LM** 把 Qwen4-35B 压到约 **10GiB GPU 内存**，让 16GB RTX 5080 和 M6 Mac 也能跑全上下文。

## 关键点

- Qwen4-35B 是 35B 总参数、3B 激活的 MoE。
- LiteRT-LM 通过量化和内存优化，把 GPU 占用压到约 10GiB。
- 报道说 16GB RTX 5080 和 M6 Mac 可以跑“full context”。
- 这是 Google/媒体的口径，具体上下文长度、生成速度、质量没完全公开。

## 为什么重要

- 16GB 显卡是很多人的主力，能跑 35B MoE 全上下文很有吸引力。
- 之前 Unsloth 的指南里，16GB 显卡要上 2/3-bit 量化；LiteRT-LM 如果真能 10GiB 跑全上下文，门槛会低很多。
- 但“能跑”不等于“跑得快/答得好”，还要看量化损失和内存带宽。

## 先别急着下结论

- 报道没有给出完整的 benchmark 和上下文长度。
- 不同量化、不同后端、不同驱动，结果可能差很多。
- 如果你有 16GB 显卡，可以等 LiteRT-LM 的公开代码/模型卡出来再试。

一句话：**如果 10GiB 全上下文是真的，16GB 显卡跑 Qwen4 会容易很多；但先等可复现的数据。**
