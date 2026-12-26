---
title: "在 Windows 上把网站装成桌面应用，选 Edge 还是 Pake？"
date: 2026-12-25T15:00:00+08:00
summary: "Edge 可以给网页笔记创建独立窗口和任务栏图标。Pake 能把托盘和快捷键设置写进安装包，但有些网站不允许在内嵌窗口里登录。"
tags: ["Pake", "Rust", "Tauri", "桌面应用", "Windows"]
recommend: 48
cover: "/images/pake-website-to-desktop-app/cover.svg"
---

给每天都用的网页版笔记单开一个窗口，固定到任务栏，切换时就不用在一排标签页里找了。在 Windows 上，可以直接用 Edge 把网站安装为应用，或者用 [Pake](https://github.com/tw93/Pake) 把网址打包成一个可以安装的桌面程序。

两种做法打开的都是原来的网站。**只想单独开个窗口，用 Edge 就够了。** 如果想让笔记平时留在系统托盘里，按快捷键才显示，写完点关闭又回到托盘，可以用 Pake 把这些行为写进安装包。

## 用 Edge 把笔记网站固定到任务栏

在 Edge 打开笔记网站，点右上角「… → 更多工具 → 应用程序 → 将此站点安装为应用」。按[微软的说明](https://support.microsoft.com/zh-cn/topic/install-manage-or-uninstall-apps-in-microsoft-edge-0c156575-a94a-45e4-a54f-3a84846f6113)，即使网站自己没有提示安装，也能这样做。

在地址栏输入 `edge://apps`，打开这款应用的「详细信息」，选固定到任务栏。关掉窗口，再点任务栏图标，看看能否直接打开笔记。要创建桌面快捷方式、设置登录 Windows 时自动启动，或试完想卸载，都能在这里操作。

## 选择 Pake 现成安装包或自行打包

Pake 是用 Rust 和 Tauri 写的开源打包工具，支持 Windows、macOS 和 Linux。它用系统的 WebView 在应用窗口里显示网页，不必在安装包里再带一份 Chromium。例如 ChatGPT 的 Windows x64 安装包约 3.81 MiB。网页打开后占多少内存，还要看网页内容和渲染引擎，不能从安装包大小推算。

下面的版本、命令和操作按 [V3.23.0 发布说明](https://github.com/tw93/Pake/releases/tag/V3.23.0)和官方文档整理，未在本机实测。

![Pake 的两条获取路线：下载官方预打包安装包，或用 CLI 在本地打包](/images/pake-website-to-desktop-app/flow.svg)

发布页提供了 Notion、Flomo、ChatGPT 等 15 个网站的安装包。如果用的是其中一个，先按 Windows 电脑的处理器架构下载 `_x64.msi` 或 `_arm64.msi`。装好后先试登录，再看点关闭按钮后窗口和托盘图标有什么变化。

网站不在名单里，或现成版本的托盘和快捷键设置不合用，再考虑自己打包。

## 判断网站能否在 Pake 里登录

Pake 有自己的 Cookie。在浏览器里已经登录的账号，第一次打开 Pake 应用时可能还得重新登录。

- **邮件里的登录链接打开了普通浏览器。** 回到 Pake 应用，按 `Ctrl+Shift+L`（macOS 用 `Cmd+Shift+L`），把登录链接粘贴进去，在当前应用里打开。
- **Google 等认证服务明确拒绝内嵌 WebView 登录。** 这时换个窗口打开链接也无效。[官方 FAQ](https://github.com/tw93/Pake/blob/V3.23.0/docs/faq.md) 建议改用普通浏览器、浏览器安装的应用或官方客户端。

微信可能对使用非官方客户端的账号施加限制，建议直接用官方桌面版。

## 把笔记网站打包成常驻托盘的应用

在 Windows 上自行构建需要 Node.js 22.12.0 及以上、Rust 1.85.0 及以上，以及 Visual Studio Build Tools。安装 Build Tools 时勾选「使用 C++ 的桌面开发」。下面用 pnpm 安装 Pake 命令行工具，再把笔记应用命名为 Notes。运行前把第二行的 `https://example.com` 换成自己的笔记网站。

```bash
pnpm install -g pake-cli
pake https://example.com --name Notes --show-system-tray --start-to-tray --hide-on-close true --activation-shortcut "CmdOrControl+Shift+P"
```

打包结果默认放在当前目录。安装后，按平时记笔记的顺序检查这几个[打包选项](https://github.com/tw93/Pake/blob/main/docs/cli-usage.md)有没有生效：

1. **启动 Notes。** `--show-system-tray` 打开托盘图标，配合 `--start-to-tray`，启动时应当只看到托盘图标，不弹出窗口。
2. **按 `Ctrl+Shift+P`。** 这是命令里 `--activation-shortcut` 在 Windows 上对应的快捷键。唤出窗口后，打开一篇笔记。
3. **点右上角的关闭按钮，再按一次快捷键。** Windows 版默认点关闭就退出，`--hide-on-close true` 把它改成只隐藏窗口。这时应该能回到刚才的笔记。别用 `Ctrl+W` 代替点关闭，它本来就只隐藏窗口，测不出这个选项有没有生效。

完全退出再启动时，Pake 默认会尝试恢复上次访问的页面。想保留登录信息，但每次从笔记首页开始，可以在打包时加 `--no-restore-last-url`。这些选项改了就得重新构建。

Pake 也支持本地静态网页。例如 `./dist` 目录里有 `index.html`，可以用 `pake ./dist --name MyTool` 打包。
