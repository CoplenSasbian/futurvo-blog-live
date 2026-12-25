---
title: "要不要让 Mister Download Manager 接管浏览器下载？"
date: 2026-12-26T02:40:00+08:00
summary: "只想排队下载几个文件，便携版就够了。经常从固定站点下载，可以用安装版和扩展，只接管指定类型的链接。"
tags: ["下载工具", "Mister Download Manager", "Rust", "Windows", "开源软件"]
recommend: 72
cover: /images/misterdownloadmanager-rust-download-manager/cover.svg
---

如果只是想把几个大文件排到晚上下载，先别装浏览器扩展。免费的开源下载器 Mister Download Manager（MDM）用便携版就能排队和定时。经常从固定站点下载、每次都要复制一批链接，才值得让它接管浏览器。

至于换掉 IDM 或 Motrix 能不能更快，我没有做同机对比。项目方与 IDM 6.42 的速度对比用的是本地回环网络，不能告诉你常去的下载站有多快。

## 用便携版手动添加下载

从[官网](https://misterdownloadmanager.com/)或 [GitHub Releases](https://github.com/anefzaoui/misterdownloadmanager/releases) 下载 Windows 版。我用的是 [v0.6.1](https://github.com/anefzaoui/misterdownloadmanager/releases/tag/v0.6.1)。

只想手动下载，选 `MisterDownloadManager-0.6.1-portable.zip`，解压后运行 `misterdownloadmanager.exe`，可以跳过视频组件。想接管浏览器，才需要 `MisterDownloadManager-0.6.1-setup.exe`。

![Mister Download Manager 主界面](/images/misterdownloadmanager-rust-download-manager/main.png)

*图：便携版主窗口，左侧可以查看队列和未完成的任务。*

在浏览器里复制文件链接，切回 MDM 按 **Ctrl+N**，确认地址后点 **OK**。在 **Download File Info** 核对文件名、大小和保存位置，点 **Start Download**。如果想稍后再下，按[下载教程](https://github.com/anefzaoui/misterdownloadmanager/blob/main/docs/guide-first-download.md)添加地址后，改选 **Download Later** 加入队列，用 **Scheduler** 定时。

我用它下载了 GitHub Releases 上的 RTK 压缩包（7.06 MB）。下载后核对 SHA-256，与官方清单一致。

![MDM 实际下载 RTK zip 完成](/images/misterdownloadmanager-rust-download-manager/download-complete.png)

*图：RTK 压缩包下载完成。*

## 先看服务器支不支持续传

这次只验证了直接下载，没测续传、队列和浏览器接管。按[官方续传说明](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/guide-resume-broken-download.md)，下载大文件时先看进度窗口里的 **Resume capability**。显示 **No**，说明服务器不支持分段，只能用一个连接，中断后要从头下载。装扩展也改变不了这一点。

支持分段时，可以暂停一次，点 **Resume**，看进度能否从原处继续。链接过期可试 **Refresh download address**。如果提示 **the file changed on the server**，服务器已经换了文件，只能选 **Redownload** 重下。

别把连接数和任务数混在一起。MDM 默认每个文件用 [8 个连接](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/connections-and-speed.md)，只有服务器限制单连接速度又允许更多连接时，增加连接数才可能有用。要控制一次下几个文件，改的是[队列](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/queues-and-scheduler.md)，默认同时下四个。

## 只让 MDM 接管需要的链接

Windows 便携版不能接管浏览器。按[官方说明](https://github.com/anefzaoui/misterdownloadmanager/blob/v0.6.1/docs/browser-integration.md)，扩展除了发送下载链接，还会把来源页、该站点的 Cookie 和浏览器的 User-Agent 一起传给本机 MDM。不希望交给它处理的站点，可以排除。

![Mister Download Manager 下载安装与浏览器接管流程示意](/images/misterdownloadmanager-rust-download-manager/flow.svg)

*图：安装版通过本地助手和扩展接收浏览器下载。*

1. 运行 `setup.exe`，勾选 **Set up browser integration**，注册本地助手。v0.6.1 安装程序尚未签名，SmartScreen 可能提示风险。无法确认来源时不要继续安装。
2. Firefox 115 及以上从 [Firefox 附加组件](https://addons.mozilla.org/firefox/addon/mister-download-manager/) 安装扩展。Chrome、Edge、Brave 等从 [Chrome Web Store](https://chromewebstore.google.com/detail/mister-download-manager/ejoleppdfgjdndddcjoehopknmlglojp) 安装，Chrome 和 Edge 至少要 109 版。
3. 在 **Options → General** 开启 **Use advanced browser integration**，勾选浏览器。在 **Options → File types** 设文件类型、最小大小和例外站点。只想管理大压缩包，可以先只留 ZIP。

点一个符合条件的链接，应当出现 **Download File Info**。扩展图标出现红色 **!** 时，到 **Options → General → Test browser integration...** 检查连接。

碰到人机验证或一次性链接，按住 **Alt** 再点，让浏览器下载这一次。要彻底停用接管，关闭 **Use advanced browser integration**。已经排好的任务仍可在 MDM 里管理。
