---
title: "rustyfiles 能否替代 Windows 资源管理器：双栏、压缩包浏览与安装回退"
date: 2026-12-26T02:50:00+08:00
summary: "rustyfiles 是用 Rust 编写的 Windows 文件管理器，想成为资源管理器的替代品。本文介绍 v1.3.4 安装版与便携版怎么选，以及标签页、双栏、搜索、预览、压缩包和文件操作，并附便携版实测。"
tags:
  - Windows
  - 文件管理器
  - rustyfiles
  - Rust
  - 效率工具
cover: /images/rustyfiles-windows-file-manager/cover.svg
---

rustyfiles 是 [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) 用 Rust 从零编写的第三方文件管理器，面向 Windows 和 macOS。对 Windows 用户，它在资源管理器之外为日常文件工作提供一个替代选择：经常要在两个目录间搬运文件、边浏览边预览，或想直接翻看压缩包内容时，可以少开窗口，也不必先解压再逐层打开。默认它与资源管理器并存，不改动 Windows 系统文件，只有主动开启设置后才接管默认文件管理器等位置。

按官方描述，列目录、取图标、生成缩略图、弹出右键菜单和复制都在窗口线程之外进行，希望慢速网络共享或含 10 万个文件的文件夹不冻结窗口。这是项目目标，不是本文的实测结论。本文核对的版本为 v1.3.4，官方推荐 Windows 11，提供 x64 与 ARM64 版本；Windows 10 也能运行，但测试较少，部分 Windows 11 外观会退化。README 没有列出 CPU、内存或显卡的最低配置要求。

![rustyfiles 替代资源管理器的使用路线：下载安装、标签页与双栏、预览与压缩包浏览、文件操作](/images/rustyfiles-windows-file-manager/flow.svg)

*图：本文的阅读路线示意。*

## 下载与安装

