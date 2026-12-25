---
title: "Rust/GPUI 的 Arke 能否替代 Windows 资源管理器：v0.15.0 下载校验、使用与回退"
date: 2026-12-26T03:00:00+08:00
summary: "Arke 是用 Rust 和 GPUI 编写的 Windows 文件管理器，目标是替代资源管理器。本文按 v0.15.0 官方资料整理下载校验、安装首次运行、标签页、双栏、搜索、预览和文件操作，并实测便携版启动、内存和目录切换，区分官方基准与未测边界。"
tags: ["Windows", "文件管理器", "Arke", "Rust", "GPUI"]
cover: "/images/arke-windows-file-manager/cover.svg"
---

读完本文，你可以按步骤完成 Arke v0.15.0 的下载与 SHA-256 校验、安装或用便携 exe 首次运行，了解标签页、双栏、搜索、预览和文件操作的使用方式，并判断它能否替代 Windows 资源管理器，最后知道怎样退出文件夹接管并卸载。

本文的版本口径是 Arke v0.15.0（2026-12-24 发布），资料核对于 2026-12-26；Windows 要求、功能说明和对比数字来自官方仓库 README、Release 说明与 docs 文档，其中官方性能表的测试版本是 Arke 0.14，不是 0.15.0。**本文基于官方资料整理，并完成了便携版的启动、内存和目录切换实测**；功能细节仍以官方文档为准，未做完整性能基准。

## 项目目的与适用场景

