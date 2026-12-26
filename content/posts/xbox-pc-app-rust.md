---
title: "Xbox PC 应用 Rust 预览版不到两秒进主页，值得切换吗？"
date: 2026-12-25T10:30:00+08:00
summary: "微软和 Ars Technica 在两台掌机上都测到了两秒内打开 Xbox 主页。计时不含游戏加载，预览版还得通过 Xbox Insider Hub 加入，切回标准版要卸载重装。"
tags:
  - Windows
  - Rust
  - Xbox
  - 微软
  - 新闻
cover: /images/xbox-pc-app-rust/cover.svg
recommend: 52
---

打开 Xbox 主页，微软测到 **1.7 秒**，Ars Technica 测到 **1.84 秒**。同样不到两秒，怎么一家说快了六成，另一家却说省了将近八成时间？先看它们各自拿了哪个版本来比。

## 微软的 4.6 秒是哪一版

微软在 2026 年 12 月向 Windows PC 上的 Xbox Insider 开放了用 Rust 重写的 Xbox 应用。[Xbox Labs](https://labs.xbox.com/xbox-pc-app/) 把比较对象写成了 11 月改版的客户端，称首次加载最多快 60%，内存占用最多减少 70%。

![Xbox Labs 计时图：Current 为 10.7 秒，Coming soon 为 4.6 秒，开发中的 Rust 预览版为 1.7 秒](/images/xbox-pc-app-rust/startup-to-home.svg)

微软在 ASUS ROG Ally X20 上测了三版，从启动计到主页可以操作。图中 **4.6 秒那行标的是 Coming soon，Current 则是 10.7 秒**。从 4.6 秒到 1.7 秒，少等 2.9 秒，和微软说的约六成相符。但图上没写版本号，不能认定你手里的商店版就是 4.6 秒那一版。

## 换一台掌机，等到最后一张图加载完

[Ars Technica 的 Nick Indge](https://arstechnica.com/gadgets/2026/12/hands-on-with-microsofts-faster-lighter-rust-based-xbox-pc-app/) 用的是初代 ROG Xbox Ally，接电、联网，在 Windows 11 25H2 的桌面模式下测试 Xbox 应用。每个版本启动 5 次，每次都先关掉残留进程，用秒表从点击启动计到主页最后一张图片出现，取中位数。

Rust 预览版的启动时间中位数是 **1.84 秒**，比他从微软商店更新到的标准版缩短 **79.6%**。他还发现，两款旧版各启动了 8 个 WebView2 进程，预览版一个也没启动。连界面的实现方式都变了，不能把省下的时间和内存全算在 Rust 这门语言上。

如果你常在掌机桌面上打开 Xbox 挑游戏，这两组结果值得参考。至于点了「开始游戏」之后要等多久，或是掌机的 Xbox 全屏体验能快多少，这些数据都回答不了。

## 加入预览和切回标准版

这是 Windows PC 上的早期预览。本文没有加入 Insider，以下步骤来自 Xbox Labs。**切回标准版需要卸载并重装 Xbox 应用**。如果每天都要用这台电脑，又不想临时处理更新问题，可以等正式版。

1. 从微软商店获取 [Xbox Insider Hub](https://apps.microsoft.com/detail/9PLDPG46G47Z)，用微软账户登录。
2. 打开 `Previews → PC Gaming → Manage`，选择 `Xbox Labs`，向下滚动并点 `Save`。
3. 在 Microsoft Store 左侧打开「下载」，检查更新，更新 Xbox PC 应用后再启动。

要切回去，先回到同一个 `Manage` 页面，改选 `PC Gaming` 并保存。然后在 Windows「设置 → 应用 → 已安装的应用」里卸载 Xbox PC 应用，最后从微软商店重新安装。
