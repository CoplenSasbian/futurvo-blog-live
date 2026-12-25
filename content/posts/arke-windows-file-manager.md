---
title: "Rust/GPUI 的 Arke 能否替代 Windows 资源管理器：下载、使用与回退"
date: 2026-12-26T03:00:00+08:00
summary: "Arke 是用 Rust 编写的 Windows 文件管理器，想替代系统资源管理器。本文实测便携版启动、内存、Quick Look 预览、标签页、搜索和双栏，并介绍压缩包与文件操作。"
tags: ["Windows", "文件管理器", "Arke", "Rust", "GPUI"]
cover: "/images/arke-windows-file-manager/cover.svg"
---

Arke 是 Koimsurai 维护的开源 Windows 文件管理器，用 Rust 和 GPUI 编写，发布为单个 exe。它面向经常在大目录里翻文件、同时开着多个文件夹，或希望窗口在文件操作进行时保持响应的 Windows 用户，目标是替代系统自带的文件资源管理器。

按官方说明，列目录、排序、缩略图、搜索和文件操作都不在界面线程上运行，因此一个离线网络共享或装有十万个文件的文件夹不应妨碍滚动、输入和切换标签页。这是项目的设计目标，不是本文的实测结论。当前正式版为 v0.15.0（2026-12-24 发布），要求 Windows 10 1809、Windows Server 2019 或更新版本，提供 x64 与 ARM64 版本。

![Arke 0.15.0 从下载、首次运行到常用功能、实测与限制的流程示意](/images/arke-windows-file-manager/flow.svg)

*图：本文的阅读顺序；这是流程示意，不是 Arke 界面截图。*

## 下载与安装