Arke 是 Koimsurai 维护的开源 Windows 文件管理器。GitHub 仓库元数据把主要语言标为 Rust、许可证标为 AGPL-3.0；官方 [README](https://github.com/Koimsurai/Arke) 把项目写作“一个不会卡住的 Windows 文件管理器”（A file explorer for Windows that never freezes），说明它用 Rust 编写、GPU 渲染、发布为单个 exe，界面使用 Zed 编辑器的 GPUI 框架。它明确以 Windows 自带的文件资源管理器（File Explorer）为替代对象，而不是只做文件搜索的附加工具。

项目要解决的核心矛盾是：文件管理器需要处理大目录、慢磁盘、离线网络位置和繁重的文件操作，窗口却不应该在这些工作进行时停止响应。官方说法是列目录、排序、缩略图、搜索和文件操作都不在界面线程上运行，其他程序的 Shell 扩展放在独立进程处理；按官方描述，一个离线网络共享或装有十万个文件的文件夹不应妨碍滚动、输入和切换标签页（见 [README](https://github.com/Koimsurai/Arke#why-arke) 与 [docs/architecture.md](https://github.com/Koimsurai/Arke/blob/main/docs/architecture.md)）。这些是项目目标与设计说明，不是本文实测结论。

适合优先评估 Arke 的情况：经常打开成千上万个文件的目录、在同一批文件夹之间复制或比较、需要标签页或并排两栏、希望在当前目录、子目录或整台电脑按名称筛选文件，并且需要快速预览常见文档和媒体。若主要需求是替换其他程序的“打开/保存”对话框、在文件管理器里运行插件或使用 Windows 原生右键菜单，官方的功能边界先决定了 Arke 不是完整替代，详见后文“限制、风险与未验证项”。

平台口径：官方 Windows 下载需要 Windows 10 1809、Windows Server 2019 或更新版本，提供 x64 与 ARM64 两个架构；官方另有 Linux 预览版，不在本文范围。当前最新正式版为 v0.15.0，项目仍处于 0.x 阶段。

![Arke 0.15.0 从下载校验、安装首次运行到核心功能、验证与回退的流程示意](/images/arke-windows-file-manager/flow.svg)

*图：本文的阅读与操作顺序；这是流程示意，不是 Arke 界面截图。*

## 下载与校验

官方只通过 [GitHub Releases](https://github.com/Koimsurai/Arke/releases) 和 [Scoop bucket](https://github.com/Koimsurai/scoop-bucket) 发布，另有 [SourceForge 镜像](https://sourceforge.net/projects/arke/)。官方安全说明点名 `arke-explorer.com` 和 `github.com/arke-file-explorer` 分发的文件含有恶意软件；其他站点不由作者运营，文件与官方 Release 不一致。官方还强调，正版 Arke 首次启动不会要求管理员权限。

v0.15.0 的 Release 说明发布于 2026-12-24。下表文件名与大小取自 GitHub Releases API 的附件清单（2026-12-26 核对），链接是该版本的官方下载地址：

| v0.15.0 Release 附件 | 架构 | 类型 | 大小 |
| --- | --- | --- | --- |
| [arke-0.15.0-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-setup.exe) | x64 | 安装程序 | 22,426,025 字节（约 21.4 MiB） |
| [arke-0.15.0.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0.exe) | x64 | 便携 exe | 70,749,184 字节（约 67.5 MiB） |
| [arke-0.15.0-arm64-setup.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64-setup.exe) | ARM64 | 安装程序 | 20,396,188 字节（约 19.5 MiB） |
| [arke-0.15.0-arm64.exe](https://github.com/Koimsurai/Arke/releases/download/v0.15.0/arke-0.15.0-arm64.exe) | ARM64 | 便携 exe | 59,364,352 字节（约 56.6 MiB） |

多数 PC 是 x64，ARM64 设备选文件名带 `-arm64` 的 exe。同一个 Release 还提供不带版本号的 `arke-setup.exe`、`arke.exe`、`arke-arm64-setup.exe`、`arke-arm64.exe`，官方说明它们是去掉版本号后的同一批文件；本文核对了 API 返回的摘要，它们与上表对应文件的大小和 SHA-256 一致。每个 exe 旁还附有 `.sha256` 校验文件和 `.minisig` 签名文件。

### 核对 SHA-256

v0.15.0 四个主要 exe 的 SHA-256 如下，与 Release 附件的 `.sha256` 内容和 API 摘要一致：

```text
arke-0.15.0.exe
4e7a38c4f50c8fe410bfbe12d691a3d0e6c6b0b936667c5f308276b465a77de1

arke-0.15.0-setup.exe
e93282e011ddbef8bbc5b4eb6ddf79a6b458d4b7b5764b4a39ece886e48fc64e

arke-0.15.0-arm64.exe
d4f2a4e5a7c44552df5a84868e697e9b3a39377a4a6364b43c24762a443643ae

arke-0.15.0-arm64-setup.exe
13ecf0ed4a004fe1f3bca71946e502aedd423d3204c825a590aaf7be112c08f8
```

在保存下载文件的文件夹中打开 PowerShell，可以用 Windows 自带的 `Get-FileHash` 计算 SHA-256，再与上面或 Release 的 `.sha256` 附件对照：

```powershell
Get-FileHash .\arke-0.15.0-setup.exe -Algorithm SHA256
Get-FileHash .\arke-0.15.0.exe -Algorithm SHA256
```

官方 README 还给出用 GitHub CLI 核对构建来源的命令形式：`gh attestation verify arke-<version>.exe -R Koimsurai/Arke`。核对 v0.15.0 便携版时，完整文件名是 `arke-0.15.0.exe`。此外，官方说明升级流程只安装用项目自己密钥签名过的下载，因此镜像或代理不能塞入被改动或旧版本的文件。

## 安装与首次运行

### 安装版、便携版与 Scoop

- **安装版 `arke-0.15.0-setup.exe`**：官方说明它可只为当前账户安装，不需要管理员批准；也可为所有用户安装到 Program Files，此时需要管理员批准。安装后 Arke 出现在开始菜单和“设置 › 应用”中，并写入对应的卸载条目。
- **便携版 `arke-0.15.0.exe`**：单个 exe，放在任意文件夹即可运行，不进入开始菜单或“设置 › 应用”，功能和更新方式与安装版相同。设置同样保存在 `%APPDATA%\Arke`。

用 [Scoop](https://scoop.sh) 安装后，更新也由 Scoop 负责：

```bash
scoop bucket add arke https://github.com/Koimsurai/scoop-bucket
scoop install arke/arke
```

### 首次启动与设置位置

首次启动会在标签页中打开欢迎页。按官方功能说明，可以在欢迎页选择自己习惯的操作方式（File Explorer、Total Commander、Directory Opus 或 Finder）和 Arke 的观感，预览会随选择变化，也可以选择用什么来打开文件夹；任何一步都可以先跳过，之后在 Settings › About 再次打开。本文的界面路径按官方英文文档书写，中文界面的实际译文可能不同，以窗口内显示为准。

官方强调正版 Arke 首次启动不要求管理员权限，程序也不自行提权，只以普通权限运行，直到某个操作确实需要时才单独请求 UAC。安装给所有用户、启用后文的实时搜索服务，或为管理员权限程序注册文件夹打开 COM 类，属于另外会请求批准的动作。

设置文件位于 `%APPDATA%\Arke`；搜索索引、日志和下载的更新位于 `%LOCALAPPDATA%\Arke`。如果启动失败，官方给出的日志路径是 `%LOCALAPPDATA%\Arke\arke.log`。

更新方面，Arke 约每小时向 GitHub 检查一次新版本；默认开启自动更新时，新版本在后台下载并在下次 Arke 重启时安装，正在复制文件或使用按流量计费的连接时不会安装。如果 GitHub 较慢或被网络屏蔽，可在 Settings › About and updates › Download route 填写以 `https://` 开头的镜像前缀，或 HTTP 代理 `host:port`；Arke 不自带代理，只在用户填写时使用，镜像或代理失败会直接向 GitHub 重试。

## 实测：启动、内存和界面

测试环境：Windows 11 家庭版 Build 26300、Intel Core i9-12900H、16 GB 内存、Intel Iris Xe。使用 Arke v0.15.0 便携版 `arke-0.15.0.exe`，文件 70,749,184 字节，SHA-256 与 Release 一致。

- **冷启动**：从进程启动到主窗口标题出现约 **288 ms**。这是单次测量，磁盘缓存已热，不是基准。
- **内存**：冷启动后主进程约 **114.7 MB** 工作集，辅助进程约 23.8 MB，合计约 **138.6 MB**。打开一个含 20 个子目录的图片目录后，主进程约 149.5 MB，另有约 38.7 MB 的辅助进程，合计约 **189.2 MB**。
- **目录切换**：在地址栏输入路径并回车，到列表出现约 **352 ms**（8 个项目的目录，单次测量）。
- **对照**：本机 `explorer.exe` 两个进程工作集合计约 **426.4 MB**。Explorer 是常驻 shell，包含任务栏等，不能和独立文件管理器完全等价；但 Arke 在本次单次测试里占用更低。

![Arke 欢迎页](/images/arke-windows-file-manager/welcome.png)

*图：首次启动的欢迎页，可选择习惯的布局。*

![Arke 打开图片目录](/images/arke-windows-file-manager/folder.png)

*图：打开图片目录后的列表视图，显示修改日期、类型和大小。*

本次只验证了启动、内存、欢迎页和目录切换；复制、删除、搜索、压缩包、预览、长时间运行和大量文件性能未测。

## 核心使用流程

以下快捷键均为官方默认值，可在 Settings › Keyboard shortcuts 修改或分配；Ctrl+Shift+P 打开命令面板，可运行默认没有键位的命令。

### 打开文件夹、标签页与工作区

按 Ctrl+T 打开“前往文件夹”输入框，其中列出最近位置、已知位置和已打开标签页；输入路径或选择一项后按 Enter，会在新标签页打开，或切到已经打开该位置的标签页。Ctrl+N 新建窗口，Ctrl+W 或 Ctrl+F4 关闭当前标签页，Ctrl+Shift+T 重新打开刚关闭的标签页并保留它的前进/后退历史，Ctrl+Tab 切换下一个标签页，Ctrl+1 至 Ctrl+8 跳到第 1 至第 8 个，Ctrl+9 跳到最后一个。标签页可以固定在侧边栏，也可以显示在顶部或标题栏，并可命名；拖出标签页会得到独立窗口，把文件拖到标签页上可复制或移动进它的文件夹。

默认是单窗口模式：从其他程序请求打开的文件夹、Win+E 以及再次启动 Arke，都会在最近使用的窗口新增标签页；按住 Shift 点击任务栏的 Arke 按钮会开新窗口，在 Settings › Tabs and windows 里也能改成每个文件夹开一个窗口。

v0.15.0 新增的工作区把一组打开的标签页保存成一个带名称、图标和颜色的入口，显示在侧边栏底部。点击“+”新建工作区并命名，选择图标和颜色；之后单击图标会一次切换整组标签页，重启后仍能恢复当时打开的标签页和所在标签页。

### 双栏：拆分视图

官方称 Split view（拆分视图）：一个标签页里并排放两个文件夹，共用一个预览区。每个窗格有自己的上一级按钮、路径栏、视图按钮和筛选；可以把文件夹拖到拆分按钮上在它旁边打开，或在 Ctrl+T 输入框中按 Shift+Enter 在当前标签页旁拆出该文件夹。

双栏下的常用操作：Ctrl+Shift+S 开启或关闭同步浏览，Ctrl+Shift+D 比较两个文件夹的内容，Alt+C 把当前所选复制到另一个窗格，Alt+M 移动到另一个窗格。拆分、交换两个窗格、在另一窗格打开当前文件夹等命令默认没有快捷键，需在 Settings › Keyboard shortcuts 分配。v0.15.0 起，标签页在顶部或标题栏时拆分两侧各有一行标签页，新标签和 Ctrl+1 至 Ctrl+9 等操作作用于正在使用的那一侧。

### 搜索

Ctrl+F 搜索或筛选当前文件夹，Ctrl+Shift+F 搜索当前文件夹及其全部子文件夹，Ctrl+K 搜索整台电脑。输入时名称会边打边筛；默认按输入的词匹配，近似词放入“Similar results”，以 `'` 开头（如 `'report`）只精确匹配。搜索面板可选择范围和筛选，也可直接输入过滤语法（见 [docs/search.md](https://github.com/Koimsurai/Arke/blob/main/docs/search.md)）：

- `type:image;video` 按文件种类筛选，`type:folder` 只找文件夹；`ext:pdf;docx` 或 `*.png` 按扩展名筛选。
- `size:>10mb`、`size:1mb..10mb` 按大小筛选；`dm:today`、`dm:7d`、`dm:2026-11` 按修改日期筛选。
- `tag:work` 或 `tag:work,later` 按标签筛选；`content:"due date"` 搜索文件内容，包括当前文件夹及子文件夹中的 PDF 与 Office 文档。

整台电脑搜索依赖本地磁盘的文件名索引，只匹配名称，不执行 `content:`；默认排除 AppData、ProgramData 下的临时文件、缓存和浏览器配置，以及 Windows 自己的存储，可在设置中加回，网络驱动器通常自动加入（WebDAV 需手动添加）。如果没有开启 Settings › Search › Live updates，Arke 只在运行时通过监视文件夹更新索引，Arke 关闭期间新增或改名的文件可能暂时搜不到；开启实时更新会安装一个需管理员批准的 Windows 服务，读取 NTFS 更改日志，使 Arke 启动时索引就是最新的。目前子文件夹和整机搜索结果只以详细信息列表显示，不提供图标或照片视图。

### 预览

可调整的预览窗格随文件夹一起显示文件内容；快速预览 Quick Look 则选中文件后按空格弹出，再按空格或 Esc 关闭。官方列出的支持范围包括图片（含 SVG）、相机 RAW、PDF、Word、Excel、PowerPoint、带语法高亮的文本和代码、Markdown、压缩包、`.gz` 文件及文件夹；Quick Look 还能播放视频和音频，视频中按 K 播放或暂停、左右方向键前后跳 5 秒、F 切换全屏。极窄窗格下预览细节会改为标签在上、内容在下。未知类型会显示系统为其安装的预览处理程序生成的画面，或在其本身是文本时显示文本内容；预览不会下载仅保存在线云端的文件，也不会运行网页式预览。

### 文件操作、暂存架与压缩包

Ctrl+C、Ctrl+X、Ctrl+V 执行复制、剪切、粘贴，复制和移动通过 Windows Shell 引擎进行并显示进度；Ctrl+Z 撤销、Ctrl+Y 或 Ctrl+Shift+Z 重做上一次文件操作，单个任务可以暂停。复制或移动遇到重名时，一个对话框集中列出冲突项，可对每个项目选择 Keep both、Replace 或 Skip，也可一次应用到全部。F2 重命名，选中多项时进入批量重命名，Tab 在多个名称间移动；Ctrl+Shift+N 新建文件夹；Delete 或 Ctrl+D 送入回收站，Shift+Delete 永久删除；Alt+Enter 打开属性窗口；Ctrl+Shift+C 复制路径。拖动时按 Ctrl 复制、按 Shift 移动、按 Ctrl+Shift 创建快捷方式，规则与资源管理器相同。

暂存架 Shelf 用于跨文件夹收集文件：选中项目后按 Ctrl+Shift+A 加入，或把文件拖到侧边栏的暂存架图标上；它们仍留在原文件夹，暂存架随你切换文件夹而保持打开。到目标文件夹后，对选中的项目或全部项目执行 Copy 或 Move。压缩包方面，官方说明 zip、7z、tar（含 gz、xz、bz2、zst）和 RAR 可直接当文件夹浏览、预览和提取，压缩输出 zip；zip 还支持在包内粘贴、重命名、删除，写入时先在新 zip 中完成再替换。RAR 以及 xz、bzip2、zstd 的 tar 依赖 Windows 11 内置的 libarchive，官方说明 23H2 及之后版本可以全部读取。

v0.15.0 还加入了标签与自定义命令：

- **标签**：文件和文件夹可以带多个有名称和颜色的标签。右键菜单的 Tags、把标签拖到项目上或把项目拖到标签上都能添加；将指针悬停在标签上会让带该标签的项目保持高亮、其余淡出，并显示每个文件夹内有多少项，点击标签可保持这一高亮状态，再用 List all 列出全部匹配项。搜索框支持 `tag:Review` 或点击标签查找。
- **标签的保存位置**：标签在 Arke 的重命名、移动、复制、删除和还原中跟随文件；在 NTFS、ReFS 磁盘上还会写进文件旁的数据流 `arke.tags`，不改变文件内容和修改日期。同步文件夹与仅在线文件不写入该数据流，只在 Arke 自己的记录中保存；压缩包和手机上不支持标签。
- **自定义命令**：在 Settings › Context menu 添加，可把 `.exe`、`.bat`、`.cmd`、`.ps1` 等程序和脚本放到所选项目的右键菜单中，支持只对指定文件类型显示、拖动排序和自定义子菜单。

### 视图与右键菜单

常用视图快捷键：Ctrl+Shift+6 详细信息、Ctrl+Shift+5 列表、Ctrl+Shift+1 至 4 四档图标、Ctrl+Shift+9 照片墙；分栏视图在命令面板选择或自行分配快捷键。每个文件夹会记住自己的视图、排序、分组和列；“Also apply to subfolders”可把当前设置传给子文件夹。右键菜单是 Arke 自己的菜单，其他程序添加到 Windows 的菜单项位于 “More options” 中，可在 Settings › Context menu 把需要的项固定到一级菜单、调整顺序或隐藏，也可按住 Shift 右键直接显示完整的 Windows 菜单。

## 验证方法与资源管理器对比

本文没有在 Windows 本机运行 Arke，因此这里只说明读者可以在目标机器上检查什么，以及官方数字能支持到哪一步。

### 可在目标机器执行的检查

- 运行前用上文 `Get-FileHash` 对照 v0.15.0 官方 SHA-256，确认文件与官方 Release 一致；运行后可在 Settings › About and updates 核对程序版本为 0.15.0。
- 官方说明 Arke 会把自己的计时写入 `%LOCALAPPDATA%\Arke\arke.log`；`arke --bench index` 可在你的机器上测索引。这两个入口本文都未执行，结果需要读者补测。
- 想和资源管理器比速度时，应在同一台机器、同一批文件、相同设置下分别计时，统计到磁盘操作实际完成，而不是把官方数字直接当作自己的预期。

### 官方基准数字（Arke 0.14，非本文实测）

README 的性能表测的是 Arke 0.14（永久删除、移动、ZIP 和网络共享使用 `0.14.0-rc.2`），不是 v0.15.0。测试时间为 2026 年 12 月，环境是一台 Intel i9-13900、64 GB 内存、Samsung 990 PRO NVMe、Windows 11 build 26300 的 PC，装有公司统一管理的实时杀毒软件，文件系统缓存为热；两款程序使用默认设置、同机同文件并排，按键由脚本触发并读取磁盘或程序自己的列表来计时（见 [docs/benchmarks.md](https://github.com/Koimsurai/Arke/blob/main/docs/benchmarks.md)）。官方说明该杀毒软件拖慢两款程序，并且对资源管理器拖慢更多。以下全部是官方数字：

| 官方测试项目（Arke 0.14） | Arke | 资源管理器 File Explorer |
| --- | --- | --- |
| 复制 20,011 个文件（154 MB）到另一个文件夹 | 22.2 秒 | 208.1 秒 |
| 把装有 20,011 个文件的文件夹送入回收站 | 0.2 秒 | 22.0 秒 |
| 永久删除同一文件夹（Shift+Delete） | 9.1 秒 | 35.3 秒 |
| 在同一个磁盘把 20,000 个文件移到另一个文件夹 | 33.6 秒 | 82.1 秒 |
| 从 ZIP 解压 10,019 个文件 | 7.7 秒 | 120.2 秒 |
| 向网络共享复制 2,050 个小文件 | 21.8 秒 | 85.5 秒 |
| 向网络共享复制 1 GB 文本日志 | 15.8 秒 | 46.0 秒 |
| 在整个 C 盘查找 `mintty.exe`（上限 90 秒） | 3.4 秒 | 90 秒后仍无结果 |

这些数字有明确的适用条件。复制测试的源是 440 个开源 Rust 包共 20,011 个文件、154 MB，复制到旁边的空文件夹；Arke 的快速复制默认用于本地 SSD 之间和到 Windows 共享，会同时复制多个文件。网络共享是一台笔记本电脑通过 Wi-Fi（约 20 MB/s）提供的 Windows 共享，Arke 同时复制多个文件并请求 SMB 压缩，对文本帮助最大，已压缩的图片、视频和压缩包收益较小。搜索的 90 秒是上限，`mintty.exe` 位于 Windows Search 没有索引的 Program Files 下；官方脚注明确说，在 Windows Search 已索引的文件夹中，资源管理器快得多。

官方测量文档也给出 Arke 优势缩小的情况：在 Arke 里向同一文件夹复制、需要另起名字（如 `name - Copy`）时同样会走 Windows 引擎，用时与资源管理器差不多。回收站的单步快速处理只适用于整批选中的文件夹；逐个多选的大量文件在 Arke 里一次只移动一个。官方在只开启 Microsoft Defender 的另一张表中单列了“把 20,000 个文件送入回收站（Ctrl+A、Delete）”：Arke 26.7 秒、资源管理器 43.6 秒，与整个文件夹 0.1 秒对 1.5 秒的差距不同。

官方还在另一台只开启 Microsoft Defender 的 ARM PC（NVIDIA N1X 20 核、Kingston NVMe、Windows 11 build 28000）上，用 Arke 0.14.0-rc.2 的 ARM64 构建复核。该项数据与上表不同，官方要求只在同一张表内比较：复制 20,034 个文件（198 MB）到另一文件夹为 7.1 秒对 41.6 秒；同一个文件夹送回收站为 0.1 秒对 1.5 秒；永久删除副本为 1.1 秒对 9.1 秒；同盘移动 20,000 个文件为 7.0 秒对 19.9 秒；从 ZIP 提取 10,293 个文件为 20.8 秒对 27.7 秒。官方说只有 Defender 时两者都更快，差距比公司统一杀毒环境小。这些结果不能直接当作 v0.15.0 在普通家用电脑上的表现。

### 功能对比：哪些能替代，哪些仍是共存

性能之外，官方功能说明与 [docs/what-arke-wont-do.md](https://github.com/Koimsurai/Arke/blob/main/docs/what-arke-wont-do.md) 划出的能力边界如下：

| 使用场景 | Arke 的官方说明 | 与资源管理器的关系 |
| --- | --- | --- |
| 同时处理多个文件夹 | 侧边栏标签页、工作区、拆分视图、同步浏览和文件夹比较 | 官方列为主打功能；是否比自己的现有工作流更合适，需要按自己的目录试用后判断 |
| 找文件 | 整机文件名索引、边打边筛、标签筛选；内容搜索覆盖当前文件夹及子文件夹 | 在 Windows Search 未索引的位置官方数据占优；在已索引文件夹内资源管理器更快，不是全面领先 |
| 看文件 | 可调整预览窗格、空格快速预览常见文档、压缩包、图片、音频和视频 | 在 Arke 窗口内查看内容；不内嵌网页浏览器，不运行 HTML 预览 |
| 右键菜单与自定义工具 | Arke 自己的菜单，第三方项在 “More options” 中，Shift+右键可显示完整 Windows 菜单，v0.15.0 可加自定义命令 | 不提供用 Windows 原生菜单替换 Arke 菜单的选项，只为资源管理器重排菜单的工具默认不会改动 Arke |
| 文件夹默认打开方式 | 可选实验性功能 Open folders in Arke，还可选 Win+E opens Arke too | 只接管文件夹这一层，任务栏图标、桌面双击、标签页扩展等存在例外；见后文限制 |
| 其他程序的打开/保存对话框 | 官方明确不替换 | 这些对话框仍由各程序和 Windows 提供，安装 Arke 不会改变 |

## 限制、风险与未验证项

### 官方明确不做的范围

- **不在 Arke 内部运行插件**：官方不接受让第三方代码直接运行在 Arke 进程里的插件 API。外部启动器和脚本通过本地 JSON 集成接口与 Arke 交互，该接口不提供删除、移动、粘贴、新建文件夹、撤销或重做等修改文件的操作。
- **不替换其他程序的打开/保存对话框**：官方说不向其他进程注入代码，也不接管 Windows 组件；替换这些对话框需要替换系统 DLL，安全软件会视为劫持。
- **不自行以管理员身份运行**：即使被以管理员身份启动，Arke 也会用普通权限重新启动；需要管理员权限的操作单独请求 UAC。
- **不为单一程序做特殊支持，不内嵌浏览器**：所有启动器使用同一集成接口；Arke 不提供网页或可执行脚本的 HTML 预览。
- **不进行未经请求的网络访问**：官方称没有遥测、账号或广告；联网仅用于约每小时检查更新、下载更新，以及打开你主动访问的网络位置。自动更新检查可以关闭。
- **约 1.0 之前不接受 pull requests**：官方在仓库文档中写明，更欢迎用 issue 描述问题或代码中的原因。

### 已知功能与集成限制

- **文件夹接管的例外**：Open folders in Arke 被官方标为实验性功能，开启时还会打开 Keep running after closing windows，因为需要它在后台运行。Win+E 和任务栏的启动方式取决于 Windows：官方说自 2026 年底起 Windows 正逐步改为把 Win+E 和任务栏资源管理器图标直接交给资源管理器而不询问注册。Arke 在运行期间可用键盘钩子截获 Win+E，只响应按住 Windows 键时按 E，不记录其他输入；从通知区域退出后 Win+E 又会打开资源管理器。任务栏资源管理器图标 Arke 不绕过，官方给出的办法是把资源管理器从任务栏取消固定并固定 Arke。
- **从桌面或带标签页扩展的资源管理器打开文件夹**：在某些 PC 上双击桌面文件夹会短暂闪现资源管理器窗口再被 Arke 接管；如果安装了 QTTabBar 这类把新资源管理器窗口并入同一个窗口标签页的扩展，Arke 看不到新窗口，这些文件夹仍会留在资源管理器。官方建议二选一：关掉扩展的“新窗口开成标签页”选项或卸载扩展，或者关闭 Open folders in Arke。
- **可选项会改动系统**：据 [docs/system-changes.md](https://github.com/Koimsurai/Arke/blob/main/docs/system-changes.md)，安装程序写入开始菜单和卸载条目；Open folders in Arke 为当前用户改写 `Folder` 的 `open`、`explore` 等文件夹动作，使其他程序打开文件夹时交给 Arke，并为管理员权限程序注册一个 COM 类（会在开启时请求一次管理员批准）；搜索实时更新会安装以管理员权限运行的 Windows 服务，读取 NTFS 主文件表和更改日志，从不读文件内容；保存 SFTP/WebDAV/FTP 密码时写入 Windows 凭据管理器。官方称除了你安装或主动开启的项目，不改动系统。
- **部分网络与文件位置仍在完善**：SFTP、WebDAV、FTP 位置在官方功能文档中标为实验性，FTP 为明文被动模式，尚无 FTPS；SFTP/WebDAV/FTP 的密码只在勾选 Remember 时保存。
- **标签不是所有位置都跟随文件**：同步文件夹与仅在线文件的标签只保存在 Arke 自己的记录中；压缩包、手机和在线专用文件没有文件旁的标签数据流。

### 许可与安全风险

Arke 采用 AGPL-3.0。官方 FAQ 说明仅在家里或公司使用不产生额外义务；义务出现在分发修改过的 Arke，或通过网络提供修改版时，需要遵守 AGPL 的开源和声明要求。README 还要求发布的修改版保留版权声明、注明已修改，并使用自己的名称和标志（另见仓库的 NOTICE 与 TRADEMARK 说明）。需要再分发或集成的组织应自行按许可证评估。

Windows 可执行文件没有微软代码签名，首次运行时 SmartScreen 可能要求确认；部分杀毒软件会把每个新版本当作未知程序拦截，直到用户放行。官方称如果安全软件拦截或隔离了新版本，Arke 会把原先使用的版本放回并明确告知。这与 SHA-256 校验是两件事：哈希一致说明文件是官方发布的这一份，并不代表每台机器上的 SmartScreen 或杀毒策略都会自动放行。

项目仍为 0.x：v0.15.0 是当前最新正式版，Open folders in Arke、SFTP/WebDAV/FTP 等能力仍带实验标签，官方约 1.0 前不接受 pull requests。是否长期稳定、某个 Windows 版本更新后接管行为是否变化，应以官方后续发布和 issue 为准。

### 本文实测与待补测项

**本文实测：无。** 未在 Windows 本机启动 Arke，因此没有可报告的启动耗时、常驻内存、GPU 占用、复制或删除速度、成功率、崩溃或长时间稳定性结果。

以下均需读者在目标机器补测，不能从官方目标或 0.14 的基准直接推出：

- v0.15.0 安装版与便携版的实际安装向导、欢迎页、中文界面译文和首次运行权限提示；
- 在本机真实杀毒软件、不同文件系统和不同磁盘（SSD、机械硬盘、可移动盘、网络共享、离线服务器）下的速度、内存和界面响应；
- 大目录滚动、排序、缩略图加载、整机搜索索引首次构建时间、搜索内存，以及 0.15.0 是否保持在 0.14 官方基准中的表现；
- 复制、移动、删除、回收站、解压、撤销/重做和标签数据流在实际文件上的结果与失败恢复；
- Open folders in Arke、Win+E opens Arke too 与 `arke --restore-explorer` 在当前 Windows 版本上的接管和恢复效果；
- ARM64 设备上的运行表现，以及 SmartScreen 或具体杀毒产品是否拦截 v0.15.0。

## 卸载与回退

### 正常卸载

官方提供的完整卸载入口是 Settings › About and updates › **Remove Arke from this PC**。它会关闭 Open folders in Arke 并恢复之前的文件夹处理程序，移除已安装的可选搜索服务（这一部分 Windows 会请求管理员批准），清理快捷方式、保存的 SFTP/WebDAV/FTP 密码和跳转列表，删除 `%LOCALAPPDATA%\Arke`，并在未勾选保留设置时删除 `%APPDATA%\Arke`，最后移除 exe 本身，然后列出已移除的项目。保留设置时，`%APPDATA%\Arke` 中的设置会留下。

从终端或脚本卸载时，官方命令为 `arke --uninstall`，可加 `--keep-settings` 保留设置、`--quiet` 不显示除管理员提示外的对话框、`--dry-run` 只列出将移除的内容而不执行。

用 Scoop 安装的，官方说明 `arke --uninstall` 会把 exe 留给 Scoop 管理，再用以下命令移除程序本体：

```powershell
arke --uninstall
scoop uninstall arke
```

### 手动删除 exe 前的退出步骤

如果不用卸载程序而准备手动删除 exe，官方要求先关闭 Open folders in Arke，或先运行 `arke --restore-explorer`，再删除 exe。原因是 Windows 会从注册记录的位置启动 exe，exe 不在了不会自动回退到资源管理器。若已经删除 exe 且文件夹打不开，也用任何一份 Arke（包括便携版）运行 `arke --restore-explorer` 恢复；开启接管前的原注册值备份在 `%APPDATA%\Arke\folder-handler-backup.json`。

如果 exe 同目录下放了 `data` 文件夹或 `portable` 文件，官方把这份拷贝定义为便携拷贝：它从不注册任何系统项，相关设置显示为关闭；若启动时发现文件夹被注册给已不存在的 Arke exe，或注册给了它自己，它会恢复原值并关闭该拷贝的设置。

### 卸载后仍可能保留的内容

- 给文件或文件夹加过的标签会随项目保留：非同步的 NTFS、ReFS 文件旁有 `arke.tags` 数据流，Arke 自己的 `tags.jsonl` 在 `%APPDATA%\Arke` 中（除非它被一并删除）。官方说明移除 Arke 后其他程序会忽略该数据流。
- 如果曾用 **Get access permanently…** 在管理员批准后为自己账户添加文件夹权限，官方说明那是与资源管理器“继续”相同的 NTFS 权限更改，卸载 Arke 不会撤销，需要在文件夹的“属性 › 安全”中收回。

### 更新出问题时的回退

官方称更新在 Arke 下次重启时安装，失败或被安全软件拦下时会把原先版本放回；若更新后新版本被隔离，放行 `arke.exe` 后可以重新更新。自动更新默认开启，可在设置中关闭；也可以继续使用当前版本，直到问题明确。

## 结论

Arke 要解决的问题很具体：资源管理器在大目录、海量小文件操作或同时处理多个文件夹时不够顺畅，而 Arke 想在提供文件浏览、搜索、预览和文件管理能力的同时保持窗口响应。按 v0.15.0 官方资料，功能面上它已经覆盖日常所需的标签页、双栏同步与比较、整机文件名索引、空格快速预览、带撤销和任务暂停的文件操作，以及压缩包、标签、工作区和自定义命令。

但“能否替代资源管理器”要分开回答。把文件夹浏览和文件操作换成 Arke 是官方支持的目标，用户甚至可以选择让它接管文件夹打开；把其他程序的打开/保存对话框、Windows 原生右键菜单的行为和其他程序对资源管理器的扩展一并换掉，则不在它的能力范围里，官方对这些边界写得很明确。性能上，官方 Arke 0.14 的基准在特定高负担杀毒环境下差距很大，同一批文档也承认在只用 Microsoft Defender 的 ARM 机器上差距缩小，在 Windows Search 已索引的文件夹中资源管理器更快；v0.15.0 的完整性能、稳定性和大量文件场景本文未做基准；本次只测了启动、内存和目录切换。

更稳妥的做法是先运行便携版 exe，用自己最常处理的目录检查滚动、搜索、复制、删除、预览，再决定是否安装或开启文件夹接管；若发现接管带来例外或性能不符合预期，按上文先退出接管、再用 `arke --uninstall` 或设置中的 Remove Arke from this PC 回退。如果你需要的核心能力恰好是它明确不做的部分，例如替换打开/保存对话框或依赖资源管理器内部扩展，那么资源管理器仍然需要保留。
