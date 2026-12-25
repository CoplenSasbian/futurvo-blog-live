---
title: "用 Arke 整理 Windows 截图：左栏找目录，右栏逐张预览"
date: 2026-12-26T03:00:00+08:00
summary: "用 Arke v0.15.0 便携版实测：在 20 个目录中找到文章文件夹，旁边打开 16 张截图，按空格预览、方向键换图。双栏可以各用一种视图，不必接管资源管理器。"
tags: ["Windows", "文件管理器", "Arke", "Rust", "GPUI"]
recommend: 80
cover: "/images/arke-windows-file-manager/cover.svg"
---

整理博客配图时，左边是 20 个按文章命名的目录，右边是刚截的 16 张图。目录要看全名，截图要看缩略图。遇到 `01-main.png` 这样的文件名，光看名字很难知道截的是什么。

这次用 Arke 整理，最方便的是两个窗格能各用一种视图。左边留着目录列表，右边翻图，不用来回切窗口，也不用反复把列表改成大图标。

![Arke 用左栏筛选文章目录，右栏预览并切换截图](/images/arke-windows-file-manager/flow.svg)

## 用便携版打开图片目录

Arke 是 Koimsurai 用 Rust 和 GPUI 开发的开源文件管理器。v0.15.0 要求 Windows 10 1809、Windows Server 2019 或更新版本。试用选不带 `-setup` 的单个 exe，直接运行。

| v0.15.0 官方附件 | 架构 | 类型 | 大小 |
| --- | --- | --- | --- |
| [arke-0.15.0-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-setup.exe) | x64 | 安装版 | 约 21.4 MiB |
| [arke-0.15.0.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0.exe) | x64 | 便携版 | 约 67.5 MiB |
| [arke-0.15.0-arm64-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64-setup.exe) | ARM64 | 安装版 | 约 19.5 MiB |
| [arke-0.15.0-arm64.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64.exe) | ARM64 | 便携版 | 约 56.6 MiB |

以上文件来自 [GitHub Releases](https://github.com/Koimsurai/Arke/releases)。官方警告 `arke-explorer.com` 和 `github.com/arke-file-explorer` 分发的文件含恶意软件。程序没有微软代码签名，SmartScreen 可能提示确认。便携版首次启动无需管理员权限，设置保存在 `%APPDATA%\Arke`。

![Arke 欢迎页](/images/arke-windows-file-manager/welcome.png)

*首次启动的欢迎页可以选资源管理器、Total Commander、Directory Opus 或 Finder 式布局，也可以跳过。*

在 `shots` 标签页按 `Ctrl+T`，Arke 会先弹出“前往文件夹”，里面列着最近位置、常用位置和已打开的标签页。这次输入 `images` 的路径，按 `Enter` 后多出一个 `images` 标签页，原来的 `shots` 仍在。

![Arke 打开图片目录](/images/arke-windows-file-manager/folder.png)

## 用文章名筛选目标文件夹

在 `images` 按 `Ctrl+F`，搜索范围选“当前文件夹”，输入 `argus`，列表随输入筛选。20 个项目只剩一个：`argus-windows-task-manager`。这里找的是目录名，不必让 Arke 搜遍整台电脑。

![Arke 当前文件夹搜索 argus](/images/arke-windows-file-manager/search.png)

如果连上级目录也记不住，可以搜“整台电脑”。这个范围只查文件名索引，不查正文。想找今天改过的图片，试试 `type:image` 和 `dm:today`。

子文件夹和整机搜索结果只有详细信息列表，不能直接切到图标或照片视图。想看一组缩略图，先定位到文件夹，再打开它。

## 在右栏逐张检查截图

点“拆分为两个窗格”，左边保留 `images` 的列表，右边进入 `04-argus\shots`，改用缩略图。实测两个窗格各有自己的路径栏、视图和筛选，在右边切换目录或视图，左边仍停在原处。

![Arke 双栏：左侧 images 列表，右侧 shots 缩略图](/images/arke-windows-file-manager/dual-pane.png)

在截图目录选中 `01-main.png`，按 `Space` 打开 Quick Look。预览窗口显示文件大小 **314 KB**、尺寸 **1754×1192** 和修改时间，底部的 **1/16** 表示这是 16 张里的第一张。用左右方向键换图，按 `Esc` 返回列表。

![Arke Quick Look 预览图片](/images/arke-windows-file-manager/preview.png)

按官方说明，确认图片后，在左栏打开目标目录，回到右栏选中文件，按 `Alt+C` 复制到左边，`Alt+M` 则是移动。这次实测到预览和切换图片为止，没有实际移动文件。

如果整理的是两份备份，想知道哪些文件有差异、复制后怎么核对内容，可以看 [rustyfiles 的目录对比和复制校验](/page/rustyfiles-windows-file-manager.html)。

## 这次只试了小目录

在 Windows 11 家庭版 Build 26300（i9-12900H、16 GB 内存、Iris Xe）上，磁盘缓存已热，启动到窗口标题出现约 **288 ms**。另一次输入路径按回车，到列出 8 个项目约 **352 ms**。两个进程的工作集合计从刚启动的 **138.6 MB** 增至打开含 20 个子目录的文件夹后的 **189.2 MB**。

这些单次读数不能说明访问离线网络共享或含 10 万个文件的目录也一样流畅。为了整理截图，我会继续用便携版，不改 `Win+E` 的默认行为。

如果打开过实验选项 **Open folders in Arke**，关窗口后 Arke 仍会留在后台。按官方说明，从通知区域退出，`Win+E` 就会重新打开资源管理器。其他程序的“打开”和“保存”对话框始终不受影响。
