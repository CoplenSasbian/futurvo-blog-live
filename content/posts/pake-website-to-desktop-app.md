---
title: "把网站装成桌面应用，用 Edge 还是用 Pake 打包？"
date: 2026-12-25T15:00:00+08:00
summary: "独立窗口、桌面快捷方式和开机自启，Edge 都能做。想让网页笔记常驻托盘，点关闭后还能用快捷键唤起，再考虑用 Pake 打包。"
tags: ["Pake", "Rust", "Tauri", "桌面应用", "Windows"]
recommend: 48
cover: "/images/pake-website-to-desktop-app/cover.svg"
---

每天都要用的网页版笔记，能不能固定到任务栏，点一下就单独开个窗口？

**用 Windows 上的 Edge 就够了。** 打开笔记网站，点右上角「… → 更多工具 → 应用程序 → 将此站点安装为应用」。按[微软的说明](https://support.microsoft.com/zh-cn/topic/install-manage-or-uninstall-apps-in-microsoft-edge-0c156575-a94a-45e4-a54f-3a84846f6113)，即使网站没有提示安装，也能这样做。

在 `edge://apps` 里点应用的「详细信息」，可以固定到任务栏、创建桌面快捷方式、设置登录系统时自动启动，也能在这里卸载。

## 想让笔记常驻托盘，再考虑 Pake

如果你想让笔记应用启动时只显示一个托盘图标，按快捷键才显示窗口，写完点关闭又收回托盘，[Pake](https://github.com/tw93/Pake) 可以把这套操作写进安装包。

Pake 是用 Rust 和 Tauri 写的开源工具，支持 Windows、macOS 和 Linux。以下按 [V3.23.0 发布说明](https://github.com/tw93/Pake/releases/tag/V3.23.0)和官方文档整理，未在本机实测。

![Pake 的两条获取路线：下载官方预打包安装包，或用 CLI 在本地打包](/images/pake-website-to-desktop-app/flow.svg)

发布页已经有 Notion、Flomo、ChatGPT 等 15 个网站的安装包。Windows 按处理器架构选 `_x64.msi` 或 `_arm64.msi`。如果名单里有你用的网站，先装现成版本，试试能否登录、关掉窗口后再打开是否符合习惯。

## 先试登录，比看安装包大小更重要

例如 ChatGPT 的 Windows x64 安装包只有约 3.81 MiB，因为 Pake 用系统 WebView 显示网页，不必再带一份 Chromium。打开网页后要占多少内存，仍取决于网页和渲染引擎，不能从这几 MiB 推算。

这个选择也影响登录。Pake 有自己的 Cookie，浏览器里已经登录，应用里可能还得再登一次。如果邮件里的登录链接总被浏览器打开，在 Pake 里按 `Ctrl+Shift+L`（macOS 用 `Cmd+Shift+L`），把链接粘贴进去，让它在当前应用里打开。

但如果是 Google 等认证服务拒绝内嵌 WebView 登录，开新窗口也解决不了。[官方 FAQ](https://github.com/tw93/Pake/blob/V3.23.0/docs/faq.md) 建议改用普通浏览器、浏览器安装的应用或官方客户端。微信可能对使用非官方客户端的账号施加限制，建议直接用官方桌面版。

## 用一条打包命令设置托盘和快捷键

现成版本没开托盘，或网站不在名单里，才需要自己打包。Windows 上先准备 Node.js 22.12.0 及以上、Rust 1.85.0 及以上，以及 Visual Studio Build Tools，勾选「使用 C++ 的桌面开发」。

把第二行的网址换成自己的笔记网站：

```bash
pnpm install -g pake-cli
pake https://example.com --name Notes --show-system-tray --start-to-tray --hide-on-close true --activation-shortcut "CmdOrControl+Shift+P"
```

产物默认在当前目录。装好后，先看托盘里有没有图标，再按 `Ctrl+Shift+P` 唤出笔记。点窗口右上角的关闭按钮，再按一次快捷键，看看能否回到刚才的页面。

这几个选项要配合使用。`--show-system-tray` 打开托盘，`--start-to-tray` 才能让应用启动时不显示窗口。Windows 版点关闭默认退出，`--hide-on-close true` 改成只隐藏窗口。测试时别用 `Ctrl+W` 代替点关闭，它本来就只隐藏窗口。

默认会尝试回到上次访问的页面。如果你每次打开都想从笔记首页开始，但又想保留登录信息，打包时加 `--no-restore-last-url`。本地静态目录里有 `index.html`，也可以用 `pake ./dist --name MyTool` 打包。

这些都是[打包选项](https://github.com/tw93/Pake/blob/main/docs/cli-usage.md)，改了就得重新构建。要是试过 Edge，发现自己缺的只是任务栏上的一个入口，就不用再维护这份安装包了。
