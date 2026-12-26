---
title: "MiniMax H3 的社区去审查模型：Tela 能跑，但先看显存和许可"
date: 2026-12-25T11:30:00+08:00
summary: "Hugging Face 上出现了几个 MiniMax H3 的 Uncensored / Abliterated 社区版本：有的给 stable-diffusion.cpp，有的专门修成 Tela 0.5.26 能加载的 INT8。它们不是聊天模型，也不是官方版本，显存、许可和内容边界都要先看清。"
tags:
  - AI
  - MiniMax H3
  - Tela
  - Hugging Face
  - 本地推理
  - 量化
cover: /images/minimax-h3-uncensored-tela/cover.svg
recommend: 70
---

MiniMax H3 是视频加音频生成模型。最近 Hugging Face 上多了一批社区改版：名字里带 `Uncensored`、`Abliterated`、`Heretic`，看起来像“越狱模型”，实际大多是**把文本编码器或 DiT 权重换掉、再重新量化**，不是官方发布的通用聊天模型。

如果你已经看过之前的 Tela 教程，可以把这批东西理解成：**同一套 H3 视频管线，换了一个社区文本编码器，或者换了一个 Tela 能加载的量化包。**

## 先分清三种东西

### 1. 给 stable-diffusion.cpp 的 Q4_K_M 整包

[MobiusDevelopment/MiniMax-H3-Uncensored-Q4_K_M](https://huggingface.co/MobiusDevelopment/MiniMax-H3-Uncensored-Q4_K_M) 是一个约 32 GB 的 GGUF 包，里面包括：

- 剪枝后的 FL2VA DiT：`minimax_h3_fl2va_pruned-Q4_K_M.gguf`
- Sakura 去审查文本编码器：`Sakura-MiniMax-H3-TextEncoder-Uncensored-Q4_K_M-14.05GiB.gguf`
- 视频 VAE 和音频 VAE

模型卡给的用法是 `sd-cli --mode vid_gen`，文本编码器跑在 CPU，显卡大约需要 20 GB。它面向的是 stable-diffusion.cpp，不是 Tela。

### 2. 给 Tela 0.5.26 的 Cobijada INT8 兼容包

[CCmTim/Cobijada_H3_Hybrid_Uncensored_Tela_INT8](https://huggingface.co/CCmTim/Cobijada_H3_Hybrid_Uncensored_Tela_INT8) 是这次最值得注意的一个：它把上游 Cobijada H3 Hybrid 的 INT8 权重补成了 Tela 0.5.26 能直接读的格式。

作者说得很清楚：**只给 200 个 INT8 线性层补了 72 字节的 `comfy_quant` 标记，没有重新量化、微调或改动原有权重字节。** 上游文件把量化信息写在 safetensors metadata 里，Tela 0.5.26 却要找逐层的 `.comfy_quant` 张量，所以直接加载会报：

```text
missing model.diffusion_model.blocks.0.attn.qkv_proj.comfy_quant
```

模型卡给出的实测环境是 RTX 4080 16 GB、32 GB 内存、Tela 0.5.26，输出 1152×640、192 帧、8 秒带音频。采样设置是 `er_sde`、15 步、CFG 1、V2 渐进 Sigma、Spark 开启、不加加速 LoRA。

### 3. 只替换文本编码器的 16 GB 版本

[pottokao/MiniMax-H3-TextEncoder-16GB-abliterated-GGUF](https://huggingface.co/pottokao/MiniMax-H3-TextEncoder-16GB-abliterated-GGUF) 更明确：它**不是通用大模型**，只是 H3 的文本编码器，砍到 H3 用的 50 层，没有 LM head，不能拿来聊天或写文章。

它把 Qwen3-VL-32B 的 abliterated 版本里 31–39 层的 `self_attn.o_proj` 换进官方编码器。模型卡给了三档文件：11.5G、12.5G、13.6G。16 GB 卡建议用 11.5G；12.5G/13.6G 在默认设置下会 OOM，需要加 `--reserve-vram 1.5` 让一部分编码器留在内存里。作者在 RTX 5070 Ti 16 GB 上跑 1344×768、61 帧，约 75 秒一条，GPU 峰值约 15 GB。

## Tela 本身是什么

[Tela](https://github.com/sfumato-ai/tela) 是 C++20/CUDA 写的 MiniMax H3 推理引擎，主打零 Python、单二进制、CLI 和 OpenAI 兼容服务。官方支持 RTX 20/30/40/50 系列，A100（sm_80）不在支持列表里；项目自己标注还在 beta，不保证稳定。

许可也要注意：Tela 用 BUSL-1.1，个人、学术、评估和年收入/融资低于 100 万美元的商业使用免费；超过这个范围、做托管推理 API 或需要定制 CUDA 内核，需要单独谈授权。

## 该不该试

- **想用 Tela 跑 16 GB 卡**：先看 Cobijada INT8 兼容包，它至少给了 RTX 4080 16 GB 的完整出片配方。
- **想用 stable-diffusion.cpp**：Q4_K_M 整包更直接，但 20 GB 显卡和约 32 GB 文件是门槛。
- **只想换文本编码器**：看 pottokao 的 11.5G 文件，但要知道它只影响 H3 的条件输入，不是聊天模型。
- **想要官方稳定路线**：还是用官方 H3 权重和官方支持的工具，社区包只适合愿意自己排错的人。

最后提醒：`Uncensored` 是社区标签，不代表没有规则。MiniMax H3 的社区许可有地域和用途限制，模型卡也明确写了成人内容、未成年人和真实人物同意的边界。下载前先读 LICENSE 和 NOTICE，别把社区改版当成官方授权。
