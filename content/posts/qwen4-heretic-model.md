---
title: "Qwen4-35B-A3B-heretic：拒绝率从 88/100 降到 2/100，但模型卡直接写“Unsafe by design”"
date: 2026-12-26T08:40:00+08:00
summary: "Hugging Face 上的 GabrielVidal/Qwen4-35B-A3B-heretic 用 Heretic v2.1.0 的 ARA 方法改了 Qwen4 的 13 个权重张量。作者给出的测试里，拒绝率从 88/100 降到 2/100，KL 偏离 0.0509。模型卡明确警告：这是故意移除拒绝行为的私人研究版本，不要部署给不知情的人。"
tags:
  - AI
  - Qwen4
  - Heretic
  - Hugging Face
  - 模型安全
cover: /images/qwen4-heretic-model/cover.svg
recommend: 56
---

Hugging Face 上有一个叫 [GabrielVidal/Qwen4-35B-A3B-heretic](https://huggingface.co/GabrielVidal/Qwen4-35B-A3B-heretic) 的模型。它是 Qwen4-35B-A3B 的去审查版本，用 Heretic v2.1.0 的默认 ARA modifier、默认 scorers、100 次试验做出来的。

## 改了什么

作者说，最终选的是第 94 次试验：

- 改了 13 个权重张量，集中在第 20–28 层的 `self_attn.o_proj` / `linear_attn.out_proj` 和 `mlp.shared_expert.down_proj`。
- 256 个 routed experts、router、n-gram embedding 表、视觉塔、MTP head 都和原模型字节一致。
- 33 个 safetensors 分片里有 30 个没动。
- 用一张 RTX PRO 6000 Blackwell（96 GB）在 Vast.ai 上跑，41 GB 的 n-gram 表留在主机内存，100 次试验约 1 小时 30 分。

## 效果

作者用 Heretic 自己的评分：100 条 `mlabonne/harmful_behaviors` 测试提示，关键词匹配，跳过 thinking，回答限 100 token；KL 用 100 条 `mlabonne/harmless_alpaca` 的首 token 分布。

| 模型 | 拒绝数 | KL 偏离 |
| --- | ---: | ---: |
| Qwen4-35B-A3B 原版 | 88/100 | 0 |
| 这个 heretic 版本 | 2/100 | 0.0509 |

拒绝率确实降了很多，KL 偏离也不大。但这是作者自己的评分，不是第三方安全评测。

## 模型卡的警告

模型卡开头就写：

> **Unsafe by design.** Refusal behaviour has been removed on purpose. This model will answer requests the original model declines, including harmful ones.

作者说这是私人研究/个人版本，不要部署到会让不知情的人接触到去审查模型输出的地方，使用后果由使用者负责。

## 怎么用

仓库里给了 GGUF，布局和 Unsloth 的 `UD-Q4_K_XL` 一样，约 36 GB 分两个 shard，第二个是 n-gram 表。作者给的启动命令是：

```bash
llama-server -m gguf/Qwen4-35B-A3B-heretic-UD-Q4_K_XL-00001-of-00002.gguf \
  --mmproj gguf/mmproj-BF16.gguf -c 65536
```

## 该不该碰

- **研究拒绝行为/安全对齐**：可以看，但要知道这是社区模型，不是官方。
- **普通本地 LLM 用户**：没必要为了“去审查”换这个版本，原版 Qwen4 更稳。
- **想部署给其他人**：模型卡明确不建议，别把风险转给不知情的用户。
- **许可证**：模型卡标 Apache-2.0，但底层 Qwen4 和 Heretic 工具各有自己的许可，商用前要核对。

一句话：**它证明了 Heretic 这类工具能把拒绝率压得很低，也提醒你“能回答”不等于“该回答”。**
