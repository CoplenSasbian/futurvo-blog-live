---
title: "rustyfiles 能否替代 Windows 资源管理器：双栏、压缩包浏览与安装回退"
date: 2026-12-26T02:50:00+08:00
summary: "rustyfiles 是用 Rust 编写、面向 Windows 和 macOS 的文件管理器，MIT 许可。本文依据 v1.3.4 官方文档，说明它想解决什么问题、如何下载校验与安装，以及标签页、双栏、DirectLook 预览、压缩包浏览和回退办法。本文基于官方资料整理，并实测了便携版启动、内存和首页。"
tags:
  - Windows
  - 文件管理器
  - rustyfiles
  - Rust
  - 效率工具
cover: /images/rustyfiles-windows-file-manager/cover.svg
---

资源管理器够用，但需要并排搬运文件、翻看压缩包或边浏览边预览时，反复开窗口、先解压再打开会多出不少步骤。rustyfiles 是 [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) 用 Rust 编写的第三方文件管理器，官方把它定位为面向 Windows 与 macOS 的资源管理器和访达替代品，目标是「不等待磁盘」、不因磁盘操作冻结窗口。读完本文，你可以按官方资料判断它是否适合自己的工作方式，找到正确的 Windows 安装包并校验，了解标签页、双栏、预览与压缩包浏览各自的入口和回退办法。

