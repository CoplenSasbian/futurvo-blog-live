---
title: "Heretic 已归档：去审查模型还在，但工具本身停更了"
date: 2026-12-26T08:00:00+08:00
summary: "Heretic 是 2026 年最火的“去审查”工具之一：不用训练，靠对比提示和评分器自动移除模型的拒绝行为。作者在 11 月 28 日归档了仓库，没有指定继任者。Hugging Face 上成千上万个 Heretic 模型还在，但工具本身已经 read-only。"
tags:
  - AI
  - Heretic
  - Abliteration
  - Hugging Face
  - 开源
  - 模型安全
cover: /images/heretic-abliteration-explainer/cover.svg
recommend: 64
---

如果你在 Hugging Face 上看到 `-heretic`、`-abliterated`、`Uncensored` 后缀的模型，很多都和 **Heretic** 有关。它是一个“训练-free”的语言模型修改工具：不用重新训练，靠对比提示和评分器，自动移除模型的拒绝行为。

但 2026 年 11 月 28 日，作者 Philipp Emanuel Weidmann 在 issue #601 发了一篇《Farewell》，把仓库归档了。**Heretic 原仓库现在是只读，作者没有指定继任者。**

## Heretic 是怎么工作的

Heretic 的 README 说得很直白：它不做好像只有大公司才有算力的训练，而是用一组数学技术，根据对比示例和评分器来“steer”模型行为。

默认配置做的是**移除拒绝/去审查**，但也可以配置成：

- 减少 slop（废话）
- 减少幽默
- 减少谄媚
- 改变情绪倾向
- 缩短回答长度

它默认用两个评分器：拒绝率（关键词）和 KL divergence（和原模型的偏离程度）。优化过程会尝试很多设置，保留“拒绝少、偏离小”的那一组。它支持大多数 dense 模型、多模态模型、部分 MoE 和 hybrid 模型。

## 为什么归档

作者在《Farewell》里没有给出很具体的原因，只说自己的旅程结束了，包括 Heretic 的工作，对社区造成的不便感到抱歉。他把仓库归档，是为了把代码保持在当前状态，并停止 issue/PR 的噪音。

社区里有人 fork 并声称接续维护，但原仓库没有指定官方继任者。所以现在的情况是：

- **原仓库**：read-only，不再接受更新。
- **Hugging Face 上的模型**：成千上万个 Heretic 模型还在，很多是社区用旧版本做的。
- **工具链**：有 fork，但你要自己判断哪个是可信的维护分支。

## 这对使用者的影响

- **只想下载现成模型**：短期内影响不大，模型还在。
- **想自己跑 Heretic**：原仓库还能用，但不会再有官方修复；用 fork 要自己审代码。
- **做产品/研究**：别把 Heretic 当成长期依赖，至少 pin 一个 commit 或 fork。
- **安全边界**：Heretic 模型卡里经常直接写“Unsafe by design”，拒绝行为是被故意移除的。下载前要清楚自己在用什么。

## 最后

Heretic 的归档不代表“去审查模型”消失。相反，Hugging Face 上的模型已经多到需要标签来分类。但它提醒我们：**这类工具和模型很多是个人项目，维护者一走，工具链就可能停在某个版本。** 用之前先看仓库状态、许可证和模型卡，别只看“Uncensored”三个字。