从官方 [GitHub Releases](https://github.com/gelenmedya/rustyfiles/releases) 下载，官方认可的渠道还有 [rustyfiles.com](https://rustyfiles.com)、Scoop、Homebrew 和 [SourceForge 镜像](https://sourceforge.net/projects/rustyfiles/)。README 点名 `rustyfiles.org` 等仿冒站不属于官方，并称该站分发的文件带有隐藏的加密货币挖矿程序。

普通 64 位 PC 选不带 `arm64` 的 x64 版本；ARM64 设备选文件名带 `arm64` 的版本。两类都有安装版和便携版：

| 版本 | 文件名 | 大小（字节） |
| --- | --- | --- |
| x64 安装版 | `rustyfiles-win-Setup.exe` | 55,019,417 |
| x64 便携版 | `rustyfiles-win-Portable.zip` | 45,732,470 |
| ARM64 安装版 | `rustyfiles-win-arm64-Setup.exe` | 52,013,807 |
| ARM64 便携版 | `rustyfiles-win-arm64-Portable.zip` | 44,333,001 |

- **安装版**：运行对应的 `Setup.exe`。按 README，安装包尚未取得代码签名，如果 Windows 弹出“Windows protected your PC”，需要单击 **More info** 再单击 **Run anyway**。安装不需要管理员密码，装完会自动打开并出现在开始菜单，后续更新在后台静默安装。
- **便携版**：解压后运行 `rustyfiles.exe`，不经过安装。官方没有说明便携版如何自动更新。

## 首次启动

官方 README 没有描述安装后的强制引导，只说明安装完成后应用会自动打开。首次运行看到的是首页：深色侧栏，带标签页和“快速设置 0/8”，其中“用 rustyfiles 打开文件夹”“Dock”“用 rustyfiles 打开压缩包”“随 Windows 启动”等都可以单独开关。是否把 rustyfiles 设为默认文件管理器是可选设置，初次运行可以先不启用。

![rustyfiles 首页](/images/rustyfiles-windows-file-manager/home.png)

*图：首次启动的首页和快速设置。*

## 实测：启动、内存和首页

测试环境：Windows 11 家庭版 Build 26300、Intel Core i9-12900H、16 GB 内存、Intel Iris Xe，使用便携版 `rustyfiles-win-Portable.zip`，解压后运行 `rustyfiles.exe`。实测数字来自这台机器上的单次观察，不是基准。

- **冷启动**：从进程启动到主窗口标题出现约 **282 ms**，磁盘缓存已热。
- **内存**：启动后主进程约 **196.9 MB** 工作集，辅助进程约 47.2 MB，合计约 **244.1 MB**。
- **对照**：本机 Arke 冷启动后合计约 **138.6 MB**，Explorer 两个进程合计约 **426.4 MB**。rustyfiles 的内存比 Arke 高，但低于 Explorer 总工作集；Explorer 是常驻系统外壳，包含任务栏等，不能完全等价。

本次只实测了启动、内存和首页；下文的文件操作与界面功能依据官方文档，本次未实机验证。官方首页另有性能对比数字，那是项目方的测试口径，不是本文实测。

## 标签页与双栏

按官方快捷键表，`Ctrl+T` 新建标签页，`Ctrl+W` 关闭当前标签页，`Ctrl+Shift+T` 重新打开刚关闭的标签页。标签可以拖动重排，也可以拖出成为新窗口；单个标签可以固定并改名。还能把一个窗口的标签页保存成命名会话，拆分的双栏布局会一并保存，之后可一次恢复整套布局。新标签页默认打开主页还是当前文件夹，可在 Settings › General 选择。

`Ctrl+Shift+D` 打开双栏，`F6` 在两栏之间切换焦点，`Shift+F5` 把选中项目复制到另一栏，`Shift+F6` 移动到另一栏。`Shift+F2` 可以对比两个窗格，另一栏缺少的，以及更新、更旧或大小不同的文件会被标出，用“Select what's different”可选中差异项。官方说明时间相差两秒以内算相同，这项对比也不等同于完整的文件校验。

## 搜索

`Ctrl+F` 搜索当前文件夹，按 `Enter` 会连同子文件夹一起搜索。官方说明 rustyfiles 为本地驱动器维护文件名索引，应用数据、缓存、`node_modules` 和 `.git` 等目录不进入索引；从这些目录内部发起的搜索会直接遍历磁盘。

## 预览与压缩包

`Alt+P` 打开内置预览窗格；选中文件按 `Space` 则启动 DirectLook。官方把 DirectLook 描述为独立的预览程序，思路参照 macOS 的 Quick Look：视频和音频由它自己的播放器播放，图片、文本与代码直接显示，压缩包内容也能列出，其他格式至少给出详情卡片。按方向键可以在文件夹中移动选中项而保持预览打开，同时选中两个文件再按空格可对比，文本可选中并复制。两个入口彼此独立，快捷键不要混用。

ZIP、7z、RAR、tar 系列和 ISO 都可以像文件夹一样打开，带密码的 ZIP、7z 和 RAR 也包含在内。ZIP、7z 和 tar 可以在压缩包内直接添加、删除和重命名；创建时 ZIP、7z 和 tar.zst 都能由多个 CPU 核心参与生成。RAR 与 ISO 只能浏览，不支持包内编辑。

## 文件操作

复制由 rustyfiles 自带的复制引擎处理，遇到同名文件可替换、跳过或保留两者，支持暂停与恢复，可以逐字节校验复制结果，也能限制速度。官方说明在机械硬盘或 USB 硬盘盒上，它和资源管理器一样一次只复制一个文件。

整理文件时，选中多项按 `F2` 可批量重命名，一次 `Ctrl+Z` 能撤销整批重命名。`Ctrl+Z` / `Ctrl+Y` 可以撤销或重做重命名、复制、移动、删除到回收站和文件夹扁平化。右键菜单保留资源管理器的完整上下文菜单（含“发送到”），也能在资源管理器、桌面、浏览器等位置与 rustyfiles 的标签页、固定文件夹、文件夹或程序之间拖放。

文件夹大小需要手动点“Calculate size”按需计算，结果在重启后保留；“Show disk usage”会按占用从大到小列出文件夹或驱动器中的内容，并以可点击的矩形图展示。

## 限制

- **尚未签名，可能被杀毒软件误报**：README 提示 Microsoft Defender 等可能把下载标为木马，例如 `Trojan:Win32/WacatacB!ml`，项目称这是对安装器旁小型启动器的误判，仍在等待代码签名证书。本次未确认 v1.3.4 在真实环境中的拦截或放行情况。
- **默认文件管理器接管是可选的**：在 Settings › Advanced 开启“Set as default file manager”后，打开文件夹、Win+E、此电脑和回收站会交给 rustyfiles；普通使用不必开启。README 把“作为 Windows shell 运行”单列为实验性选项，与默认文件管理器不是一回事。
- **平台范围**：Windows 11 是推荐环境，Windows 10 虽可运行但测试较少，部分外观会退化。本稿只讨论 Windows。

## 结论

如果只是在单个目录里做少量操作，资源管理器已经够用。如果经常需要在两个目录间搬运文件、边浏览边按空格预览，或者想把 ZIP、7z、RAR、tar、ISO 当文件夹直接翻看并对部分格式直接编辑，rustyfiles 给出了对应的入口：标签页、双栏、DirectLook 和归档视图。它仍是安装包未签名、可能被安全软件误报的新项目，建议先作为普通窗口程序使用，不把默认文件管理器交给它。