版本与日期口径：本文核对日期为 2026 年 12 月 26 日（北京时间），依据是 GitHub 仓库、v1.3.4 标签下的 README 与 Release 说明。GitHub 最新稳定版为 v1.3.4，发布于 2026-12-24T18:21:28Z，即北京时间 2026 年 12 月 25 日 02:21；下载前请到 [GitHub Releases](https://github.com/gelenmedya/rustyfiles/releases) 确认是否已有更新。**本文基于官方资料整理，并实测了便携版启动、内存和首页**；文中的功能、速度与资源占用除特别标注外均为官方说明，待验证项列在文末。

## 项目目的与适用场景

按 [README](https://github.com/gelenmedya/rustyfiles) 的描述，rustyfiles 想给资源管理器的日常文件工作提供一个更快的替代品：它从零用 Rust 编写，不是对资源管理器的改写，默认运行在资源管理器旁边，不改动 Windows 的系统文件，只有在用户开启对应设置后才接管默认文件管理器等位置。官方把性能作为核心目标：列目录、取图标、生成缩略图、弹出右键菜单和每次复制都在窗口线程之外进行，因此慢速网络共享或含 10 万个文件的文件夹不应该让窗口冻结。项目采用 MIT 许可，源码公开在 GitHub；API 元数据与仓库内的 [LICENSE](https://github.com/gelenmedya/rustyfiles/blob/main/LICENSE) 都标注 MIT。

这些目标落到使用中是几类具体操作：找文件时用标签页把多个目录分开；在两个目录之间搬文件时用双栏并排；不想启动完整程序时按空格预览内容；压缩包不解压也能像文件夹一样逐层点进去。README 还列出批量重命名、撤销重做、按需计算文件夹大小、磁盘占用矩形图和基于名称索引的搜索等整理能力，界面语言共 49 种并跟随系统。

适用场景可以按用途判断：只是偶尔打开文件夹、复制一两份文件，资源管理器通常已经够用；经常在两个目录之间搬运、频繁翻看压缩包，或希望用标签页集中管理多个位置，rustyfiles 才更有针对性。平台方面，官方推荐 Windows 11，提供 x64 与 ARM64 版本；Windows 10 也能运行，但测试较少，Mica 等部分 Windows 11 视觉样式会退回普通外观。README 没有列出 CPU、内存或显卡的最低配置要求，本文不补写这类门槛。

## 下载与校验

官方只认可这几类来源：本仓库的 [Releases](https://github.com/gelenmedya/rustyfiles/releases)、[rustyfiles.com](https://rustyfiles.com)、Scoop、Homebrew 和 [SourceForge 镜像](https://sourceforge.net/projects/rustyfiles/)。README 点名 `rustyfiles.org` 等仿冒站不属于官方，并称该站分发的文件带有隐藏的加密货币挖矿程序。GitHub 会在每个 Release 附件旁显示 SHA-256，Release 说明末尾附有该版本各文件的 VirusTotal 扫描链接。

v1.3.4 在 Windows 上提供 x64（Intel/AMD 64 位）与 ARM64 两类文件，各有安装版和便携版。不确定选哪个时，普通 64 位 PC 用 x64 安装版即可：

| 用途 | 文件名 | 大小（字节） |
| --- | --- | --- |
| x64 安装版 | `rustyfiles-win-Setup.exe` | 55,019,417 |
| x64 便携版 | `rustyfiles-win-Portable.zip` | 45,732,470 |
| ARM64 安装版 | `rustyfiles-win-arm64-Setup.exe` | 52,013,807 |
| ARM64 便携版 | `rustyfiles-win-arm64-Portable.zip` | 44,333,001 |

以上文件名与大小取自 GitHub API 的 `releases/tags/v1.3.4` 附件字段。README 正文把安装包写成「约 50 MB」，上表则是 Release 附件的精确字节数。

下载后在 PowerShell 里计算 SHA-256，再与 Release 附件列表或下表中对应文件的值逐字比较：

```powershell
Get-FileHash .\rustyfiles-win-Setup.exe -Algorithm SHA256
Get-FileHash .\rustyfiles-win-Portable.zip -Algorithm SHA256
```

下表是同一 API 附件字段给出的 SHA-256（小写十六进制），便于核对：

| 文件 | SHA-256 |
| --- | --- |
| `rustyfiles-win-Setup.exe` | `7b60e9d93cbb65c26e411093ea98f3334214f4dd8e1dba09cc8efd677b7600e9` |
| `rustyfiles-win-Portable.zip` | `df9e23ec6139bce9f3d00a5c3ec3bb52beb0b404459f56f264f1d1ea6ea5076e` |
| `rustyfiles-win-arm64-Setup.exe` | `19ec178950af33b94f5033fdbb04de67d26c6833f8e2a99e656025531432433d` |
| `rustyfiles-win-arm64-Portable.zip` | `18cd453a331c5c5312af48232aa1674c66766fb1d584c20a41122baacfec5b57` |

哈希一致只说明文件与官方发布的版本相同，不等于杀毒软件会放行；官方的签名与误报说明见下文「限制、风险与未验证项」。

## 安装与首次运行

运行与电脑架构对应的安装包。按 README 的说明，安装包尚未取得代码签名，如果 Windows 弹出「Windows protected your PC」，需要单击 **More info**，再单击 **Run anyway**；官方称每个版本都在 VirusTotal 上扫描，报告链接放在 Release 说明末尾。安装不需要管理员密码，安装完成后 rustyfiles 会自行打开并出现在开始菜单，后续更新在后台静默安装。README 还说明安装版由 Velopack 处理安装与更新，并在程序旁放置启动器。

不想安装时改用便携版 `rustyfiles-win-Portable.zip`。Release 说明对它的描述是「同样的程序，但不安装；解压后运行 `rustyfiles.exe`」。README 没有展开便携版解压后的目录结构，也没有说明便携版如何自动更新，本文不补写这些细节。默认设置保存在 `%APPDATA%\rustyfiles\settings.toml`，DirectLook 的设置 `directlook.toml` 与之相邻；README 给出环境变量 `RUSTYFILES_CONFIG_DIR`，把它指向另一个文件夹即可把设置放在别处，用于便携场景。

官方 README 没有描述安装后的强制引导，只说明安装后应用会自动打开。是否把 rustyfiles 设为默认文件管理器是可选设置，见下文「把 rustyfiles 设为默认文件管理器」一节，初次运行可以先不启用。

![rustyfiles 替代资源管理器的使用路线：下载校验、标签页与双栏、预览与压缩包浏览、文件操作、回退](/images/rustyfiles-windows-file-manager/flow.svg)

*图：从下载校验到日常使用再到回退的路线示意。*

## 实测：启动、内存和首页

测试环境同上。使用 `rustyfiles-win-Portable.zip`，文件 45,732,470 字节，SHA-256 与 Release 一致；解压后运行 `rustyfiles.exe`。

- **冷启动**：从进程启动到主窗口标题出现约 **282 ms**。单次测量，磁盘缓存已热。
- **内存**：启动后主进程约 **196.9 MB** 工作集，辅助进程约 47.2 MB，合计约 **244.1 MB**。
- **对照**：Arke 冷启动合计约 138.6 MB；Explorer 两个进程合计约 426.4 MB。rustyfiles 比 Arke 高，但仍低于 Explorer 总工作集；Explorer 是常驻 shell，不能完全等价。
- **首页**：深色侧栏、标签页、快速设置 0/8，可开关“用 rustyfiles 打开文件夹”“Dock”“用 rustyfiles 打开压缩包”“随 Windows 启动”等。

![rustyfiles 首页](/images/rustyfiles-windows-file-manager/home.png)

*图：首次启动的首页和快速设置。*

本次只验证启动、内存和首页截图；双栏、DirectLook 预览、压缩包浏览、复制速度、搜索和长时间运行未测。

## 核心使用流程

下面按「多目录浏览 → 双栏搬运 → 预览 → 压缩包 → 文件操作」的顺序整理官方文档给出的入口。各快捷键来自 v1.3.4 的 README 键盘表；本文没有在 Windows 上操作过这些界面，不描写真实界面响应或操作结果。

### 用标签页和保存的会话管理多个目录

标签页是官方浏览功能的第一项。按快捷键表，`Ctrl+T` 新建标签页，`Ctrl+W` 关闭当前标签页，`Ctrl+Shift+T` 重新打开刚关闭的标签页。标签可以拖动重排，也可以拖出成为新窗口；单个标签可以固定并改名。

官方还支持把一个窗口的标签页保存成命名会话，拆分的双栏布局也会一并保存，之后再打开这个会话。新标签页默认打开主页还是当前文件夹，可在「Settings › General」选择。对于一组固定目录，例如下载、资料和归档，保存会话后可以一次恢复整套布局。

### 用双栏并排查看和搬运文件

双栏是 rustyfiles 和单窗格浏览方式最直接的区别。快捷键 `Ctrl+Shift+D` 打开双栏，`F6` 在两栏之间切换焦点；`Shift+F5` 把选中项目复制到另一栏，`Shift+F6` 移动到另一栏。官方提供的「复制或移动到另一栏」和双栏布局，适合左右各开一个目录，选中文件后直接送到另一侧。

双栏也可以用来比较两个文件夹：`Shift+F2` 对比两个窗格，另一栏缺少的，以及更新、更旧或大小不同的文件会被标出。用「Select what's different」可以选中差异项再复制；勾选「Compare the panes' contents too」会继续读取看起来相同的文件内容。官方说明时间相差两秒以内算相同，因为 FAT 只保留两秒精度；但 FAT 或 exFAT 可以存储本地时间，夏令时切换前拷入此类分区的文件可能显示为一小时更新或更旧。这个功能用来核对左右两份的差异，并不等同于完整的文件校验。

切到其他视图可用 `Ctrl+Shift+1` 到 `Ctrl+Shift+6`，依次对应 Details（详情）、grid、columns、cards、list 和 Photos。Details 视图支持按住 `Shift` 点击第二个列标题，按多个列排序。按住 `Ctrl` 单击或双击侧边栏里的文件夹，会在新标签页打开它。所有快捷键都能在「Settings › Actions」里修改：单击一个命令，再按下新的组合键。

### 用 DirectLook 预览文件内容

预览有两个入口：`Alt+P` 打开内置的预览窗格，`Space` 启动 DirectLook。官方把 DirectLook 描述为一个独立的预览程序，思路参照 macOS 的 Quick Look：选中文件按空格后，视频和音频由它自己的播放器播放，图片、文本与代码直接显示，压缩包的内容也能列出，其他格式至少给出详情卡片。按方向键可以在文件夹中移动选中项而保持预览打开；同时选中两个文件再按空格可以对比它们；文本可选中并复制。

由于 DirectLook 作为独立程序运行，官方称较重的视频不会拖慢文件管理器本身；也可以在「Settings › DirectLook」开启后让它在资源管理器和桌面上工作。内置预览窗格和 DirectLook 是两个独立入口，快捷键不要混用。

### 把压缩包当文件夹浏览和编辑

压缩包处理是本文另一个重点。官方说明 ZIP、7z、RAR、tar 系列和 ISO 都能像文件夹一样打开，带密码的 ZIP、7z 和 RAR 也包含在内。编辑方面，ZIP、7z 和 tar 可以在压缩包内添加、删除和重命名；创建方面，每个 CPU 核心都能参与生成 ZIP、7z 和 tar.zst。

归档读取由项目自己的纯 Rust 引擎 [rarchive](https://github.com/gelenmedya/rarchive) 完成。放回使用流程里，就是不必先把整个压缩包解压到临时目录再逐层打开；只想查一个文件或改一个名字时，可以直接在归档视图里处理。需要注意官方列出的包内编辑范围只到 ZIP、7z 和 tar，RAR 与 ISO 不在可编辑之列；改动压缩包前也请确认源文件是否还要保留。

### 复制、移动、重命名与撤销

复制由 rustyfiles 自带的复制引擎处理。官方说明它能自行处理同名冲突（替换、跳过或保留两者），支持暂停与恢复，可以逐字节校验复制结果，也能限制速度；在机械硬盘或 USB 硬盘盒上，它和资源管理器一样一次只复制一个文件。复制运行在窗口线程之外。

整理文件方面，官方列出的能力包括：选中多项后按 `F2` 批量重命名，一次 `Ctrl+Z` 可以撤销整批重命名；`Ctrl+Alt+D` 复制所选项目；`Ctrl+H` 显示隐藏项；`Ctrl+Z` / `Ctrl+Y` 撤销或重做重命名、复制、移动、删除到回收站和文件夹扁平化。文件夹大小需要手动点「Calculate size」按需计算，结果在重启后保留，并可显示占用磁盘空间的大小；「Show disk usage」会按占用从大到小列出文件夹或驱动器中的内容，并以可点击的矩形图展示。

右键菜单保留资源管理器的完整上下文菜单（含「发送到」），也可以与资源管理器、桌面和浏览器等之间拖放，拖放目标可以是标签页、固定文件夹、文件夹或程序。除本地位置外，官方列出的浏览能力还包括网络共享、FTP 和 SFTP，以及 Windows 已知的 OneDrive、Proton Drive、Dropbox、MEGA 等云文件夹。

### 搜索与地址栏命令

`Ctrl+F` 搜索当前文件夹，按 `Enter` 会连同子文件夹一起搜索。官方说明 rustyfiles 为本地驱动器维护文件名索引：应用数据、缓存、`node_modules` 和 `.git` 等目录不进入索引，从这些目录内部发起的搜索则会直接遍历磁盘。`Ctrl+L` 或 `Alt+D` 打开地址栏；与资源管理器一样，可以在地址栏输入 `cmd`、`powershell`、`wt` 或 `code .` 后按 `Enter`，在当前打开的文件夹里启动对应程序。README 说明地址内容先按路径、盘符、`%VAR%` 或 `shell:` 解析，当前文件夹里真有同名文件或文件夹时以它为先，找不到这个位置时才把第一个词当程序名；此过程不会从补全项启动程序，也不要求管理员权限。这个功能可以在「Settings › Files and folders › Behaviors」关闭。

### 把 rustyfiles 设为默认文件管理器（可选）

在「Settings › Advanced」开启「Set as default file manager」后，打开文件夹、`Win+E`、此电脑和回收站会交给 rustyfiles；也可以让其他程序的打开、保存和选择文件夹对话框改用 rustyfiles 显示。README 把「作为 Windows shell 运行」单列为实验性选项，与默认文件管理器不是一回事，普通使用不必开启。相关风险和恢复方式见下一节与「卸载与回退」。

## 验证方法

官方没有给出「是否替代成功」的统一判定，但 README 披露了可以自行检查的入口。可以按下面的顺序判断这台机器上的表现：

1. **核对下载来源与哈希**：确认文件来自 Releases 等官方渠道，再用 `Get-FileHash` 与 Release 附件旁的 SHA-256 比对。
2. **用内置速度测试复测**：README 称应用内有「Settings › Speed test」，官方对比数字就来自这个内置测试，读者可以在自己的电脑上再跑一次。本文没有运行它，也不引用官方数字作为实测结论。
3. **用官方诊断变量观察耗时**：`RUSTYFILES_FRAME_LOG=1` 用于记录帧时间，`RUSTYFILES_LOOK_TRACE=1` 把 DirectLook 的计时输出到 stderr；README 在解释性能测量时还用到 `RUSTYFILES_TRACE_LIVE=1`、`RUST_LOG=warn,rf_app=info` 以及记录帧的 `GPUI_FRAME_LOG=frames.tsv`。这些是面向开发和问题报告的开关，本文没有采集任何数值。
4. **必要时尝试渲染开关**：环境变量 `RUSTYFILES_RENDERER` 可设为 `gpu`、`cpu` 或 `auto`，强制选择窗口由 GPU 还是 CPU 绘制。这是官方列出的开关，可作为排查绘制问题的方向，不是本文验证过的修复方案。

更直接的办法是拿自己最常用的两三个目录，按上面的标签页、双栏、DirectLook 和压缩包流程走一遍，重点看网络共享或大目录下是否出现等待，以及复制到另一栏、编辑压缩包是否符合自己的操作习惯。这类表现取决于机器、磁盘和目录规模，本文不给出统一阈值或结论。

## 限制、风险与未验证项

- **尚无代码签名，杀毒软件可能误报**：官方 README 提示 Microsoft Defender 及其他杀毒软件可能把下载标为木马，例如 `Trojan:Win32/Wacatac.B!ml`；项目称这是针对安装器旁小型启动器的机器学习误判，表示仍在等待 SignPath Foundation 提供代码签名证书。v1.3.4 标签下的 README 在安装段也明确写着安装程序尚未签名。本文没有下载文件，未在真实环境中确认误报或放行情况。
- **来源限制**：README 列出的官方渠道只有本仓库 Releases、rustyfiles.com、Scoop、Homebrew 和 SourceForge 镜像，并称官方不会要求用户往 PowerShell 或「运行」框粘贴命令来安装或修复，这类私信或评论应按恶意内容处理。
- **平台范围**：Windows 11 是推荐环境，Windows 10 虽可运行但测试较少，部分外观会退化；macOS 版仍是 beta，要求 macOS 26（Tahoe）与 Apple 芯片或 Intel 处理器，且 Dock、桌面、HyperSearch 和 DirectLook 暂只属于 Windows。本文只讨论 Windows。
- **实验性或早期的外壳功能**：Windows 上的 Dock、桌面等外壳能力默认关闭，v1.3.4 的 README 称它们仍属早期功能，并说明只在一台双显示器电脑上构建和试用过；把 rustyfiles 作为 Windows shell 运行是实验性选项。默认的普通窗口模式不替换系统外壳。本文没有实际操作这些功能。
- **性能数字只是官方口径**：README 首页的毫秒数与倍数是项目方在 Ryzen 7 9800X3D、32 GB 内存、NVMe SSD、Windows 11 这台机器上的测试口径，不是本文在读者机器上的结果。
- **便携版的更新与卸载未说明**：官方只写了便携版解压后运行 `rustyfiles.exe`，没有说明它能否自动更新；卸载说明也只描述从 Windows 设置中卸载应用。

待补测与未验证项：本文没有在 Windows 上执行安装、预览、压缩包操作或任何性能测试。以下均未验证——`rustyfiles-win-Setup.exe` 与 `rustyfiles-win-Portable.zip` 的实际安装或解压结果；SmartScreen 与杀毒软件对 v1.3.4 文件的具体处理；DirectLook 对各格式的实际显示与播放表现；各类压缩包的打开速度及包内编辑结果；双栏对比、批量重命名、撤销重做与复制引擎的实际行为；任何启动耗时、内存、CPU 或速度数字；默认文件管理器和系统外壳模式的开启与恢复。

## 卸载与回退

**安装版**：按 README，卸载方式与普通应用相同，在 Windows「设置 › 应用」中卸载即可，卸载后 rustyfiles 做过的改动会交还给文件资源管理器。如果开启过「设为默认文件管理器」，也可以在「Settings › Advanced」中随时关闭。官方说明安装版会在后台自动更新，不再需要时应通过卸载入口移除。

**便携版**：官方没有单列便携版的卸载步骤。它不经过安装，Release 说明只描述解压后运行程序；如果曾手动开启默认文件管理器、外壳等系统集成，恢复方式以官方设置说明为准。

**其他程序的打开或保存对话框失败、崩溃**：README 给出的原因是 rustyfiles 的文件被未走卸载流程地移除了，例如被病毒扫描器删除或更新损坏。官方建议先重新启动 rustyfiles；如果它已经无法启动，可用下面的 PowerShell 命令让各程序恢复使用 Windows 自带的对话框。命令照录自官方 README，本文没有执行：

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

**文件夹打不开，提示 Windows 找不到指定设备、路径或文件**：官方把原因归为杀毒软件移除了 rustyfiles 的文件，但把文件夹交给 rustyfiles 的注册表项仍然存在。README 给出的恢复方式是在 PowerShell 中执行：

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\Folder\shell\open", "HKCU:\Software\Classes\Folder\shell\explore", "HKCU:\Software\Classes\rustyfiles.Archive" -ErrorAction SilentlyContinue
```

这两段是文件被外部删除后的故障恢复命令，不是常规卸载步骤；普通卸载仍优先走「设置 › 应用」。

## 与资源管理器的对比

下表只整理官方文档明确写到的定位与能力，以及本文核对到的发布信息；资源管理器一侧只作功能归属的说明，未逐项实测，也不据此判断谁更合适：

| 维度 | Windows 资源管理器 | rustyfiles（官方口径） |
| --- | --- | --- |
| 身份与许可 | Windows 自带的系统组件 | 独立第三方程序，Rust 从零编写，MIT 许可，源码公开 |
| 与系统的关系 | 系统默认外壳 | 默认在资源管理器旁边运行；可选设为默认文件管理器，官方称卸载后改动会还原 |
| 多目录与并排 | 系统自带的文件浏览界面 | 标签页可重排、拖出成窗、固定和命名；双栏并排；命名会话可保存窗格布局 |
| 预览 | 系统自带的预览方式 | `Alt+P` 内置预览窗格；`Space` 启用独立程序 DirectLook |
| 归档处理 | 系统自带的归档相关功能 | ZIP、7z、RAR、tar 系列、ISO 像文件夹打开；ZIP、7z、tar 内可增删改；可创建 ZIP、7z、tar.zst |
| 文件操作 | 系统自带的复制与整理能力 | 自带复制引擎，支持冲突处理、暂停恢复、逐字节校验和限速；支持批量重命名与撤销重做 |
| 外观 | Windows 原生 | GPUI 绘制，默认 Mica，支持暗色和系统强调色；Windows 10 上部分效果退化 |
| 获取与维护 | 随 Windows 提供 | 需单独下载安装或解压；v1.3.4 安装包尚未签名；安装版后台自动更新 |

**官方公开的目标与数字，本文没有复现**：rustyfiles 把自己定位为资源管理器的替代品，并在 README 中与资源管理器及其他第三方文件管理器并列比较。首页的官方口径示例包括：打开含 10 万个文件的文件夹耗时约 0.1 秒（资源管理器 1.15 秒）；复制 1 万个零散小文件比资源管理器快 17 倍（1.0 秒对 17 秒）；把 2 万个文件移入回收站 0.02 秒（Windows 自带引擎 2.3 秒）；读取 RAR 比官方 UnRAR 快 10 倍。这些数字由项目方在自有测试机、特定版本和测试条件下得到，本文既没有复现，也没有在资源管理器上做独立对照，不应把它们当成读者电脑上必然出现的结果。

从对比能得到的实际判断是：rustyfiles 的差异集中在多目录并排、独立预览程序和对归档的直接浏览与编辑；它没有替换 Windows 的资源管理器，默认也不移除系统组件。需要这些差异去找它，只需要基础文件操作时继续使用资源管理器即可。

## 结论

如果需求只是在单个目录里做少量操作，资源管理器简单直接，无需额外安装。如果经常需要在两个目录间搬文件、不打开完整程序就想预览内容，或者希望把 ZIP、7z、RAR、tar、ISO 当文件夹直接翻看并对其中部分格式直接编辑，rustyfiles v1.3.4 在官方文档中给出了对应入口：标签页、双栏、`Space` 的 DirectLook 和像文件夹一样的归档视图。需要接受的现实是它仍是一个安装包未签名、可能被杀毒软件误报的新项目，Windows 10 与外壳模式也各有边界。更稳妥的路线是先从官方渠道取得安装版或便携版并校验哈希，以普通窗口使用，不把默认文件管理器交给它；需要回退时按上文在设置中关闭或卸载。

本文基于 [gelenmedya/rustyfiles 的 README](https://github.com/gelenmedya/rustyfiles) 的 [v1.3.4 标签版本](https://github.com/gelenmedya/rustyfiles/blob/v1.3.4/README.md)、[v1.3.4 Release 说明](https://github.com/gelenmedya/rustyfiles/releases/tag/v1.3.4) 与 GitHub API 返回的仓库、许可证和 Release 附件元数据整理；未在 Windows 上实机安装或运行，实测项留待补充。
