---
title: "Rust 2026 新库盘点：GPUI Kit、uv、Polars、Ratatui 之外还有什么"
date: 2026-12-26T08:10:00+08:00
summary: "2026 年的 Rust 生态不再只有 Web 后端。GUI 有 GPUI Kit、egui、Dioxus、Tauri；数据和 CLI 有 uv、Polars、Ratatui、Ruff；后端还是 Axum、Tokio、SQLx。按用途分，比按 star 排名更有用。"
tags:
  - Rust
  - 开源
  - GPUI
  - uv
  - Polars
  - 年度盘点
cover: /images/rust-2026-new-libraries/cover.svg
recommend: 68
---

Rust 的库越来越多，但“2026 年最火”这个问题很难有统一答案。按用途分，下面这些是今年讨论度比较高的项目。

## GUI / 桌面

- **[GPUI Kit](https://gpui-kit.com/)**：Longbridge 做的 GPUI 组件库，1.1 已有 75+ 组件、表格、编辑器、Dock、无障碍和测试。想用 Rust 写信息密集的桌面应用，值得先看它。
- **[egui](https://github.com/emilk/egui)**：立即模式 GUI，上手快，工具面板和调试界面首选。0.31 在 Minko Gechev 的测试里 RSS 131.3 MB，播放帧时间 0.90 ms。
- **[Dioxus](https://dioxuslabs.com/)**：React 风格的 Rust UI，支持桌面、Web、移动端。Fission 的 2026 调查里，Dioxus 在输入法、无障碍、可用性三项都拿到绿色。
- **[Tauri](https://tauri.app/)**：用 Rust 做后端、WebView 做前端，适合已有 Web 团队。体积比 Electron 小，但内存还是 WebView 级别。

## 数据 / CLI

- **[uv](https://docs.astral.sh/uv/)**：Rust 写的 Python 包管理器和项目工具，速度是最大卖点。Python 开发者今年很难绕开它。
- **[Polars](https://pola.rs/)**：Rust 写的 DataFrame 库，Python 侧也很火。适合大数据量、列式处理，不是 pandas 的简单替代。
- **[Ratatui](https://ratatui.rs/)**：终端 UI 库，TUI 工具的好选择。轻、快，适合 CLI 仪表盘和交互式工具。
- **[Ruff](https://docs.astral.sh/ruff/)**：Rust 写的 Python linter/formatter，速度快，已经成了很多 Python 项目的默认工具。

## 后端

- **[Axum](https://github.com/tokio-rs/axum)**：Tokio 官方的 Web 框架，类型安全、生态稳，适合新 Rust 后端。
- **[Tokio](https://tokio.rs/)**：异步运行时，Rust 网络服务的基础设施。
- **[SQLx](https://github.com/launchbadge/sqlx)**：异步 SQL 库，编译期检查查询，支持 Postgres/MySQL/SQLite。
- **[Serde](https://serde.rs/)**：序列化/反序列化事实标准，几乎所有 Rust 项目都会用到。

## 怎么选

- **写桌面应用**：GPUI Kit（重界面、低内存）或 egui（工具面板、快速迭代）。
- **写跨平台 Web 风格应用**：Tauri 或 Dioxus。
- **写 Python 工具链**：uv + Ruff。
- **做数据**：Polars。
- **写终端工具**：Ratatui。
- **写后端**：Axum + Tokio + SQLx + Serde。

一句话：**Rust 2026 的看点不是“又一个框架”，而是每个细分领域都有了能打的默认选项。**
