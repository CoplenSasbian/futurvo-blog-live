---
title: "WinRust 搜索快 185 倍，比的是 Windows Search 吗？"
date: 2026-12-25T12:00:00+08:00
summary: "WinRust 查文件名用时 45 毫秒，对手是逐目录查找的 dir /s。换成查文档正文、复制大文件，结果就不同了。安装搜索组件还会停用 Windows Search。"
tags:
  - Windows
  - Rust
  - WinRust
  - 开源
  - 效率工具
cover: /images/winrust-windows-shell-rust/cover.svg
recommend: 72
---

如果只是想更快找到文件，我不会为「快 185 倍」换掉 Windows 桌面。这个数字只适用于开发者测的那次文件名查询。要是你记得合同里的一句话，却忘了文件名，WinRust 第一次找它可能得花几分钟。

[WinRust v0.8.9](https://github.com/HuhDept/WinRust/tree/v0.8.9) 是面向 Windows 10/11 x64 的第三方桌面工具。开发者用 Rust 和 Win32 重做了任务栏、开始菜单、文件管理器、搜索和任务管理器等组件，可以按需选装。

## 45 毫秒能搜到什么

[开发者的测试](https://github.com/HuhDept/WinRust/tree/v0.8.9#benchmark) 用的是一台 Windows 11 IoT Enterprise 10.0.26300 电脑，磁盘格式为 NTFS。`rust-search` 在已经建好的主文件表（MFT）索引里查整个 C 盘，用了 **45 毫秒**。对照组用 `dir /s` 从一个文件夹开始逐层遍历，用了 **8,340 毫秒**。

这两次查询连范围都不同。更关键的是，[Windows Search 也会建立索引](https://support.microsoft.com/en-us/windows/search-indexing-in-windows-10-faq-da061c83-af6b-095c-0f7a-4dfecda4d15a)，能按设置索引文件名和正文，但它没参加这次比较。

比如你记得合同里有「违约金」三个字。在 WinRust 输入 `text:违约金`，它会去读文本、PDF 和 Office 文档，默认查当前用户目录。第一次读完这些文件可能要几分钟，以后再查才有缓存可用。

**装上 WinRust 的搜索组件会停用 Windows Search。** 常靠正文找文件的话，先看看原来的搜索有没有把文档所在目录和内容编入索引。

## 46 MB 没算搜索索引

![WinRust 四个进程占 46 MB，索引另占 53 MB，合计 99 MB；原版 Explorer 的窗口未关闭](/images/winrust-windows-shell-rust/shell-memory.svg)

保留快速查文件名的功能，就得把索引算上：**46 MB + 53 MB = 99 MB**。原版 `explorer.exe` 的 366 MB 还包括开着的窗口。两边的桌面状态不一致，不能据此说换掉桌面就能省下 87% 的内存。

## 复制 5,000 个小文件和一个大文件有什么差别

| 操作 | 对照组 | WinRust |
| --- | ---: | ---: |
| 打开文件夹窗口 | 420 毫秒 | 60 毫秒 |
| 复制 5,000 个小文件，共约 160 MB | 16.3 秒 | 2.3 秒 |
| 复制一个 1 GB 文件 | 0.58 秒 | 0.60 秒 |
| 把同一批小文件打成 ZIP | 48.4 秒 | 0.75 秒 |

打开窗口取了 5 次的中位数。复制比较的是 Windows 的 `IFileOperation` 和 WinRust 自己的复制实现，ZIP 对照组则是 PowerShell 的 `Compress-Archive`。复制、压缩都只跑了一次，源文件刚写完，还在内存缓存里。WinRust 生成的压缩包也稍大，0.9 MB 对 0.7 MB。

经常搬几千个小文件，值得拿自己的项目目录再测。平时只复制单个大文件，这组结果没显示出换文件管理器的好处。

## 试用前先看怎么恢复

[v0.8.9 的安装说明](https://github.com/HuhDept/WinRust/tree/v0.8.9#install) 要求管理员权限，安装程序还没有代码签名。根据所选组件，原任务栏可能被隐藏，Explorer 也可能不再负责桌面。安装器会尝试创建还原点，前提是系统保护已开启，而且 Windows 通常限制为 24 小时内一次。本文没有在本机替换桌面，以上数字均来自开发者。

只想看任务栏和开始菜单，可以在虚拟机或备用机上用 `Try for 15 minutes without installing`。这个选项还会显示快捷设置，**不包含文件搜索和复制测试**。

已经安装的用户可以按[项目卸载说明](https://github.com/HuhDept/WinRust/tree/v0.8.9#remove)在安装器首页选 `Remove WinRust`，或从「设置 → 应用 → 已安装的应用」卸载。若桌面和任务栏都不见了，按 `Ctrl+Alt+Del` 打开任务管理器，运行新任务 `explorer.exe`，再卸载。
