---
title: "两台坏屏手机跑 Qwen4-35B，读完一篇文章要多久？"
date: 2026-12-25T10:40:00+08:00
summary: "两台屏幕坏掉的 OnePlus Open 靠 llama.cpp RPC 分担权重和缓存。按作者公布的速度，读 4,096 个 token 约需 36 秒，写 256 个 token 的摘要只需 10 秒。"
tags:
  - AI
  - 本地推理
  - llama.cpp
  - Reddit
  - 硬件
cover: /images/broken-phones-local-llm-cluster/cover.svg
recommend: 54
---

花 340 美元买两台坏屏的 OnePlus Open，连起来跑模型，每秒能生成 25 个 token。聊天时，这个速度看着够用。可要拿它给长文写摘要，得先算手机多久能把原文读完。

[Reddit 用户 u/Ok-Breadfruit-3523](https://www.reddit.com/r/LocalLLaMA/comments/1yrgo3c/i_got_qwen435ba3b_q4_running_on_2_phones_at_115/) 用两台手机跑了 Qwen4-35B-A3B Q4。据 [Wccftech 转述](https://wccftech.com/two-broken-340-oneplus-phones-16gb-ram-can-run-35b-ai-model/)，处理输入约 **115 token/s**，生成约 **25 token/s**，能开 **250K token** 的上下文窗口。报道没说测速时窗口里已经有多少内容，这不等于「读完 25 万个 token 后仍能每秒写 25 个」。

## 第二台手机解决了什么

两台都是骁龙 8 Gen 2，配 16 GB LPDDR5X，作者称每台约有 14 GB 可用。Qwen4-35B-A3B 采用混合专家架构（MoE），每生成一个 token 只激活约 3B 参数，但下一个 token 可能要用另一组专家。所以估算权重占用时，还得把这些专家算进去。

只算 35B 的主干，假设每个参数正好占 4 位，权重就有 `350 亿 × 4 ÷ 8 = 175 亿` 字节，约 **17.5 GB**。这还没算量化附带的数据、额外的查找表和上下文缓存，也不是某个 Q4 文件的实际大小。单台手机的 14 GB 连这部分都放不全。

作者用 2.5 Gb/s 有线网卡连接两台手机，一台运行 `llama-server`，另一台通过 RPC 分担计算。[llama.cpp 的 RPC 文档](https://github.com/ggml-org/llama.cpp/tree/master/tools/rpc)说明，默认会按各设备的可用内存分配权重和缓存。多一台手机，可以让更多权重留在内存里；两台之间还得传数据，生成速度不会因此自动翻倍。

## 让它读一篇长文，先要等多久

假设模型已经加载，第一次发过去 4,096 个 token 的原文，让它用 256 个 token 写个摘要。按作者给的两档速度，读原文约需 **35.6 秒**，写摘要约需 **10.2 秒**。

![双手机耗时估算：输入 4096 个 token 约占 78% 的时间，生成 256 个 token 约占 22%](/images/broken-phones-local-llm-cluster/prompt-time.svg)

这是按恒定速度算的例子，不是本机实测。接着追问时，如果能复用上轮缓存，就不用再把整篇文章读一遍。反过来，每次换一份新文档，就得重新算输入时间。

只想在手机上聊天，可以先试单机能装下的小模型。手头已有两台闲置设备，又想保留这款模型的 Q4 版本，才值得试 RPC。

作者还拆了后盖散热，报道没给出长时间运行的温度和功耗，不建议照拆。RPC 仍是实验功能，只在隔离的可信网络里用，别把服务开放到公网。
