---
title: "GPUI Kit 1.1：Zed 的 GPUI 终于有了组件库，但别把它当成品框架"
date: 2026-12-26T07:00:00+08:00
summary: "Longbridge 的 GPUI Kit 在 12 月 14 日发布 1.0，12 月 21 日又更新到 1.1。它把 GPUI 从“能画界面”补到“有 75+ 组件、表格、编辑器、Dock、无障碍和测试”。但它是组件系统，不是另一个 GPUI，也不是开箱即用的完整应用框架。"
tags:
  - Rust
  - GPUI
  - GPUI Kit
  - GUI
  - 开源
cover: /images/gpui-kit-1-0/cover.svg
recommend: 74
---

Zed 的 GPUI 很火，但一直有个现实问题：**GPUI 只给你画界面的底层能力，按钮、表格、输入框、Dock、编辑器这些都要自己搭。** Longbridge 的 GPUI Kit 就是来补这一层的。

2026 年 12 月 14 日，GPUI Kit 发布 1.0；12 月 21 日更新到 1.1。官方把它定位成“production-ready Rust UI framework”，但更准确的说法是：**GPUI 之上的组件库和交互基础设施。**

## 它到底提供了什么

官方首页列的能力很具体：

- **75+ 组件和基础件**：Button、Input、Select、Table、Tree、Tabs、Dialog、Notification、Calendar、DatePicker 等。
- **复杂数据表格**：虚拟滚动、固定/可调整列、排序、单元格选择，官方说能处理几十万行。
- **虚拟列表**：只渲染可见范围，长列表滚动更稳。
- **代码编辑器**：Rope 文本结构，官方说 20 万行仍稳定，支持 Tree-sitter 高亮、LSP 诊断/补全/悬停。
- **Dock 布局**：可拖拽、可缩放、可序列化的面板布局。
- **主题系统**：浅色、深色和自定义主题，用语义 token 而不是到处写样式字段。
- **WebAssembly**：组件和示例可以跑在 wasm32-unknown-unknown。
- **无障碍**：AccessKit 的 role、name、state、关系、action 都接进交互层。
- **UI 集成测试**：在 headless 窗口里渲染真实组件，驱动鼠标键盘，断言状态、焦点、布局和无障碍。

1.1 又加了 Table/List/Tree 多选、TabBar 拖拽重排、可选底部 Dock、每个带标签组件暴露 `accessibility_id`，并修了一堆输入、文本选择、对话框和 RTL 问题。

## 三层结构

GPUI Kit 不是只有一个包，它分了三层：

- **gpui-component**：完整视觉和交互系统，75+ 组件，适合直接做产品。
- **gpui-base**：只保留焦点、选择、浮层定位、虚拟化、无障碍等行为，样式完全自己掌控。
- **gpui-shell**：让 JavaScript 扩展在同一进程里画真实界面，默认不授予任何能力，按需开放。

这个分层比“一个大而全的框架”更实际：想省事就用组件，想自己设计系统就用 base，想给产品加插件就用 shell。

## 和 GPUI 的关系

GPUI Kit 1.0 把默认后端从项目自己维护的 GPUI 快照切到了 **Zed 的独立 GPUI 0.3.0**。Longbridge 说从 1.0 开始，Kit 自己的公共 API 遵循语义化版本：1.x 只加功能、修 bug，不破坏 1.0 代码；GPUI 升级可能改 API，所以只放在 minor 版本里。

这解决了一个痛点：以前用 GPUI，要么跟 Zed 主仓库走，要么跟某个 fork 走，组件和底层版本容易对不上。现在 Kit 把组件层和 GPUI 底层分开，至少版本边界清楚了。

## 该不该用

- **想用 Rust 写信息密集的桌面应用**：GPUI Kit 是目前最像“能直接做产品”的 GPUI 方案，表格、编辑器、Dock 都是真需求。
- **只想写个小工具**：egui 可能更轻，GPUI Kit 的组件体系反而重。
- **想完全自定义视觉**：用 gpui-base，不要直接上 gpui-component。
- **需要插件/脚本扩展**：看 gpui-shell，但要注意它默认不授予能力，权限模型要自己设计。
- **不想碰新生态**：GPUI Kit 再成熟也是 2026 年的新项目，遇到问题大概率要自己读源码。

最后提醒：GPUI Kit 是 Apache-2.0，底层 GPUI 也是 Apache-2.0，但“组件库稳定”不等于“你的应用就稳定”。真正上线前，还是拿自己的重界面跑一遍内存、帧时间和无障碍测试。