从官方 [GitHub Releases](https://github.com/Koimsurai/Arke/releases) 下载。多数普通电脑是 x64，ARM64 设备选文件名带 `-arm64` 的版本。官方提醒 `arke-explorer.com` 和 `github.com/arke-file-explorer` 分发的文件带有恶意软件，不要从这些渠道下载。

| v0.15.0 官方附件 | 架构 | 类型 | 大小 |
| --- | --- | --- | --- |
| [arke-0.15.0-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-setup.exe) | x64 | 安装版 | 约 21.4 MiB |
| [arke-0.15.0.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0.exe) | x64 | 便携版 | 约 67.5 MiB |
| [arke-0.15.0-arm64-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64-setup.exe) | ARM64 | 安装版 | 约 19.5 MiB |
| [arke-0.15.0-arm64.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64.exe) | ARM64 | 便携版 | 约 56.6 MiB |

- **安装版**：运行 `setup.exe`。可只为当前账户安装，不需要管理员批准；为所有用户安装时才需要管理员批准。装完会出现在开始菜单。
- **便携版**：单个 exe，放在任意文件夹即可运行，不进入开始菜单和“设置 › 应用”。功能和更新方式与安装版相同，设置同样保存在 `%APPDATA%\Arke`。

## 首次启动

首次启动会在标签页中打开欢迎页，可按习惯选择资源管理器、Total Commander、Directory Opus 或 Finder 式的操作方式与外观，也可以直接跳过。程序没有微软代码签名，SmartScreen 可能在首次运行时要求确认；正版首次启动本身不要求管理员权限。

![Arke 欢迎页](/images/arke-windows-file-manager/welcome.png)

*图：首次启动的欢迎页，可选择习惯的布局。*

## 实测：启动、内存和目录切换

测试环境：Windows 11 家庭版 Build 26300、Intel Core i9-12900H、16 GB 内存、Intel Iris Xe，使用 v0.15.0 便携版 `arke-0.15.0.exe`。实测数字来自这台机器上的单次观察，不是基准。

- **冷启动**：从进程启动到主窗口标题出现约 **288 ms**，磁盘缓存已热。
- **内存**：冷启动后主进程约 114.7 MB 工作集，辅助进程约 23.8 MB，合计约 **138.6 MB**。打开一个含 20 个子目录的图片目录后，主进程约 149.5 MB，辅助进程约 38.7 MB，合计约 **189.2 MB**。
- **目录切换**：在地址栏输入路径并回车，到列表出现约 **352 ms**（8 个项目的目录）。
- **对照**：本机 `explorer.exe` 两个进程工作集合计约 **426.4 MB**。Explorer 是常驻系统外壳，包含任务栏等，不能和独立文件管理器完全等价；在本次单次测量里 Arke 占用更低。

![Arke 打开图片目录](/images/arke-windows-file-manager/folder.png)

*图：打开图片目录后的列表视图，显示修改日期、类型和大小。*

本次还实测了 Quick Look 预览、Ctrl+T 新标签页、Ctrl+F 搜索和拆分双栏；文件复制/移动、压缩包和批量重命名没有逐项测试，下文相关说明依据官方文档。

## 标签页与双栏

实测按 Ctrl+T 会打开“前往文件夹”输入框，列出最近位置、常用位置和已打开的标签页；输入路径后按 Enter 会在新标签页打开。本次从 `shots` 标签页新开了 `images` 标签页，两个标签页可以独立切换。Ctrl+N 新建窗口，Ctrl+W 或 Ctrl+F4 关闭当前标签页，Ctrl+Shift+T 重新打开刚关闭的标签页并保留前进/后退历史，Ctrl+Tab 切换到下一个标签页。标签页可以固定、命名，拖出后成为独立窗口，也可以把文件直接拖到标签页上复制或移动进它的文件夹。

默认是单窗口模式：从其他程序请求打开的文件夹、Win+E 以及再次启动 Arke，都会在最近使用的窗口新增标签页；按住 Shift 点击任务栏的 Arke 按钮会开新窗口。

实测点“拆分为两个窗格”后，一个标签页会并排显示两个文件夹，每个窗格有自己的路径栏、视图按钮和筛选。本次左窗格保留 `images` 列表，右窗格独立导航到 `04-argus\shots` 并显示图片缩略图，两边互不影响。

![Arke 双栏：左侧 images 列表，右侧 shots 缩略图](/images/arke-windows-file-manager/dual-pane.png)

*图：拆分双栏后，左右窗格可以独立导航。*把文件夹拖到拆分按钮上，或在 Ctrl+T 输入框中按 Shift+Enter，可以在当前标签页旁打开该文件夹。Ctrl+Shift+S 开启或关闭同步浏览，Ctrl+Shift+D 比较两个文件夹的内容，Alt+C 把所选项目复制到另一个窗格，Alt+M 移动到另一个窗格。

## 搜索

实测按 Ctrl+F 会打开搜索面板，可选当前文件夹、含子文件夹、整台电脑，也有类型、大小、修改日期筛选和“搜索文件内容”开关。本次在 `images` 当前文件夹输入 `argus`，20 个项目里匹配到 1 个 `argus-windows-task-manager` 文件夹。

![Arke 当前文件夹搜索 argus](/images/arke-windows-file-manager/search.png)

*图：Ctrl+F 搜索当前文件夹，输入时即时筛选。*输入时文件名会边打边筛，可在面板中选择范围，也可用 `type:image;video` 按类型、`ext:pdf;docx` 按扩展名、`size:>10mb` 按大小、`dm:today` 按修改日期筛选。`content:"due date"` 搜索当前文件夹及子文件夹里 PDF 与 Office 文档的内容。

整机搜索依赖本地磁盘的文件名索引，只匹配名称，不搜索内容；目前子文件夹和整机搜索的结果只以详细信息列表显示，不提供图标或照片视图。它默认排除 AppData、ProgramData 下的临时文件、缓存、浏览器配置和 Windows 自己的存储，网络驱动器通常自动加入。未开启 Settings › Search › Live updates 时，Arke 关闭期间新增或改名的文件可能暂时搜不到；开启会安装一个需管理员批准的 Windows 服务，读取 NTFS 更改日志，让索引在启动时就是最新的。

## 预览与压缩包

实测选中 `01-main.png` 后按空格，会弹出 Quick Look 预览：显示图片、文件大小 314 KB、尺寸 1754×1192、修改时间，底部显示 1/16，可用方向键切换上一张/下一张，Esc 关闭。

![Arke Quick Look 预览图片](/images/arke-windows-file-manager/preview.png)

*图：选中图片按空格，Quick Look 直接预览，不需要打开图片查看器。*预览支持图片（含 SVG）、相机 RAW、PDF、Word、Excel、PowerPoint、带语法高亮的文本和代码、Markdown、压缩包、`.gz` 文件和文件夹；Quick Look 还能播放视频和音频，视频中按 K 播放或暂停、左右方向键前后跳 5 秒。预览不会下载仅保存在云端的文件，也不运行网页式预览。

zip、7z、tar（含 gz、xz、bz2、zst）和 RAR 可以直接当文件夹浏览、预览和提取，压缩输出 zip；zip 还支持在包内粘贴、重命名、删除，写入时先在新 zip 中完成再替换。RAR 以及 xz、bzip2、zstd 的 tar 依赖 Windows 11 内置的 libarchive，官方称 23H2 及之后版本可以全部读取。

## 文件操作

Ctrl+C、Ctrl+X、Ctrl+V 执行复制、剪切、粘贴，通过 Windows Shell 引擎进行并显示进度；Ctrl+Z 撤销，Ctrl+Y 或 Ctrl+Shift+Z 重做上一次文件操作，单个任务可以暂停。复制或移动遇到重名时，一个对话框集中列出冲突项，可逐项选择 Keep both、Replace 或 Skip，也可一次应用到全部。

F2 重命名，选中多项时进入批量重命名；Delete 或 Ctrl+D 送入回收站，Shift+Delete 永久删除；Ctrl+Shift+N 新建文件夹，Alt+Enter 查看属性，Ctrl+Shift+C 复制路径。拖动时按 Ctrl 复制、按 Shift 移动、按 Ctrl+Shift 创建快捷方式，规则与资源管理器相同。

## 限制

- **不替换打开/保存对话框**：安装 Arke 不会改变其他程序自己的打开、保存对话框；它也不让第三方插件在 Arke 内运行。
- **右键菜单是 Arke 自己的**：其他程序添加的 Windows 菜单项位于 More options 中，可在 Settings › Context menu 把常用的固定到一级菜单；按住 Shift 右键可直接显示完整的 Windows 菜单。
- **文件夹接管是可选项**：默认作为普通程序运行。开启实验性的 Open folders in Arke 后，会同时打开 Keep running after closing windows，从通知区域退出后 Win+E 又会打开资源管理器；任务栏的资源管理器图标也不会被它替代，官方建议取消固定该图标并改固定 Arke。
- **部分网络功能和标签有限制**：SFTP、WebDAV、FTP 位置仍是实验性功能，FTP 为明文被动模式；同步文件夹与仅在线文件的标签只保存在 Arke 自己的记录里，压缩包和手机上不支持标签。
- **新版本可能被杀毒软件拦截**：Arke 仍处于 0.x 阶段，可执行文件没有微软代码签名，部分杀毒软件会把每个新版本当作未知程序拦下，直到用户放行。

## 结论

Arke 面向的是不想被大目录和文件操作打断的 Windows 用户。按官方文档，它已经提供标签页、双栏、搜索、预览、压缩包和文件操作这些日常入口；本次单机实测只覆盖启动、内存、欢迎页和目录切换。想先试试，可以从便携版开始，拿自己最常用的目录体验；如果离不开其他程序的打开/保存对话框、资源管理器扩展或原生右键菜单，仍需要保留资源管理器。
