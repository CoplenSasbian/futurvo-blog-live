---
title: "Rust GUI 年度盘点：54 个项目，egui 和 GPUI 之外还有什么"
date: 2026-12-26T07:30:00+08:00
summary: "Fission 的 2026 Rust GUI 调查把 43 个老项目加 11 个新项目放在一起，用“文本框 + 二维码”测试输入法、无障碍和可用性。结果不是排行榜，但能看出 egui、GPUI、Slint、Dioxus、Tauri 之外还有哪些路线。"
tags:
  - Rust
  - GUI
  - egui
  - GPUI
  - Slint
  - 年度盘点
cover: /images/rust-gui-2026-wrap/cover.svg
recommend: 82
---

Rust GUI 这两年很热闹，但“哪个框架最好”一直很难回答。Fission 在 2026 年 12 月 13 日发了一篇 [Rust GUI Framework Wrap 2026](https://fission.rs/blog/rust-gui-wrap-2026/)，没有直接排名，而是把 54 个项目放在同一套小任务里看。

## 调查怎么做的

2025 年那份名单有 43 个项目，2026 年全部保留，又加了 11 个新名字：Blinc、GPUI Component、Pane UI、Ply、Rosin、SDL3、Tessera、undoredo、Windows Reactor、WxDragon、Yew。

测试任务很朴素：一个文本框、一个标签、一个二维码生成器。输入文字，让 Rust 库生成二维码，再显示图片。重点不是二维码，而是：

- 输入法能不能正常组合日文假名、选候选词、确认字符？
- 屏幕阅读器能不能读到标签？
- 回车到底是“确认输入”还是“打开第一条记录”？
- 同一个界面能不能带到 Android 和 iPhone？

## 结果怎么看

在同时有“无障碍”和“输入法”两项结果的 38 个项目里：

- 24 个输入法拿到绿色标记（包括需要额外配置的）。
- 19 个无障碍拿到绿色标记。
- 16 个两项都拿到。
- 12 个两项都拿到、可用性也拿到绿色：cacao、Crux、Dioxus、FLTK、Flutter Rust Bridge、GemGui、GPUI Component、Rinf、Slint、Tauri、WinSafe、WxDragon。

这个结果不是“这 12 个就是最好的”，而是说：**如果你在意输入法和无障碍，这 12 个至少在这两项上做过验证。** egui 和 GPUI 没有出现在这 12 个里，不代表不能用，而是这次测试里它们的输入法/无障碍组合没有拿满。

## 能带到手机上的路线

Fission 统计了至少 7 个项目有项目自己维护的 Android/iPhone 路线：Slint、Makepad、Blinc、Ply、Tessera、Dioxus、Tauri。注意这是“能装到手机上”的路线数量，不是“手机体验一样好”的评分。

## 对选型的启发

- **想要成熟、输入法和无障碍都稳**：Slint、Dioxus、Tauri、GPUI Component 值得优先看。
- **想要立即模式、写工具面板**：egui 仍然是最顺手的一类，但要自己补输入法和无障碍测试。
- **想要 GPU 加速、低内存**：GPUI / GPUI Component，但生态新，很多控件要自己搭。
- **想要跨手机**：先看 Slint、Dioxus、Tauri 这些有项目维护路线的。
- **不要只看 GitHub star**：输入法、屏幕阅读器、回车行为这些“小问题”，才是桌面应用真正难的地方。

一句话：**Rust GUI 已经不是“只有 egui”了，但选型要从你的用户怎么输入、怎么读屏、要不要上手机倒推。**
