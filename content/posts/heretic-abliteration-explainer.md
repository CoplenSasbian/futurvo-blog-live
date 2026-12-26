---
title: "Heretic 归档后，为什么还有新模型发布？"
date: 2026-12-25T10:50:00+08:00
summary: "2026 年 11 月 28 日，Heretic 作者将原仓库设为只读，没有指定继任者。一周后，社区仍在发布用旧版工具修改的模型。工具和模型分属两个仓库，更新和许可也要分开看。"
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

11 月 28 日，Heretic 作者宣布停止维护原项目。12 月 5 日，Hugging Face 上的 [Qwen4-35B-A3B-heretic 提交记录](https://huggingface.co/GabrielVidal/Qwen4-35B-A3B-heretic/commits/main)里却多了一个新版本。

**归档的是工具仓库，更新的是模型仓库。** Heretic 是修改模型的工具。工具停更后，别人仍能用已经发布的版本做出新模型。

![2026 年 11 月 8 日 Heretic v2.1.0 发布，11 月 28 日原仓库归档，12 月 5 日社区提交 Qwen4 修改版](/images/heretic-abliteration-explainer/timeline.svg)

## 作者没有指定继任者

Philipp Emanuel Weidmann 在[告别信《Farewell》](https://github.com/p-e-w/heretic/issues/601)里说，他希望保留当时的代码，避免后续无关的问题和合并请求堆积。他鼓励贡献者自行决定是否继续，但明确表示不指定接班人，也不推荐某个平台。

[Heretic 原仓库](https://github.com/p-e-w/heretic)现在只读。代码和历史版本仍然可查，原仓库不再接收修复。即使某个社区分支开始适配新模型，也不能把它当成原作者指定的后续版本。

## 工具版本和模型版本怎么区分

Heretic 能在不重新训练的情况下改变语言模型的行为。它默认减少拒答，也能让回答更短，减少对用户的迎合。单看名字里的 `heretic`，看不出发布者改了什么。

以这份 [Qwen4 社区模型卡](https://huggingface.co/GabrielVidal/Qwen4-35B-A3B-heretic)为例，作者 GabrielVidal 写明用的是 [Heretic v2.1.0](https://github.com/p-e-w/heretic/releases/tag/v2.1.0)。这个版本早在 11 月 8 日就发布了。模型卡还注明，作者有意削弱了拒答能力，不应让没有主动选择这类模型的人接触它的输出。

核对旧评测时，记下工具版本还不够。即使用了同一版 Heretic，两位发布者也可能选用不同的基础模型和测试集。**要复核某个分数，先对上模型仓库、提交版本和评测方法。**

如果团队依赖的是工具本身，就去看分支最近修了什么、谁在审核和发布。Heretic 代码采用 AGPL-3.0 许可；要分发改过的模型，还得另查基础模型和派生版本的许可。
