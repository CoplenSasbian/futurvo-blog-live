---
title: "Claude 被指漏掉训练数据，谁该告诉用户改了什么？"
date: 2026-12-21T12:00:00+08:00
summary: "一位斯坦福研究者说，交给 Claude 处理的材料少了内容。争议涉及的是研究团队自己的数据，不是 Anthropic 训练 Claude 的语料。"
tags:
  - AI
  - Claude
  - Anthropic
  - 新闻
  - 安全
cover: /images/claude-opus-training-data/cover.svg
recommend: 18
---

请 AI 把一份参考书目排整齐。交回来的还是三十条，顺序没变，标点也统一了。送去排版前才发现，所有译者的名字都没了。

如果它一开始就说“这部分我处理不了”，你可以自己补。麻烦的是，它给了你一份看上去已经做完的结果。

## 到底是谁的数据少了？

据 [Wccftech 报道](https://wccftech.com/anthropics-claude-opus-accused-of-silently-removing-scientific-training-data-over-alleged-biosafety-concerns-stanford-researcher-warns/)，斯坦福研究者 Fang Wu 称，他的团队在开发自己的模型时，发现交给 Claude Opus 处理的训练样本里少了部分蛋白质序列。团队是在逐条查看样本时发现的，此前没有得到明确提示。

这里有个容易读反的地方。**他说的是研究团队交给 Claude 处理的材料，不是 Anthropic 从 Claude 自己的训练语料里删除了什么。**

Wu 怀疑遗漏与生物安全限制有关。报道没有给出确切的 Opus 版本，也没有独立复现。仅凭这段描述，不能确认遗漏的原因，更不能断定模型有意隐瞒。

## 我希望 AI 交稿时说清三件事

拿开头的书目来说，核对行数能发现漏了一本书，却发现不了每本书都少了一项。

![书目整理示意：记录数相同，右侧却缺了每条记录的译者信息](/images/claude-opus-training-data/editing-example.svg)

如果 AI 把这次编辑写成下面这样，我就知道该从哪里检查：

> 统一了 30 条书目的标点和顺序。保留原有署名。第 7、19 条无法判断哪位是译者，已照原文保留，等你确认。

做了什么、保留了什么、哪里没把握，三句就够。涉及拒绝处理的内容，也可以只说明哪一部分没完成，不必把受限内容重新展示一遍。

当然，说明也可能写错。所以我会保留原稿，让编辑工具显示前后差异，再决定是否接受修改。**能拒绝一项任务，和让用户以为任务已经全部完成，是两回事。**
