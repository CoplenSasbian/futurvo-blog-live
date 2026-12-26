---
title: "在 Windows 上试用 WinRust：选装文件搜索、文件管理器和桌面外壳"
date: 2026-12-25T12:00:00+08:00
summary: "WinRust 可以只装文件管理器，也能替换任务栏和桌面。本文介绍 v0.8.9 的组件选择、按文件名和正文搜索的方法、开发者测速的适用范围，以及怎样恢复 Windows 原来的桌面和搜索。"
tags:
  - Windows
  - Rust
  - WinRust
  - 开源
  - 效率工具
cover: /images/winrust-windows-shell-rust/cover.svg
recommend: 72
---

[WinRust v0.8.9](https://github.com/HuhDept/WinRust/tree/v0.8.9) 是一套面向 Windows 10/11 x64 的开源桌面工具。开发者用 Rust 和 Win32 重做了任务栏、开始菜单、文件管理器、搜索和任务管理器等组件。项目采用 MIT 或 Apache-2.0 许可，可任选其一。

Windows 的 `explorer.exe` 除了打开文件夹，还负责桌面和任务栏，这部分功能称为桌面外壳。WinRust 把这些用途拆开了。想试试带标签页的文件管理器，可以保留原桌面；想换任务栏和开始菜单，可以先临时运行。文件搜索又是单独的组件，安装它会停用 Windows Search。

## 下载与试用任务栏

按 [v0.8.9 的安装说明](https://github.com/HuhDept/WinRust/tree/v0.8.9#install)，从 [GitHub Releases](https://github.com/HuhDept/WinRust/releases) 下载 `WinRust.exe`。项目方说明 `winrust.com` 并非其官网。安装器尚未做代码签名，需要以管理员身份运行，建议先用虚拟机或备用机。

安装器会尝试创建系统还原点，但前提是已经开启系统保护，而且 Windows 通常限制为 24 小时内一次。如果打算替换桌面，先记住文末不依赖开始菜单的恢复方法。

还没安装任何组件时，选 `Try for 15 minutes without installing`，可以临时体验任务栏、开始菜单和快捷设置。时间到了，临时程序会退出，Windows 任务栏恢复。这个模式不能用来测试文件搜索和复制。

## 按用途选择安装组件

安装器的界面像一个小桌面，每个窗口和任务栏都代表一个组件。首次安装时，磁盘分析、图片查看器和设置已预选。先取消不需要的项，再点选要试的组件，按 `Install`。遇到替换提示，确认要改动哪些 Windows 功能后再继续。

- **只想试用文件管理器**：选 `rust-explorer-app`。从开始菜单的“WinRust Explorer”打开，仍用 Windows 原任务栏，无需装 `topbar`。
- **想按文件名或正文搜索**：选 `rust-search`。它会停用 Windows Search 服务并隐藏任务栏搜索框。如果日常靠系统搜索找文档，先检查原来的索引范围。
- **想换任务栏和桌面**：`topbar` 会隐藏原任务栏；`rust-explorer` 依赖 `topbar`，还会接管文件夹、驱动器和桌面，Explorer 不再担任系统外壳。注意它和带 `-app` 后缀的独立版有区别。

## 按文件名找合同，或在正文里搜条款

安装搜索组件后，按 `Alt+Space` 打开搜索。假设要找一份采购合同，记得文件名里有“采购”，就输入 `采购`。`rust-search` 利用 NTFS 的主文件表（MFT）建立文件名索引，查询时可以直接查索引，省去逐层打开目录的时间。

如果只记得合同里有“违约金”三个字，输入 `text:违约金`。这次程序需要读取文本、PDF 和 Office 文档，默认范围是当前用户目录。合同如果放在其他盘，例如 `D:\Contracts`，可以把范围和文件类型写进查询：`text:违约金 *.pdf D:\Contracts`。这样只查该目录的 PDF；合同也可能是 Word 文档时，就不要限定 `*.pdf`。

正文搜索第一次读文件可能要几分钟，后续才有缓存可用。[Windows Search 也会建立索引](https://support.microsoft.com/en-us/windows/search-indexing-in-windows-10-faq-da061c83-af6b-095c-0f7a-4dfecda4d15a)，能按设置索引文件名和正文。若主要靠条款找合同，先确认 Windows 有没有把合同目录和对应文件类型的内容编入索引，再决定是否更换。

## 开发者测的搜索、复制和压缩速度

本文没有在本机替换桌面。以下均为[开发者的测试](https://github.com/HuhDept/WinRust/tree/v0.8.9#benchmark)，环境是 Windows 11 IoT Enterprise 10.0.26300、RTX 4060 Laptop、NTFS。

项目介绍里的“快 185 倍”来自一次文件名查询：`rust-search` 查整个 C 盘已经建好的索引，用了 **45 毫秒**；`dir /s` 从一个文件夹开始逐层遍历，用了 **8,340 毫秒**。两者搜索范围不同，查索引的一方也不用现场遍历磁盘。Windows Search 没有参加这次比较，正文检索也不在测试之内。

同一台电脑上，复制 5,000 个小文件和复制一个大文件的结果差别很大。

| 操作 | 对照组 | WinRust |
| --- | ---: | ---: |
| 打开文件夹窗口 | 420 毫秒 | 60 毫秒 |
| 复制 5,000 个小文件，共约 160 MB | 16.3 秒 | 2.3 秒 |
| 复制一个 1 GB 文件 | 0.58 秒 | 0.60 秒 |
| 把同一批小文件打成 ZIP | 48.4 秒 | 0.75 秒 |

打开窗口取了 5 次的中位数。复制对比的是 Windows 的 `IFileOperation` 和 WinRust 自己的复制实现；ZIP 对照组是 PowerShell 的 `Compress-Archive`。复制和压缩都只跑了一次，源文件刚写完，还在内存缓存里。WinRust 生成的 ZIP 略大，为 0.9 MB，对照组为 0.7 MB。

经常复制几千个小文件，可以用独立版和资源管理器分别复制同一份项目目录，源盘和目标盘都保持不变，再比较耗时。平时只复制单个大文件，这组 1 GB 的结果看不出更换文件管理器的好处。

## 桌面外壳和搜索索引占多少内存

![WinRust 四个进程占 46 MB，索引另占 53 MB，合计 99 MB；原版 Explorer 的窗口未关闭](/images/winrust-windows-shell-rust/shell-memory.svg)

开发者记录的 **46 MB** 是四个外壳进程的合计。要保留文件名索引，再加 **53 MB**，合计 **99 MB**。对照的 `explorer.exe` 占 **366 MB**，测量时还开着窗口。两边桌面状态不同，不能据此认定替换后能省下 87% 的内存。

## 恢复 Windows 桌面和搜索

按[项目卸载说明](https://github.com/HuhDept/WinRust/tree/v0.8.9#remove)，在安装器首页选 `Remove WinRust`，或进入“设置 → 应用 → 已安装的应用”，找到 WinRust 并卸载。卸载会按安装前保存的设置恢复 Windows Search、任务栏、Explorer 和相关服务。

如果桌面和任务栏都不见了，按 `Ctrl+Alt+Del` 打开任务管理器，选“运行新任务”，输入 `explorer.exe` 并确认，再执行卸载。恢复后，打开原来的搜索框查一份已知文件，再打开它所在的文件夹，检查搜索和文件管理入口是否都已恢复。
