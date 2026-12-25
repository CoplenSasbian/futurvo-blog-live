---
title: "用 rustyfiles 备份文件，目录对比能代替复制校验吗？"
date: 2026-12-26T02:50:00+08:00
summary: "Windows 上，rustyfiles 可以用双栏筛出要复制的文件。目录对比会忽略两秒以内的时间差，复制校验则逐字节核对新副本，试用的便携版没有开启这项校验。"
tags:
  - Windows
  - 文件管理器
  - rustyfiles
  - Rust
  - 效率工具
recommend: 60
cover: /images/rustyfiles-windows-file-manager/cover.svg
---

原件和备份同名，大小相同，修改时间只差一秒。用 rustyfiles 对比两个文件夹，这两个文件不会被标出来。能放心删掉原件吗？

**先别删。** 目录对比只帮你挑出哪些文件可能需要再复制。要确认复制过去的内容和原件一致，还得单独开启逐字节校验。这次用的便携版里，`copy_verify = "off"`，这项校验是关着的。

[rustyfiles](https://github.com/gelenmedya/rustyfiles) 是用 Rust 编写的文件管理器，支持 Windows 和 macOS。这里用 Windows 版 v1.3.4 说明。启动、内存、首页和配置来自本机，以下双栏和复制操作依据官方文档。

![rustyfiles 双栏对比目录、核对复制方向、开启逐字节校验并复制差异项](/images/rustyfiles-windows-file-manager/flow.svg)

## 先让它和资源管理器并用

从 [GitHub Releases](https://github.com/gelenmedya/rustyfiles/releases) 下载。普通 x64 电脑选 `rustyfiles-win-Portable.zip`，ARM64 设备选 `rustyfiles-win-arm64-Portable.zip`，解压运行 `rustyfiles.exe`。官方推荐 Windows 11，Windows 10 测试较少。需要后台自动更新，可选对应的 `Setup.exe`。

官网是 [rustyfiles.com](https://rustyfiles.com)，另有 [SourceForge 镜像](https://sourceforge.net/projects/rustyfiles/)。项目方警告 `rustyfiles.org` 是仿冒站，分发的文件含挖矿程序。安装包尚未签名，Defender 可能报 `Trojan:Win32/WacatacB!ml`。项目方认为是误报，本次没有验证，遇到告警先停止运行。

本次运行 x64 便携版，首页显示“快速设置 0/8”。“用 rustyfiles 打开文件夹”、Dock 和“随 Windows 启动”都处于关闭状态。要在程序里打开压缩包，不必先把所有 ZIP 文件都关联给它。

![rustyfiles 首页](/images/rustyfiles-windows-file-manager/home.png)

## 把差异项复制到备份目录

按官方快捷键表，先用 `Ctrl+Shift+D` 打开双栏，分别进入原目录和备份目录。`F6` 切换当前操作的窗格。

1. 按 `Shift+F2` 比较两栏。另一栏缺少的文件，以及更新、更旧或大小不同的文件都会标出。修改时间相差两秒以内按相同处理。
2. 点 **Select what's different** 选中差异项。留意标记为“更旧”的文件，别用旧版本覆盖另一栏的新版本。
3. 需要核实副本内容，先开启逐字节校验。切到源文件所在的一栏，按 `Shift+F5` 复制到另一栏。别按成 `Shift+F6`，那是移动，会移走原件。
4. 遇到重名，可以替换、跳过或保留两者。拿不准就保留两份。

**校验只管这次复制的文件。** 开头那两个同名文件如果被跳过，原来的备份仍然没有得到验证。拿不准时，可以把原件另存一份并开启复制校验，先别覆盖旧备份。

下次还要核对这两个目录，可以把窗口保存成命名会话，再打开时双栏布局会一起恢复。

## 备份是压缩包怎么办

只想知道包里有什么，选中文件按 `Space`，独立预览程序 DirectLook 会列出内容。需要逐层查找文件，直接像打开文件夹一样打开压缩包。能否在里面改文件，取决于格式。

ZIP、7z 和 tar 能直接添加、删除和重命名文件；RAR 和 ISO 只能浏览。带密码的 ZIP、7z、RAR 也能打开。修改重要归档前，先留一份原包。

## 值得设成默认文件管理器吗

只为定期备份，我会保留资源管理器，核对目录时再开 rustyfiles。它的双栏和校验都不需要接管 `Win+E`。

在 Windows 11 家庭版 Build 26300（i9-12900H、16 GB 内存、Iris Xe）上，磁盘缓存已热，从启动到主窗口标题出现约 **282 ms**。主进程和辅助进程工作集共 **244.1 MB**，同机 [Arke 便携版](/page/arke-windows-file-manager.html) 刚启动时是 **138.6 MB**。

两个 `explorer.exe` 进程合计 **426.4 MB**，还负责桌面、任务栏等系统功能。以上都是单次观察，不能把差额算成替换后能省的内存，也看不出复制大批文件时谁更快。

要改变打开文件夹、`Win+E`、“此电脑”和回收站的默认程序，可在 Settings › Advanced 开启 **Set as default file manager**，想恢复时再关闭。另一个“作为 Windows shell 运行”仍是实验选项。
