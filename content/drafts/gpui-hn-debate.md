---
title: "有了 egui，什么时候还值得选 GPUI？"
date: 2026-12-26T08:30:00+08:00
summary: "给三维视图加工具栏，我会用 egui。要把网页编辑器迁到 Rust，GPUI Kit 现成的树形控件和代码编辑器比帧时间更能说服我。"
tags:
  - Rust
  - GPUI
  - Hacker News
  - GUI
  - 观点
cover: /images/gpui-hn-debate/cover.svg
recommend: 60
---

给三维视图加几个滑块和按钮，我会用 egui。要把一款网页编辑器迁到 Rust，保留原来的分栏、标签页和代码高亮，我倒会先试 GPUI Kit。

在 [Hacker News 关于 GPUI Kit 1.0 的讨论](https://news.ycombinator.com/item?id=50892601)里，有人问：已经有 egui、Slint 和基于 Blitz 的 Dioxus Native，为什么还要选分支这么多的 GPUI？

TuxMark5 在回帖里提到，他选 GPUI 是因为原来用 CSS 写的间距、边框和布局，很多都能直接换成 Rust 方法调用，外观还能照旧。另一位开发者 the__alchemist 做的是三维分子查看器和桌面小工具。他认可 GPUI 在 Zed 编辑器里的表现，但自己的项目用 egui 就够了。

## GPUI Kit 能省下哪些工作

用 [egui](https://github.com/emilk/egui#why-immediate-mode) 加一个按钮，`if ui.button("Reset").clicked() { reset(); }` 就能把显示按钮和处理点击写在一处。给现有渲染窗口加几项开关，立即模式的好处就在这里。

[GPUI](https://github.com/zed-industries/gpui) 结合了立即模式和保留模式。视图可以把选中的文件、光标位置等状态存在 Rust 结构体里，状态改变后调用 `cx.notify()`，下一次渲染再根据状态生成界面元素。它提供布局和绘制能力，但用上 Zed 的框架，并不等于有了 Zed 的编辑器。

这也是我更愿意直接试 [Longbridge 的 GPUI Kit](https://github.com/longbridge/gpui-kit) 的原因。它在 GPUI 上提供了 75 种以上的组件和基础构件，包括支持语法高亮的代码编辑器、可停靠的面板和表格，还有无障碍支持和界面测试工具。[1.1 版](https://gpui-kit.com/releases/) 又给表格、列表和树加了多选，标签页也能拖动排序。要做一个左边文件树、右边多页编辑区的应用，这些功能不必从头写。

## 差了 0.11 毫秒，值不值得重写

[Minko Gechev](https://blog.mgechev.com/2026/12/09/gpui-vs-egui) 给自己的吉他练习软件做了几版界面，一屏显示 5 条立体声分轨、移动的播放头和 64 小节吉他谱。播放时 GPUI 平均每帧比 egui 快 0.11 毫秒；快速改谱时，egui 反而快了 0.09 毫秒。

![播放和改谱的平均每帧耗时对比，单位为毫秒。播放时 GPUI 用时更短，改谱时 egui 用时更短。](/images/gpui-hn-debate/frame-time.svg)

120 Hz 屏幕的每帧预算约为 8.33 毫秒。两者在这两项测试里的第 99 百分位耗时都没超过 1.85 毫秒。为了这点差距，我不会把现有的 egui 界面重写成 GPUI。

这款应用的常驻内存（RSS）差距更大：GPUI 是 **57.4 MB**，egui 是 **131.3 MB**，原来的 Tauri + React DOM 版本是 **870.7 MB**。不过，只把重绘频繁的区域改成 WebView 里的 canvas，作者测到的 RSS 就降到了 **325.3 MB**。已有网页应用如果主要想省内存，我会先试这一处改动。

这组数据来自 Apple M1 Pro，分辨率为 1440×900 @2×，使用 release 构建。GPUI 0.3 用 Metal，egui 0.31 用 OpenGL。换到 Windows，能省多少内存还得另测。

## 检查依赖版本和升级成本

GPUI 已有独立仓库，但还不到 1.0，官方明确说新版本可能改动 API。Kit 能帮你选一组匹配的依赖：[Kit 1.1 的默认配置](https://github.com/longbridge/gpui-kit/blob/v1.1.0/crates/kit/Cargo.toml)使用官方 GPUI，[工作区锁定的是 0.3.0](https://github.com/longbridge/gpui-kit/blob/v1.1.0/Cargo.toml)，另有可选的 GPUI Fast。照着主分支的例子写，仍可能和项目里的版本对不上。

我会挑一个能编辑文件的标签页来试：输入中文，拖动标签换位置，再切回来撤销一次。确认焦点、选区和撤销记录都跟着文件走，再升一次依赖，看看要改几处代码。如果这些交互还得自己重写，组件库能省下的时间就有限了。
