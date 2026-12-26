---
title: "16 GB 跑 Qwen4-35B，LiteRT-LM 的「全上下文」有多长？"
date: 2026-12-26T11:00:00+08:00
summary: "同用 Q2，RTX 5080 笔记本显卡测的是 256K，M6 Mac mini 测的是 128K。10 GiB 只算文本主干权重，前者在 256K 时的峰值显存是 14.2 GiB。"
tags:
  - AI
  - Qwen4
  - LiteRT-LM
  - 本地推理
  - 新闻
cover: /images/qwen4-full-context-litetrt/cover.svg
recommend: 26
---

用 LiteRT-LM 跑 Qwen4-35B-A3B，同样写着「16 GB」，RTX 5080 笔记本显卡测的是 **256K**，M6 Mac mini 测的是 **128K**。两边都用了 Q2 量化，报道里说的「全上下文」，指各自测试时设定的窗口接近填满。

[千问团队](https://github.com/QwenLM/Qwen4)给出的原生窗口是 100 万个 token，[LiteRT-LM 项目](https://github.com/google-ai-edge/LiteRT-LM)也标出了最高 1M。**这组测试没有给出两台机器跑满 1M 的结果。**

## 10 GiB 显存装了什么

[Wccftech 报道](https://wccftech.com/qwen4-35b-now-runs-full-context-on-16gb-rtx-5080-and-m6-macs-as-googles-litert-lm-shrinks-the-model-to-just-10-gib-of-gpu-memory/)里有三个容易混淆的数字。以 RTX 5080 笔记本显卡为例，同一份 Q2 模型，在硬盘上占 **20.5 GiB**，文本主干权重占 **10.0 GiB** 显存，跑到 256K 时峰值显存是 **14.2 GiB**。

![Qwen4 Q2 的硬盘文件、主干权重显存与 256K 峰值显存对比，分别为 20.5、10.0 和 14.2 GiB](/images/qwen4-full-context-litetrt/q2-memory.svg)

文件比显存大，主要是因为里面还有一张约 10 GiB 的词组查找表（n-gram embedding）。LiteRT-LM 按需从 SSD 读取表里的行，不必把整张表放进显存。运行时还要给上下文缓存等留空间。按 10 GiB 选显卡，在这个例子里就会少算 **4.2 GiB**。

## 两台机器各自能读多长的文档

下表摘自报道转引的 [LiteRT 团队测试](https://huggingface.co/blog/litert-community/qwen4-16gb-24gb-litertlm)，不是本站实测。测试时先用输入填满窗口的大部分空间，再逐个生成 token，不用推测解码。

| 16 GB 设备 | 测试窗口 | 处理输入 | 生成回答 |
| --- | ---: | ---: | ---: |
| RTX 5080 笔记本显卡 | 256K | 4,379 | 125 |
| M6 Mac mini | 128K | 875 | 43.7 |

后两列单位均为 token/s。RTX 5080 的 16 GB 是独立显存，Mac 的 16 GB 还要和系统、其他应用共享。

假如你要读一个有 **20 万 token** 的代码库，256K 窗口能装下，还可以留出空间给提问和回答。按 4,379 token/s 粗算，第一次读入就要约 **46 秒**；接着写 500 个 token 的回答，按 125 token/s 算只要 **4 秒**。M6 Mac mini 这次的 128K 设置连原文都装不下，得分段，或者只取相关文件。

这组数据能帮你判断 [Q2 版本](https://huggingface.co/litert-community/Qwen4-35B-A3B)能不能装下自己的材料，却没测它能不能从长文里找准答案。已有 Q4 模型、平时只读几千个 token，没必要单为「全上下文」换到 Q2。真要换，拿一份知道答案的文档，让两个版本分别标出原文位置，比只看生成速度更有用。
