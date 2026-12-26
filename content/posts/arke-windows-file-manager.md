---
title: "用 Arke 双栏整理 Windows 截图：按文章名找目录，逐张预览再复制"
date: 2026-12-26T03:00:00+08:00
summary: "Arke 能在同一窗口里把目标文件夹排成列表，把待整理的截图显示为缩略图。用 v0.15.0 便携版从 20 个文章目录中找到目标，按空格预览 16 张截图，保留 Win+E 原来的打开方式。"
tags: ["Windows", "文件管理器", "Arke", "Rust", "GPUI"]
recommend: 80
cover: "/images/arke-windows-file-manager/cover.svg"
---

Arke 是 Koimsurai 用 Rust 和 GPUI 开发的开源 Windows 文件管理器。整理文件时，可以在一个窗口里并排打开两个目录，各自设置视图和筛选条件。这样，挑文件和找存放位置就能同时进行。

以给博客文章配图为例。`images` 里有 20 个按文章命名的子目录，要看清长目录名，适合用列表。`04-argus\shots` 里有 16 张截图，单看 `01-main.png` 很难判断画面内容，适合先看缩略图，再放大确认。下面用 Arke v0.15.0 便携版把这两个目录摆到一起。

![Arke 用左栏筛选文章目录，右栏预览并切换截图](/images/arke-windows-file-manager/flow.svg)

## 下载与系统架构对应的便携版

Arke v0.15.0 要求 Windows 10 1809、Windows Server 2019 或更新版本。下表是 [GitHub Releases](https://github.com/Koimsurai/Arke/releases) 的官方附件。选好 x64 或 ARM64 后，想直接运行就下载名称里不带 `-setup` 的 exe。

| v0.15.0 官方附件 | 架构 | 类型 | 大小 |
| --- | --- | --- | --- |
| [arke-0.15.0-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-setup.exe) | x64 | 安装版 | 约 21.4 MiB |
| [arke-0.15.0.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0.exe) | x64 | 便携版 | 约 67.5 MiB |
| [arke-0.15.0-arm64-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64-setup.exe) | ARM64 | 安装版 | 约 19.5 MiB |
| [arke-0.15.0-arm64.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64.exe) | ARM64 | 便携版 | 约 56.6 MiB |

请核对下载来源。官方警告，`arke-explorer.com` 和 `github.com/arke-file-explorer` 分发的文件含恶意软件。官方程序没有微软代码签名，SmartScreen 也可能提示确认。

便携版首次启动无需管理员权限，设置保存在 `%APPDATA%\Arke`。欢迎页可以选资源管理器、Total Commander、Directory Opus 或 Finder 式布局。想先试双栏，也可以跳过这一步。

![Arke 欢迎页](/images/arke-windows-file-manager/welcome.png)

## 保留截图目录，另开标签页找文章

先打开存放截图的 `shots`。在这个标签页按 `Ctrl+T`，弹出的“前往文件夹”会列出最近位置、常用位置和已打开的标签页。这次输入 `images` 的路径，按 `Enter`，新标签页就列出了文章目录，原来的 `shots` 仍在。

![Arke 打开图片目录](/images/arke-windows-file-manager/folder.png)

在 `images` 里按 `Ctrl+F`，范围选“当前文件夹”。这次要找的是存放 Argus 配图的目录。输入 `argus`，列表就从 20 项缩小到 1 项：`argus-windows-task-manager`。

![Arke 当前文件夹搜索 argus](/images/arke-windows-file-manager/search.png)

如果记不清图片放在哪一级目录，可以改搜“整台电脑”。它查的是文件名索引，不能搜正文。要找今天修改过的图片，可以试试 `type:image` 和 `dm:today`。搜索子文件夹或整台电脑时，结果只能用详细信息列表显示；想切到图标或照片视图，先打开图片所在的文件夹。

## 拆成双栏，在右边连续预览

标签页用来保留位置。要同时看见两处内容，点“拆分为两个窗格”。左边保留 `images` 列表，右边进入 `04-argus\shots`，切换到缩略图。实测两栏各有自己的路径栏、视图和筛选，右边换目录、改视图，左边的列表都不动。

![Arke 双栏：左侧 images 列表，右侧 shots 缩略图](/images/arke-windows-file-manager/dual-pane.png)

选中右边的 `01-main.png`，按 `Space` 打开 Quick Look。这张图的大小是 **314 KB**，尺寸为 **1754×1192**，窗口里还能看到修改时间。底部显示 **1/16**，表示当前是 16 张里的第一张。按左右方向键就能来回对照两张截图，不用关掉预览再打开下一张。选好后按 `Esc` 返回列表。

![Arke Quick Look 预览图片](/images/arke-windows-file-manager/preview.png)

## 把选中的图片复制到另一栏

本次实测到预览和换图为止，没有实际复制或移动文件。按官方说明，跨栏操作的方向取决于**当前在哪一栏选文件**。

1. 在左边打开 `argus-windows-task-manager`，确认路径栏已进入这篇文章的目录。停在上一级 `images` 就会把图片放错位置。
2. 回到右边的 `shots`，选中要用的截图。
3. 按 `Alt+C` 复制到左栏，检查左边是否出现了选中的文件。想保留整套原始截图，就不要用 `Alt+M`，它会把文件移走。

如果整理的是两份备份，想知道哪些文件有差异、复制后怎么核对内容，可以看 [rustyfiles 的目录对比和复制校验](/page/d42f4c6d9848.html)。

## 小目录实测与恢复资源管理器入口

在 Windows 11 家庭版 Build 26300（i9-12900H、16 GB 内存、Iris Xe）上，磁盘缓存已热，启动到窗口标题出现约 **288 ms**。另一次输入路径按回车，到列出 8 个项目约 **352 ms**。两个进程的工作集合计从刚启动的 **138.6 MB** 增至打开含 20 个子目录的文件夹后的 **189.2 MB**。

这些是单次读数，不能据此推断访问离线网络共享或打开含 10 万个文件的目录时要等多久。只为整理截图，我会保留便携版，需要时打开，不改 `Win+E`。

如果已经开启实验选项 **Open folders in Arke**，关掉窗口后 Arke 仍会留在后台。按官方说明，从通知区域退出 Arke，`Win+E` 就会重新打开资源管理器。其他程序的“打开”和“保存”对话框始终不受影响。
