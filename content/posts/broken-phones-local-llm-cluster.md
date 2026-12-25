---
title: "两台坏手机跑 35B 模型：16GB RAM × 2，llama.cpp RPC 拼出 250K 上下文"
date: 2026-12-26T07:20:00+08:00
summary: "Reddit 用户花 340 美元买了两台屏幕坏掉的 OnePlus Open，用 2.5Gb 以太网和 llama.cpp RPC 拼成小集群，跑 Qwen4-35B-A3B Q4，生成约 25 tok/s，上下文 250K。这不是“手机秒杀显卡”，而是一个很具体的废物利用思路。"
tags:
  - AI
  - 本地推理
  - llama.cpp
  - Reddit
  - 硬件
cover: /images/broken-phones-local-llm-cluster/cover.svg
recommend: 54
---

Reddit 用户 u/Ok-Breadfruit-3523 干了一件挺有意思的事：花 **340 美元**买了两台屏幕坏掉的 OnePlus Open，拆掉后盖散热，用 2.5Gb 以太网连起来，跑 **Qwen4-35B-A3B Q4**。

结果：**prefill 约 115 tok/s，生成约 25 tok/s，上下文 250K。**

## 配置

- 两台 OnePlus Open，都是 Snapdragon 8 Gen 2，16GB LPDDR5X。
- 每台可用内存约 14GB，两台合计能撑起 250K 上下文。
- 用 **llama.cpp + RPC** 把两台手机连起来，一台当 host 跑 llama server，另一台当 worker。
- 网络是 2.5Gb 以太网适配器，不是 Wi-Fi。
- 后盖拆掉，散热更好，能维持这个速度。

## 为什么能跑 35B

Qwen4-35B-A3B 是 MoE 架构：**总参数 35B，每个 token 只激活约 3B**。所以它不需要把 35B 全部算一遍，内存占用和计算量都比稠密 35B 小得多。两台手机各 14GB 可用内存，加起来刚好能放下 Q4 权重和上下文。

这也解释了为什么生成能到 25 tok/s：不是手机 CPU 突然变强，而是 MoE 只算一小部分参数，再加上两台设备分担内存。

## 这不是“手机秒杀显卡”

- 25 tok/s 是生成速度，prefill 115 tok/s；长上下文、复杂任务、多轮对话的实际体验还要看具体负载。
- 两台手机加起来 32GB 内存，但每台只有 14GB 可用，模型切分和 RPC 通信都有开销。
- 2.5Gb 以太网是必要条件，Wi-Fi 或慢网络会拖后腿。
- 拆后盖散热不是普通用户该随便模仿的操作，电池和主板风险要自己承担。
- 这是 Reddit 个人实验，不是可复现的商业方案。

## 值得借鉴的地方

这个思路的价值不在“省显卡”，而在**把报废设备的内存和算力重新利用**。如果你手里有旧手机、旧迷你主机，llama.cpp RPC 可以把它们拼成一个内存池，跑 MoE 模型比单台设备更从容。

当然，前提是你愿意折腾：装系统、配网络、调 RPC、处理散热和稳定性。对大多数人来说，买一张大显存显卡仍然更省心；但对喜欢折腾的人来说，这个方案挺酷。
