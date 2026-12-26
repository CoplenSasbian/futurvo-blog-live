---
title: "Heretic 如何改变模型行为，工具归档后怎样核对社区模型的来源？"
date: 2026-12-25T10:50:00+08:00
summary: "Heretic 是修改语言模型权重的工具。原作者在 2026 年 11 月 28 日归档仓库，未指定继任者。以一周后提交的 Qwen4 社区版为例，分别核对工具版本、模型发布者和许可。"
tags:
  - AI
  - Heretic
  - Abliteration
  - Hugging Face
  - 开源
  - 模型安全
cover: /images/heretic-abliteration-explainer/cover.svg
recommend: 60
---

[Heretic](https://github.com/p-e-w/heretic) 是一套用来改变语言模型回答习惯的工具。社区作者用它修改已有模型的权重，再把修改版发布到自己的 Hugging Face 仓库。

在 Hugging Face 上看到两个名称都带 `heretic` 的模型，它们可能出自不同人，修改目的也可能不同。要弄清手上的这一版改了什么，先看模型卡里列出的发布者、基础模型和改动说明。

## Abliteration 改变了什么

语言模型生成回答时，各层网络根据已有文字计算出一组中间数值，最后得出下一个词元的概率。模型面对不同问题时，某些中间数值的变化与它接下来会不会拒答有关。

Heretic 采用的这类方法叫 Abliteration。它通过修改已有权重，减弱与某种行为相关的内部信号，无需重新训练模型。改动保存在权重里，用修改版聊天时可以直接加载这些权重，不用另外运行 Heretic。

Heretic 默认用于减少拒答，也可以用于缩短回答或减少对用户的迎合。这些是修改目标，实际影响要看测试。例如，回答变短，可能是省掉了客套话，也可能是省掉了操作步骤。要判断简化有没有用，就得拿原版和修改版回答同一个问题，检查必要步骤还在不在。

## 11 月归档的工具和 12 月更新的模型

以 GabrielVidal 发布的 Qwen4-35B-A3B-heretic 为例，工具和模型各有一份发布记录。

![2026 年 11 月 8 日 Heretic v2.1.0 发布，11 月 28 日原仓库归档，12 月 5 日社区提交 Qwen4 修改版](/images/heretic-abliteration-explainer/timeline.svg)

- **2026 年 11 月 8 日**，原项目发布 [Heretic v2.1.0](https://github.com/p-e-w/heretic/releases/tag/v2.1.0)。这是工具的版本号。
- **11 月 28 日**，原作者 Philipp Emanuel Weidmann 把 Heretic 仓库设为只读，停止维护。历史代码和已发布的版本仍可查，原仓库不再接收修复。
- **12 月 5 日**，Hugging Face 上的 [Qwen4-35B-A3B-heretic 提交记录](https://huggingface.co/GabrielVidal/Qwen4-35B-A3B-heretic/commits/main)显示社区模型有了新提交。[模型卡](https://huggingface.co/GabrielVidal/Qwen4-35B-A3B-heretic)列出的工具版本正是归档前发布的 v2.1.0。

归档只改变了原仓库的维护状态。社区发布者仍然可以使用已经发布的工具，独立更新自己的模型。12 月 5 日的提交并不表示 Heretic 恢复了维护。

原作者在[告别信《Farewell》](https://github.com/p-e-w/heretic/issues/601)里解释，他希望保留当时的代码，避免后续无关的问题和合并请求堆积。他把是否继续开发的决定留给贡献者，没有指定继任者，也没有推荐某个平台。

## 查评测、维护和许可分别看哪份记录

**引用模型评测，先对上模型仓库和提交版本。** 即便用的都是 Heretic v2.1.0，两位发布者也可能选用不同的基础模型、改动目标和测试集。GabrielVidal 明确写了有意削弱拒答能力，并提醒不要让未主动选择这类模型的人接触其输出。关于这份模型卡的两组题目各自测了什么，见[Qwen4 社区版的拒答评测解读](/page/13b2ec8702d9.html)。

**判断工具还有没有人维护，看具体分支。** 核对最近修了什么、谁在审核改动、谁在发布版本。某个分支即使适配了新模型，也不能据此把它当成原作者指定的后续版本。

**分发前分别查代码和权重的许可。** Heretic 代码采用 AGPL-3.0，GabrielVidal 的这份社区模型卡标注的是 Apache-2.0。要分发修改后的模型，还得核对基础模型和派生版本各自的许可条件，不能把工具的代码许可直接套在模型权重上。
