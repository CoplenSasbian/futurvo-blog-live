---
title: "用 rustyfiles 在 Windows 上备份文件：双栏比较目录，复制后核对内容"
date: 2026-12-26T02:50:00+08:00
summary: "把工作目录和备份盘并排打开，用 rustyfiles v1.3.4 找到漏备和改动过的文件。旧副本可以直接比较内容，新副本可以在写入后逐字节校验。"
tags:
  - Windows
  - 文件管理器
  - rustyfiles
  - Rust
  - 效率工具
recommend: 60
cover: /images/rustyfiles-windows-file-manager/cover.svg
---

[rustyfiles](https://github.com/gelenmedya/rustyfiles) 是用 Rust 编写的双栏文件管理器，支持 Windows 和 macOS。做手动备份时，左边打开电脑上的工作目录，右边打开移动硬盘里的备份目录，就能对照两边的文件，挑出要补过去的那几份。

比如上周备份了一套项目资料，这周多了几张现场照片，报价表也改过。照片在备份盘里还没有，可以直接补上。报价表两边都有，先得判断哪份该留。rustyfiles 既能在复制前比较已有文件，也能在复制后把新写入的副本读回来，和源文件核对。

![rustyfiles 双栏对比目录、核对复制方向、开启逐字节校验并复制差异项](/images/rustyfiles-windows-file-manager/flow.svg)

## 下载 Windows 便携版

本文用 Windows 版 v1.3.4。本机只测了启动和内存，查看了首页及配置。下文的双栏比较与复制步骤依据[该版本的官方说明](https://github.com/gelenmedya/rustyfiles/tree/v1.3.4)，没有在本机跑完整的备份流程。

从 [GitHub Releases](https://github.com/gelenmedya/rustyfiles/releases) 下载。普通 x64 电脑选 `rustyfiles-win-Portable.zip`，ARM64 设备选 `rustyfiles-win-arm64-Portable.zip`，解压运行 `rustyfiles.exe`。官方推荐 Windows 11，Windows 10 测试较少。需要后台自动更新，可选对应的 `Setup.exe`。

官网是 [rustyfiles.com](https://rustyfiles.com)，另有 [SourceForge 镜像](https://sourceforge.net/projects/rustyfiles/)。项目方警告 `rustyfiles.org` 是仿冒站，分发的文件含挖矿程序。安装包尚未签名，Defender 可能报 `Trojan:Win32/WacatacB!ml`。项目方认为是误报，本次没有验证，遇到告警先停止运行。

本次打开 x64 便携版，首页显示“快速设置 0/8”。“用 rustyfiles 打开文件夹”、Dock 和“随 Windows 启动”都处于关闭状态。保持这个设置，就能在需要核对备份时单独打开它。

![rustyfiles 首页](/images/rustyfiles-windows-file-manager/home.png)

## 比较工作目录和备份盘

按 `Ctrl+Shift+D` 打开双栏。左栏进入工作目录，右栏进入对应的备份目录。先确认两边打开的是同一级目录，例如两边都能看到报价表，再按 `Shift+F2` 比较。

两栏会标出另一边缺少的文件，以及比另一边更新、更旧或大小不同的文件。在左栏操作时，点 **选择不同项**（**Select what's different**）后，先检查选中了什么：

- 新照片只出现在左栏，可以选中，准备复制。
- 如果左栏的报价表标为“更旧”，说明备份盘里那份的修改时间反而更晚。先把它从待复制项中去掉，打开两份表核对修改，再决定保留哪一份。

还有一种情况不容易从列表看出来：两份报价表同名、大小相同，修改时间只差一秒。普通比较把两秒以内的时间差视为相同，这两份表就不会被标成差异项。

想核实这类旧副本，选 **同时比较窗格的内容**（**Compare the panes' contents too**）。rustyfiles 会读取那些名称、大小和日期看起来相同的文件。遇到“大小和日期相同，内容不同”，先保留两份；如果提示有文件无法读取，也不能认定那几份已经核对过。

## 开启完整验证，再把选中的文件复制到右栏

本次便携版的配置是 `copy_verify = "off"`，复制后不会自动核对内容。以下选项适用于 rustyfiles 自带的复制引擎。在设置的“复制和移动”里确认已开启“快速文件操作”，再找到[“验证副本”](https://github.com/gelenmedya/rustyfiles/blob/v1.3.4/crates/rf-app/src/settings_view.rs#L6801-L6818)，按需要选择：

- **快速：大小和日期**，只核对这两项。
- **完整：内容**，从磁盘读回副本，和源文件逐字节比较。要多读一遍数据，耗时也更长。

用 `F6` 切换到源文件所在的左栏，确认选中的还是要备份的照片和文档，按 `Shift+F5` 复制到另一栏。`Shift+F6` 是移动，会移走原件。遇到重名可以替换、跳过或保留两者，版本还没分清时先保留两者。

**完整验证只检查本次复制的文件。** 例如这次只复制了照片，那份跳过的报价表仍要用前面的内容比较单独核实。也可以把原件另存为新副本并开启完整验证，先别覆盖旧备份或删除原件。

下周还要对照这两个目录，可以把窗口保存为命名会话，再打开时双栏布局也会恢复。

## 查看压缩包里的备份

如果上周留的是压缩包，选中它按 `Space`，独立预览程序 DirectLook 会列出包内文件。要逐层找报价表，可以像打开文件夹那样打开压缩包，无需把所有 ZIP 文件都关联给 rustyfiles。

ZIP、7z 和 tar 支持直接添加、删除和重命名文件；RAR 和 ISO 只支持浏览。带密码的 ZIP、7z、RAR 也能打开。修改重要归档前，先留一份原包。

## 和资源管理器并用时的内存占用

在 Windows 11 家庭版 Build 26300（i9-12900H、16 GB 内存、Iris Xe）上，磁盘缓存已热，从启动到主窗口标题出现约 **282 ms**。主进程和辅助进程工作集共 **244.1 MB**，同机 [Arke 便携版](/page/81ac2fc88fb6.html) 刚启动时是 **138.6 MB**。

同机两个 `explorer.exe` 进程合计 **426.4 MB**，还负责桌面、任务栏等系统功能。各项数据只记录了一次，不能用这些差额推算替换后能省多少内存，也看不出大批量复制时谁更快。

只为定期备份，我会保留资源管理器。双栏比较和校验都不需要接管 `Win+E`。如果已经在 Settings › Advanced 开了 **Set as default file manager**，关掉它即可恢复文件夹、`Win+E`、“此电脑”和回收站原来的打开方式。“作为 Windows shell 运行”是另一个实验选项，备份用不到。
