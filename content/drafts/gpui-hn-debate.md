---
title: "GPUI 为什么有人爱有人嫌：Hacker News 吵完之后，怎么看"
date: 2026-12-26T08:30:00+08:00
summary: "Hacker News 上有人问：有 egui、Slint、Dioxus，为什么还要 GPUI？答案不复杂：GPUI 是 Zed 的 GPU 保留模式框架，内存低、帧时间好，但生态新、fork 多、控件要自己搭。爱和嫌，说的其实是同一件事。"
tags:
  - Rust
  - GPUI
  - Hacker News
  - GUI
  - 观点
cover: /images/gpui-hn-debate/cover.svg
recommend: 60
---

Hacker News 上有个帖子标题很直接：**“我不理解为什么有人喜欢 GPUI，明明有更好的 Rust GUI 框架。”** 下面提到的替代品包括 egui、Slint、Dioxus Native 等。

这个争论其实把 GPUI 的优缺点都说清楚了。

## 喜欢 GPUI 的人看重什么

- **GPU 保留模式**：界面只在状态变化时重绘，不是每帧重画。
- **内存低**：Minko Gechev 的实测里，GPUI 0.3 的 RSS 是 57.4 MB，egui 0.31 是 131.3 MB，Tauri/React DOM 是 870.7 MB。
- **帧时间好**：同一测试里，GPUI 播放场景 0.79 ms，egui 0.90 ms，都远低于 120 Hz 的 8.33 ms 预算。
- **Zed 同款**：Zed 编辑器就是 GPUI 写的，性能和体验有实际产品背书。
- **GPUI Kit 1.1**：现在有 75+ 组件、表格、编辑器、Dock、无障碍和测试，不再是什么都要自己写。

## 嫌弃 GPUI 的人担心什么

- **生态新**：很多控件、文档、第三方库不如 egui/Slint 成熟。
- **fork 多**：GPUI 长期和 Zed 主仓库绑定，社区 fork 多，版本容易对不上。GPUI Kit 1.0 切到 Zed 独立 GPUI 0.3.0 后才好一些。
- **API 变动**：GPUI 升级可能改 API，应用要跟着改。
- **不是跨平台都一样**：Minko 的测试是 Apple M1 Pro + Metal，Windows/Linux 的体验要单独测。
- **学习曲线**：保留模式、Entity、Context、Render trait，对新手不如 egui 直观。

## 吵完之后怎么看

这场争论没有“谁赢”。它其实是两个问题：

1. **你要写什么？** 工具面板、调试界面，egui 更快更省心；信息密集的桌面应用、追求低内存和高帧率，GPUI/GPUI Kit 更合适。
2. **你愿意承担多少生态风险？** 选 GPUI 就是选了一个更年轻、但性能更好的路线；选 egui/Slint 就是选了更成熟、但可能更重或更慢的路线。

我的看法：**GPUI 值得被喜欢，但不值得被神化。** 它的性能数据是真的，生态短板也是真的。先拿自己的界面跑一遍，再决定要不要押注。
