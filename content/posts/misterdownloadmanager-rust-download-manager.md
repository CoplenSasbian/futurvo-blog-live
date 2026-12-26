---
title: "用 Mister Download Manager 定时下载文件，按类型接管浏览器下载"
date: 2026-12-26T02:40:00+08:00
summary: "实测 Windows 便携版下载 RTK 压缩包并核对 SHA-256。排队和定时只需便携版；要自动接收浏览器里的 ZIP 下载，还需安装版和扩展。"
tags: ["下载工具", "Mister Download Manager", "Rust", "Windows", "开源软件"]
recommend: 72
cover: /images/misterdownloadmanager-rust-download-manager/cover.svg
---

Mister Download Manager（MDM）是个免费开源的下载管理器。比如手头有六个大文件，想等晚上十点再下，每次只下两个，就可以把链接放进 MDM 的队列，设好开始时间和同时下载的文件数。如果服务器允许分段，MDM 还能用多个连接下载同一个文件。

用 Windows 便携版就能管理这些任务。经常从固定站点下载压缩包，不想每次都复制地址，可以改用安装版配合浏览器扩展，让 MDM 自动接收符合条件的下载。

## 用便携版下载一个文件

从[官网](https://misterdownloadmanager.com/)或 [GitHub Releases](https://github.com/anefzaoui/misterdownloadmanager/releases) 下载 Windows 版。我用的是 [v0.6.1](https://github.com/anefzaoui/misterdownloadmanager/releases/tag/v0.6.1) 的 `MisterDownloadManager-0.6.1-portable.zip`。解压后运行 `misterdownloadmanager.exe`，只下载普通文件可以跳过视频组件。

![Mister Download Manager 主界面](/images/misterdownloadmanager-rust-download-manager/main.png)

*图：便携版主窗口，左侧可以查看队列和未完成的任务。*

1. 在浏览器里复制文件的下载链接。例如在 GitHub Releases 里，复制具体压缩包的链接，别复制地址栏里的发布页网址。
2. 切到 MDM，按 **Ctrl+N**，确认地址后点 **OK**。
3. 在 **Download File Info** 核对文件名、大小和保存位置。现在就下，点 **Start Download**；准备放到晚上下，选 **Download Later**。

我选了立即下载，拿到 GitHub Releases 上的 RTK 压缩包（7.06 MB）。下载后核对文件的 SHA-256，与官方清单里对应的值一致。

![MDM 实际下载 RTK zip 完成](/images/misterdownloadmanager-rust-download-manager/download-complete.png)

*图：RTK 压缩包下载完成。这次实测只覆盖直接下载和文件校验，队列、续传和浏览器接管按官方文档说明。*

## 设置下载时间和同时下载的文件数

按[下载教程](https://github.com/anefzaoui/misterdownloadmanager/blob/main/docs/guide-first-download.md)，选 **Download Later** 后，任务会加入队列。把其余链接也这样加进去，检查队列里的文件，再用 **Scheduler** 设开始时间。

要按开头的计划下载六个压缩包，把[队列](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/queues-and-scheduler.md)的同时下载数从默认的四个改成两个，开始时间设为 22:00。到点后看哪些任务有下载进度，其余文件应当还在排队。

另一个设置是单个文件的连接数，默认为 [8 个连接](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/connections-and-speed.md)。它管的是一个文件能分几路下载，不影响队列同时下载的文件数。只有服务器限制单连接速度又允许更多连接时，增加连接数才可能有用。

我没有在同一台机器上对比 MDM、IDM 和 Motrix 的速度。项目方与 IDM 6.42 的对比用的是本地回环网络，数据没有经过你常用的下载站，不能据此判断换下载器会快多少。

## 检查大文件能否断点续传

下载大文件时，先看进度窗口里的 **Resume capability**。断点续传需要服务器能从文件中间的某个位置继续发送数据。按[官方续传说明](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/guide-resume-broken-download.md)：

- **显示 No**：服务器不支持分段，只能用一个连接，中断后得从头下载。浏览器扩展也无法改变这个限制。
- **支持续传**：先暂停一次，点 **Resume**，看进度能否从暂停的位置继续。
- **下载地址过期**：试 **Refresh download address** 更新链接。如果提示 **the file changed on the server**，说明服务器已经换了文件，只能选 **Redownload** 重新下载。

## 只把大压缩包交给 MDM

Windows 便携版不能接管浏览器。换安装版前，先看[浏览器集成说明](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/browser-integration.md)：扩展会把下载链接、来源页、该站点的 Cookie 和浏览器的 User-Agent 一起传给本机 MDM。如果某个站点的登录信息不适合交给下载器，可以把它列为例外，继续在浏览器里下。

![Mister Download Manager 下载安装与浏览器接管流程示意](/images/misterdownloadmanager-rust-download-manager/flow.svg)

*图：安装版通过本地助手和扩展接收浏览器下载。*

1. 从上面的 v0.6.1 发布页下载 `MisterDownloadManager-0.6.1-setup.exe`。这个版本的安装程序尚未签名，SmartScreen 可能提示风险。无法确认来源时不要继续安装。运行 `setup.exe` 时勾选 **Set up browser integration**，注册本地助手。
2. Firefox 115 及以上从 [Firefox 附加组件](https://addons.mozilla.org/firefox/addon/mister-download-manager/) 安装扩展。Chrome、Edge、Brave 等从 [Chrome Web Store](https://chromewebstore.google.com/detail/mister-download-manager/ejoleppdfgjdndddcjoehopknmlglojp) 安装，Chrome 和 Edge 至少要 109 版。
3. 在 MDM 的 **Options → General** 开启 **Use advanced browser integration**，勾选所用的浏览器。要只接收大压缩包，就在 **Options → File types** 里只留 ZIP，设好文件大小下限和例外站点。

找一个超过下限的 ZIP 链接，点开应当出现 **Download File Info**。再试一个小文件，确认它仍由浏览器下载。如果扩展图标出现红色 **!**，到 **Options → General → Test browser integration...** 检查连接。

遇到人机验证或一次性链接，按住 **Alt** 再点，让浏览器下载这一次。要停用自动接管，关闭 **Use advanced browser integration**。已经排好的任务仍可在 MDM 里管理。
