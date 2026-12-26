---
title: "Xbox PC App 用 Rust 重写：启动快 60%，内存降 70%，但还只是 Insider 预览"
date: 2026-12-26T09:00:00+08:00
summary: "微软把 Xbox PC App 用 Rust 重写了，Xbox Insiders 现在可以在 Xbox Labs 里试用。官方说启动到主页 1.7 秒，比当前 4.6 秒快约 60%，内存最多降 70%。Ars Technica 实测启动快了近 80%。但这是早期预览，功能完整性和稳定性还要看。"
tags:
  - Windows
  - Rust
  - Xbox
  - 微软
  - 新闻
cover: /images/xbox-pc-app-rust/cover.svg
recommend: 52
---

微软正在把 Xbox PC App 用 Rust 重写。2026 年 12 月，Xbox Labs 向 Xbox Insiders 推送了预览版。

## 官方数据

Xbox Labs 页面给的对比：

- 启动到主页：**1.7 秒**，比当前版本 **4.6 秒** 快约 60%。
- 内存占用：最多降低 **70%**。
- 测试设备是 ASUS ROG Ally X，官方说不同设备、网络、配置会有差异。

Ars Technica 的实测更激进：Rust 版启动时间快了近 80%。

## 怎么试

1. 打开 Xbox Insider Hub。
2. 进入 Previews → PC Gaming → Manage。
3. 选择 Xbox Labs，保存。
4. 在 Microsoft Store 里检查 Xbox PC App 更新。
5. 启动后就是 Rust 版。

想退回原版：退出 Xbox Labs 组，卸载 Xbox PC App，再从 Microsoft Store 重装。

## 要注意什么

- **早期预览**：官方说还在迭代，遇到问题可以随时切回。
- **功能完整性**：启动快、内存低不等于所有功能都和原版一致，预览版可能缺功能或有 bug。
- **仅限 Windows PC**：Xbox Labs 页面明确说移动端不可用。
- **数据是微软自己的**：1.7 秒/4.6 秒是 ROG Ally X 上的测试，你的电脑不一定一样。

## 意义

微软最近在多个项目里用 Rust：Windows 组件、Xbox PC App。原因很直接：**Rust 写出来的原生应用，启动和内存表现比 Electron/WebView 路线更好。** 但这是微软自己的产品，不是“Rust 万能”；预览版能不能变成稳定版，还要看后续。

一句话：**Xbox PC App 的 Rust 重写是个好信号，但现在还只是 Insider 的早期预览。**
