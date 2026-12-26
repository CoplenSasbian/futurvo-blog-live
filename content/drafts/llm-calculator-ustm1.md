---
title: "计算器跑 LLM：USTM-1 只有 155K 参数，98KB Flash，67KB RAM"
date: 2026-12-26T11:10:00+08:00
summary: "Hugging Face 上的 Mingay/USTM-1 是一个 155,472 参数的英文傲娇聊天机器人，用 MXFP4 从零训练，整个模型和 tokenizer 只占 98.25 KiB Flash、67.8 KiB RAM，能在 Casio 图形计算器上跑，约 1 token/s。"
tags:
  - AI
  - 小模型
  - USTM-1
  - 计算器
  - Hugging Face
cover: /images/llm-calculator-ustm1/cover.svg
recommend: 24
---

Hugging Face 上有个挺好玩的项目：[Mingay/USTM-1](https://huggingface.co/Mingay/USTM-1)，全称“Ultra Small Tsundere Model v1”。

## 它有多小

- **155,472 个参数**。
- 用 MXFP4 从零训练。
- 整个模型 + tokenizer 只占 **98.25 KiB Flash**。
- 运行内存约 **67.8 KiB RAM**。
- 能在 Casio 图形计算器上跑，约 **1 token/s**。

## 它是什么

一个英文傲娇（tsundere）聊天机器人。Tom's Hardware 的标题很损：“155K 参数模型拒绝做数学”。它就是个玩具，不是通用助手。

## 为什么值得看

- 现在大家都在卷 35B、70B、1M 上下文，USTM-1 反其道而行：把模型塞进计算器。
- 它证明“从零训练一个极小模型”在 2026 年已经很容易，适合教学和实验。
- 但 155K 参数能做的事非常有限，别指望它写代码或查资料。

一句话：**USTM-1 不是拿来用的，是拿来玩的；但它把“小模型”的边界推到了计算器上。**
