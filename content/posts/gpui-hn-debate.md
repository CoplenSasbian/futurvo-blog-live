---
title: "Rust 界面选 egui 还是 GPUI？从工具栏到多标签编辑器的迁移取舍"
date: 2026-12-25T11:50:00+08:00
summary: "对照两份订单表源码，看看 egui 和 GPUI 怎样处理点击并更新画面。迁移网页编辑器时，还要考虑 GPUI Kit 能提供哪些控件、内存能省多少和升级要改多少代码。"
tags:
  - Rust
  - GPUI
  - Hacker News
  - GUI
  - 观点
cover: /images/gpui-hn-debate/cover.svg
recommend: 68
---

[egui](https://github.com/emilk/egui#why-immediate-mode) 和 [GPUI](https://github.com/zed-industries/gpui) 都能用 Rust 写图形界面。给现有三维视图加几个滑块和按钮，我会先用 egui。要把网页编辑器迁到桌面，保留文件树、分栏和可拖动的标签页，我会先试 GPUI 加上组件库 GPUI Kit。先看两个框架怎样处理同一次点击，再来看编辑器还得补哪些功能。

## 一次点击怎样更新选中的订单

假设窗口左边是订单表，右边是详情。用户点一行，要让这行高亮，右侧同时显示对应的客户和金额。两边都需要知道选中了哪一笔，所以程序只保存一个 `selected` 订单号。排序时行的位置会变，订单号不变。下面两段代码摘自本站 12 月 26 日发布的[订单表示例](/page/8032160c7e25.html)。

### egui 在描述控件时读取点击结果

egui 用立即模式：每次界面更新，程序根据当前数据调用控件函数，直接检查返回的交互结果。最短的例子是 `if ui.button("Reset").clicked() { reset(); }`。按钮显示在哪、点了做什么，都能在这一行找到。

[egui 订单表示例](/demos/rust-egui-gpui-cpp-gui-demo/egui-orders/src/main.rs)在绘制行时记下被点击的订单号，等表格处理完再更新应用状态。下面是同一次界面更新里的两处代码：

```rust
// 表格的行回调中
if row.response().clicked() {
    row_clicked = Some(order.id);
}

// 表格回调结束后
if let Some(id) = row_clicked {
    self.selected = Some(id);
}
```

下次绘制时，行高亮和详情都读 `self.selected`。`row_clicked` 只记这一次交互，`self.selected` 则要跨帧保存。给三维视图加工具栏也可以这样做：滑块改相机参数，渲染场景时读取同一组参数。

### GPUI 在事件回调里修改视图并通知更新

GPUI 结合了保留模式和立即模式。视图作为 Rust 对象保留选中的订单号，渲染时根据当前状态生成界面元素。用户稍后点击某一行时，先前注册的监听器才会运行。下面是 [GPUI 订单表示例](/demos/rust-egui-gpui-cpp-gui-demo/gpui-orders/src/main.rs)给行元素添加的回调，`id` 是这笔订单的编号：

```rust
.on_click(cx.listener(move |this, _, _, cx| {
    this.selected = Some(id);
    cx.notify();
}))
```

`this` 指向这个视图。第一行赋值改变选中项，`cx.notify()` 通知框架视图有变化；下次渲染再用新值决定行背景和右侧详情。排查「数据变了，界面还没变」时，就要同时看状态写到了哪个视图、修改后有没有通知。

## 迁移网页编辑器能复用哪些工作

在 [Hacker News 关于 GPUI Kit 1.0 的讨论](https://news.ycombinator.com/item?id=50892601)里，有人问：已经有 egui、Slint 和基于 Blitz 的 Dioxus Native，为什么还要选分支这么多的 GPUI？

回帖的 TuxMark5 看重的是布局。原来用 CSS 写的间距、边框和排列方式，很多能对应到 GPUI 的 Rust 方法调用，重写后仍能保留原来的外观。做三维分子查看器和桌面小工具的 the__alchemist 也认可 GPUI 在 Zed 编辑器里的表现，但他自己的项目用 egui 已经够了。

从网页迁过来，可以沿用原来的布局思路，已有的网页控件和交互代码还要找替代实现。GPUI 提供布局和绘制能力，并不附带 Zed 的整套编辑器。[Longbridge 的 GPUI Kit](https://github.com/longbridge/gpui-kit) 在其上提供 75 种以上的组件和基础构件，还有无障碍支持和界面测试工具。

例如，左侧文件树可以放进可停靠的面板，右侧标签页里放支持语法高亮的代码编辑器。[Kit 1.1](https://gpui-kit.com/releases/) 支持标签拖动排序，还给表格、列表和树加了多选。应用仍要决定每个标签对应哪个文件、文件何时保存、关掉标签时怎么处理未保存的改动。要让多选结果在排序后仍然对应原来的记录，应用还得提供稳定的标识，具体做法见 [GPUI Kit 1.1 的表格多选示例](/page/191844067f33.html)。

## 性能差距能否抵消重写成本

[Minko Gechev 的吉他练习软件对比](https://blog.mgechev.com/2026/12/09/gpui-vs-egui)在一屏里显示 5 条立体声分轨、移动的播放头和 64 小节吉他谱。测试机器是 Apple M1 Pro，分辨率为 1440×900 @2×，使用 release 构建。GPUI 0.3 用 Metal，egui 0.31 用 OpenGL。

播放时 GPUI 平均每帧用 0.79 毫秒，egui 用 0.90 毫秒，GPUI 少用 0.11 毫秒。快速改谱时顺序倒过来，egui 用 0.78 毫秒，GPUI 用 0.87 毫秒，egui 少用 0.09 毫秒。

![播放和改谱的平均每帧耗时对比，单位为毫秒。播放时 GPUI 用时更短，改谱时 egui 用时更短。](/images/gpui-hn-debate/frame-time.svg)

120 Hz 屏幕每帧约有 8.33 毫秒。两种框架在两项测试里的第 99 百分位耗时都不超过 1.85 毫秒。只看这两种操作，我会保留已有的 egui 实现。

如果问题是内存，选择就多了一种。这款应用的常驻内存（RSS）在 GPUI 下为 **57.4 MB**，egui 为 **131.3 MB**，原来的 Tauri + React DOM 版本为 **870.7 MB**。作者保留 WebView，只把频繁重绘的区域换成 canvas，RSS 就降到了 **325.3 MB**。网页应用可以先试这一处改动，再看是否还需要整套迁往 Rust。以上都是这款应用在 Mac 上的结果，Windows 需要另测。

## 用两个文件试迁移和升级

GPUI 已有独立仓库，版本仍低于 1.0，官方说明新版本可能改动 API。[Kit 1.1 的默认配置](https://github.com/longbridge/gpui-kit/blob/v1.1.0/crates/kit/Cargo.toml)使用官方 GPUI，[工作区锁定的是 0.3.0](https://github.com/longbridge/gpui-kit/blob/v1.1.0/Cargo.toml)，也可以选 GPUI Fast。试做时先看和项目版本对应的例子，主分支的代码可能用到了不同的接口。

我会先迁一个能编辑文件的分栏窗口。打开 A 和 B 两个文件，在 A 输入中文并选中一段文字，切到 B 编辑另一行。拖动标签交换位置，再回到 A 按一次撤销。检查输入焦点和选区是否跟着文件走，撤销是否只影响 A，B 的修改是否还在。

再升级一次依赖，重复这些操作，记下需要改哪些调用。如果组件已能处理大部分交互，GPUI Kit 可以省下编写控件的时间；如果还得重做焦点、选区和撤销逻辑，就要把这些工作算进迁移成本。
