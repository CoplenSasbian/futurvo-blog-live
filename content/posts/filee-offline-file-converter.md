---
title: "Filee 能否不联网转换文件：v2.8.0 的安装校验、拖放流程与离线边界"
date: 2026-12-26T02:30:00+08:00
summary: "Filee v2.8.0 是离线文件转换器。本文按官方资料整理 Windows 下载校验、安装与便携版、拖放转换和输出检查，并实测便携版启动、内存、主界面和 CLI 的 PNG→JPG 转换，说明可选引擎、格式兼容与回退边界。"
tags: ["Windows", "文件转换", "Filee", "离线", "工具"]
cover: "/images/filee-offline-file-converter/cover.svg"
---

读完本文，你可以判断 Filee 是否适合你的离线转换场景，并在 Windows 10/11 上完成安装包核对、安装版或便携版的准备、一次拖放转换，以及按官方文档检查输出。文章也会说明“离线”和“300+ 格式”各自成立的条件。

版本与日期口径：本文核对的是 GitHub 仓库 [KnifeLemon/Filee](https://github.com/KnifeLemon/Filee) 的最新稳定版 **v2.8.0**，GitHub 发布时间为 2026-12-23（UTC）；依据包括该版本的[英文 README](https://github.com/KnifeLemon/Filee/blob/main/README.md)、[简体中文 README](https://github.com/KnifeLemon/Filee/blob/main/docs/readme/README.zh-CN.md)、[v2.8.0 发布说明](https://github.com/KnifeLemon/Filee/releases/tag/v2.8.0)、[官网中文首页](https://filee.sh/zh-cn/)和仓库文档，核对日期为 2026-12-26。**本文基于官方资料整理，并实测了便携版启动、内存、主界面和 CLI 的 PNG→JPG 转换**；GUI 拖放和其他格式未实测。

## 项目目的与适用场景

Filee 是一个免费、开源的文件格式转换器，由 Myeonggu Kim（KnifeLemon）开发和发布。GitHub API 显示仓库主要语言为 C#，许可是 MIT，[LICENSE](https://github.com/KnifeLemon/Filee/blob/main/LICENSE) 的版权口径为 © 2026 Myeonggu Kim 和 Filee 贡献者；随附第三方组件保留各自许可。

它要解决的问题是：把文件从一种格式转成另一种时，不必上传到在线转换网站，也不必为了常见文档格式先安装 Office。官网将它定位为免费、开源、无需注册的本地转换器；README 说明转换在你的电脑上完成，结果保存在原文件旁边，内置路线不需要 Microsoft Office、Hancom Office 或 LibreOffice，即使电脑装了 Office 或 Hancom Office，Filee 也不会使用它们。

它的适用范围包括图片、PDF、Word、Excel、PowerPoint、HWP/HWPX、电子书、视频、音频和压缩包等。Filee 的核心用途是格式转换，也提供裁剪、压缩、签名 PDF 等工具，但它不承诺每个方向都能转换或保持原样；是否需要额外引擎、输出能否编辑，取决于具体路线。

覆盖范围有两组官方口径，本文分开保留：

- [官网中文首页](https://filee.sh/zh-cn/)的常见问答称，可读取 **18 大类共 300+ 种格式**，其中 **220 种安装后即可使用**，其余使用免费的可选引擎。
- [README 功能栏](https://github.com/KnifeLemon/Filee/blob/main/docs/readme/README.zh-CN.md)目前写的是 **“270 种格式，无需其他软件”**，其下用数字角标区分需要可选引擎的格式。

两组数字都来自官方公开页面，差额原因本文不作推断。实际选型时，不要只凭总数决定，应直接查 [README 格式表](https://github.com/KnifeLemon/Filee/blob/main/docs/readme/README.zh-CN.md#支持格式)或[官网格式目录](https://filee.sh/zh-cn/formats/)：确认你的源格式和目标格式这一组是否列出、目标格式旁有没有引擎角标。

适合先考虑它的场景：文件不便上传到第三方服务器，电脑处于内网或经常没有外网，机器没装 Office，或者只是想用拖放快速处理一个常见格式的文件。前提是所需转换路线已经内置，或需要的可选引擎已经提前放到本机。

## 下载与校验

下载前先到 [Releases](https://github.com/KnifeLemon/Filee/releases/latest) 确认最新稳定版。本文核对时，[v2.8.0 发布页](https://github.com/KnifeLemon/Filee/releases/tag/v2.8.0)列出的 Windows 资产有四个，大小取自 GitHub Releases API 的 `size` 字段：

| 资产 | 大小（字节） | 适用 |
| --- | ---: | --- |
| [`Filee-2.8.0-win-Setup.exe`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Setup.exe) | 143,456,760 | 常规 Windows 安装版 |
| [`Filee-2.8.0-win-Portable.zip`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Portable.zip) | 180,255,687 | 常规 Windows 便携版 |
| [`Filee-2.8.0-win-arm64-Setup.exe`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Setup.exe) | 128,531,304 | Windows on ARM 安装版 |
| [`Filee-2.8.0-win-arm64-Portable.zip`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Portable.zip) | 162,645,653 | Windows on ARM 便携版 |

官方 README 给出的 Windows 系统要求是 **Windows 10/11**。先看处理器架构：如果“设置 → 系统 → 系统信息”显示“基于 ARM 的处理器”，选 `win-arm64` 开头的包，官方说明它原生运行，不经过 x64 仿真；其余电脑选不带 `arm64` 的包。官方还列出了 WinGet 渠道，命令为 `winget install KnifeLemon.Filee`，并提供 Microsoft Store 入口；本文只展开 GitHub Releases 里的安装包和便携包。

### 核对官方 SHA-256

官方发布页提供 [`Filee-2.8.0-SHA256SUMS.txt`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-SHA256SUMS.txt)，其中四个 Windows 资产对应的内容为：

```text
b78aafd6fe2b232486690c9372e4f68b7efca78071e972021462e771b4b63953  Filee-2.8.0-win-Setup.exe
e065718e82a939eb547234567bcb9ded4016a3e9204d7c801c553403f8d625f4  Filee-2.8.0-win-Portable.zip
a9eb46d7ec3e52559c123c0937c0f3af524f11e7cf0c5560707143e3e84b1d7e  Filee-2.8.0-win-arm64-Setup.exe
27a14ab0b398068ac3ef118398e4d9e2560f3cd01f3937c1b9507f7b3dcb5782  Filee-2.8.0-win-arm64-Portable.zip
```

下载完成后，在保存安装包的文件夹打开 PowerShell，把文件名换成你下载的那个，计算 SHA-256：

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath ".\Filee-2.8.0-win-Setup.exe"
```

把输出的 `Hash` 与上面清单中同一文件名的 64 位十六进制逐字比较，一致才说明下载内容与发布清单相符。官方同时提供同名清单的 `.sig` 文件（`Filee-2.8.0-SHA256SUMS.txt.sig`）；本文未读取或验证该文件，也不展开签名验证。哈希一致只能说明文件内容与清单相符，发布者身份还应通过官方签名来判断。

官方代码签名政策写明：Windows 版本使用颁发给 Myeonggu Kim 的 [Certum](https://www.certum.eu/) 开源代码签名证书，签名者为“Open Source Developer MYEONGGU KIM”；2.0.0 及更早版本没有签名。官方也说明，新版本在积累足够下载量之前仍可能触发 SmartScreen，官方给出的提示路径是“More info → Run anyway”。是否继续运行，应在核对官方来源、文件名、大小、哈希和签名之后自行判断。

### 安装版与便携版怎么选

- **安装版 `Setup.exe`**：适合希望常规安装、以后在应用内更新，以及需要资源管理器右键菜单、登录时启动或 `filee` 命令的使用方式。官方说明安装时可以添加资源管理器菜单、登录时启动、`filee` 命令和可选引擎。
- **便携版 `Portable.zip`**：解压后直接运行 `Filee.exe`，不需要先安装。官方称便携包的数据、下载的引擎和日志放在应用旁的 `data` 文件夹，登录启动与文件管理器集成保持关闭。
- **静默安装**：官方 README 给出的是 Inno Setup 参数 `/VERYSILENT /SUPPRESSMSGBOXES`，只在批量部署时可能用到，普通安装不需要。

## 安装、首次运行与引擎准备

### 安装版 Setup

运行 `Filee-2.8.0-win-Setup.exe`（ARM64 电脑用对应 arm64 安装包）。官方中文官网说明，安装 Filee 只需要在安装阶段提供一次管理员权限，安装程序会为所有用户安装到 Program Files；之后 Filee 以普通用户身份运行。README 说明安装程序是 Filee 自己的，界面使用与 Filee 相同的语言，电脑上无需另外安装任何组件。

官方 [v2.7.0 安全说明](https://github.com/KnifeLemon/Filee/releases/tag/v2.7.0)还提醒：正常启动 Setup，让它自己请求管理员权限，不要手动右键“以管理员身份运行”。v2.8.0 是 2.7.0 之后的版本，安装时按官方说明正常启动即可。

### 便携版 Portable

把 `Filee-2.8.0-win-Portable.zip` 解压到一个可写的文件夹，运行其中的 `Filee.exe`。官方 [docs/PORTABLE.md](https://github.com/KnifeLemon/Filee/blob/main/docs/PORTABLE.md)说明：便携发布包在 `Filee.exe` 旁带有一个空的 `filee.portable` 标记文件，设置、下载的引擎和日志因此保存在标记文件旁的 `data` 文件夹。

便携模式有两个前提和边界：`data` 文件夹必须可写，否则 Filee 会报告错误，不会退回到用户目录；转换工作文件夹、临时文件和引擎缓存仍沿用普通位置，不会一并进入 `data`。环境变量 `FILEE_DATA_DIR` 仍然优先于便携数据目录。

### 首次运行与可选引擎

安装包里只有小型引擎。官方 [docs/ENGINES.md](https://github.com/KnifeLemon/Filee/blob/main/docs/ENGINES.md)写明：大型引擎是可选的，首次启动时 Filee 会询问要下载哪些，之后可以在 `Settings → Engines` 安装或移除。还没下载可选引擎时，需要它的转换格会显示类似“Needs LibreOffice …”的提示。

下面这些引擎与常见转换类型直接相关，下载与磁盘占用均为官方引擎文档给出的约数：

| 引擎 | 官方说明的用途 | 官方约计占用 |
| --- | --- | --- |
| FFmpeg | 全部视频与音频转换，包括音频提取、部分字幕提取和写入 HEIC 等 | 下载约 100 MB，磁盘约 272 MB |
| LibreOffice（连同 H2Orestart、Java） | DOC、PPT、ODT、RTF 等旧格式或少见格式，以及部分文档的跨格式输出、复杂文字整形路线 | 下载约 420 MB，磁盘约 1.3 GB |
| Pandoc | 部分标记语言互转、Word 转 Markdown、Markdown 转幻灯片等 | 下载约 42 MB，磁盘约 240 MB |
| Ghostscript | EPS/PS 与 PDF 互转、部分 PDF/A、灰度 PDF、可选的更小 PDF 尝试 | 下载约 20 MB，磁盘约 31 MB |
| calibre | 部分少见电子书格式的读取，以及 MOBI、AZW3 等输出 | Windows 下载约 297 MB，磁盘约 660 MB |

官方 IT 管理员文档补充，所有可选引擎合计下载超过 1 GB，仅 LibreOffice 一项安装后就约占 1.3 GB；个别引擎占用以应用内显示的版本和你机器上的实际大小为准。OCR、语音转写、元数据写入等还有各自的可选组件，本文不展开。

安装版下载的引擎位于 `%LOCALAPPDATA%\Filee\engines`。官方解释，这个位置在应用目录之外，所以更新时能保留引擎；同时又归 Filee 的安装目录管理，卸载时可以一并移除。

### 给不能联网的电脑准备可选引擎

如果目标电脑完全不能联网，又必须使用 FFmpeg、LibreOffice 等可选引擎，应按官方 [docs/FOR-IT-ADMINS.md](https://github.com/KnifeLemon/Filee/blob/main/docs/FOR-IT-ADMINS.md)的离线路子提前搬文件：在一台能联网、且 **Filee 版本相同** 的电脑上保存引擎文件，再复制到目标电脑安装。应用内的引擎卡片有 Offline 菜单提供“Save the files for another computer…”和“Install from downloaded files…”；命令行做法如下，第一条在有网的电脑执行，第二条在离线电脑执行：

```text
filee engines download <id> -o "D:\filee-engines\<id>"
filee engines install <id> --from "D:\filee-engines\<id>"
```

把 `<id>` 换成引擎标识，可用 `filee engines --json` 查看。官方说明每条命令里的文件都会按当前 Filee 版本固定的 SHA-256 校验，缺失或哈希不符时不会解包安装；两台电脑需要使用相同的 Filee 版本。如果安装时没有把 `filee` 加入 PATH，可使用安装目录里的 `filee-cli.exe`。

### Windows 10 无法启动时的官方处理

官方 README 记录了一种特定故障：长期未更新的 Windows 10 上，如果处理器支持硬件强制堆栈保护（CET），Filee 和安装程序可能一启动就退出，既没有窗口也没有报错。**首选是安装 Windows 更新中的最新累积更新。** 只有无法更新时，官方才给出以下缓解办法：以管理员身份打开 PowerShell，为 Filee 关闭这一项保护：

```powershell
Set-ProcessMitigation -Name Filee.exe -Disable UserShadowStack
Set-ProcessMitigation -Name filee-cli.exe -Disable UserShadowStack
```

官方说明安装程序也要同样处理，把名称换成安装程序文件名（例如 `Filee-2.8.0-win-Setup.exe`）；使用便携版 ZIP 则只需要上面两行。要撤销，到“Windows 安全中心 → 应用和浏览器控制 → Exploit Protection 设置 → 程序设置”删除相应条目。这只针对官方描述的特定情况，不是所有启动失败的通用修复。

## 实测：启动、内存和 CLI 转换

测试环境同上。使用 `Filee-2.8.0-win-Portable.zip`，文件 180,255,687 字节，SHA-256 与 Release 一致；解压后运行 `Filee.exe`。

- **内存**：启动后主进程约 **330.7 MB** 工作集，250.0 MB 私有内存。
- **界面**：首次启动弹出“选择转换引擎”窗口；主界面是深色首页，包含拖放区、最近转换和左侧导航（常规、快捷操作、环形工具栏、预设、领域、自动转换文件夹、主题、转换引擎、关于）。
- **CLI 实测**：`filee-cli.exe --version` 返回 `filee 2.8.0`；用 `filee-cli.exe convert test.png --to jpg -o out` 将一张 1568×965 PNG 转为 JPG，输出 184,698 字节，单次耗时约 **976 ms**（本机热缓存，不是基准）。
- **本次未测**：没有在 GUI 里拖放转换，也没有测试 Office、PDF、视频、音频等格式；只验证了便携版启动、内存、主界面和 CLI 的 PNG→JPG。

![Filee 主界面](/images/filee-offline-file-converter/main.png)

*图：Filee 便携版首次启动后的首页。*

## 用拖放完成一次转换

![Filee v2.8.0 离线转换流程示意：核对安装包、安装或解压、首次运行准备引擎、选文件与目标格式、转换后检查输出](/images/filee-offline-file-converter/flow.svg)

*流程示意：确认安装包和所需引擎后，拖放到目标格式只是中间一步，最后还要检查实际输出。*

以下步骤按官方 README、官网中文演示和引擎文档整理，界面截图与中文按钮文案未在本文实机核对。

**1. 选文件。** 从资源管理器或桌面选文件，是官方主推的用法；也可以把文件拖到主窗口主页的拖放区。安装时添加了资源管理器菜单的，可以在右键菜单里选 Filee 转换。

**2. 按住 Ctrl 拖动，选择输出格式。** 在资源管理器或桌面按住 `Ctrl`，拖动文件，光标处会展开格式圆环，只显示适合这些文件的格式，不相关的格式不会出现。圆环的某一格可能是预设分组，能继续展开；圆环打开时按 `Tab` 或滚动鼠标滚轮，可以翻到背面查看不常用格式和工具。

**3. 把文件放到目标格式上转换。** 在想要的格式上松开，进度环走完后，原文件旁就会出现转换结果。官方演示的默认例子是 `trip.jpg` 放到 PNG 后生成 `trip.png`。圆环无需先打开主窗口，转换结果默认保存在源文件所在文件夹。

**4. 按需要先调预设。** 每种文件类型有独立工具栏和预设，涉及质量、尺寸、DPI、PDF 页面与压缩、视频音频、输出文件夹和文件名等。举个例子，官方内置的视频转 GIF 预设目标为 12 fps，宽度上限 480 像素并保持宽高比；预设编辑器可以改播放速度，帧率和分辨率由它自动决定。如果输出尺寸、帧率或压缩强度不符合预期，先检查所用预设是否符合你的要求。

**5. 批量或多个源文件。** 官方称可一次拖放多个文件并并行转换，某个文件失败不影响其他文件；多步路线（官方例子是 HWP → HWPX → DOCX）会自动找到。转换后仍要逐项看结果，不能由“多数成功”推断全部可用。

**6. 不习惯拖放时的其他入口。** 主页提供拖放区和最近转换记录；安装时可启用资源管理器菜单、快捷键和 `filee` 命令。命令行与应用使用同一套引擎和预设，例如官方 README 给出的：

```text
filee convert photo.heic --to jpg
filee convert *.png --to webp --quality 80 -o converted
```

完整命令和参数见 [filee.sh/cli](https://filee.sh/cli/) 或运行 `filee help`。

## 检查输出与核对结果

以下是建议的验收方法，不是本文的实测记录。

1. **确认文件真的生成在预期位置。** 默认应在原文件旁边，但预设可以改变输出目录和文件名，所以不要默认它一定同名。检查扩展名、文件大小不为零，再用目标格式对应的阅读器或播放器独立打开。主页的“最近的转换”也会列出结果，可直接打开文件，或用其他应用打开。
2. **检查内容，而不只看扩展名。** 文档至少翻看几页、几张表、几页幻灯片；图片核对尺寸、透明度和颜色；音频视频检查时长、首尾、字幕与轨道。对可编辑性要特别注意：官方文档写明 PDF → PPTX 有可编辑幻灯片和每页一张图片两种路线；使用你改过的旧预设时，可能仍是图片式幻灯片，需要在预设里确认是否打开了可编辑路线。官方把 PDF → DOCX 也列为可编辑路线，但“可编辑”不等于版式与源文件完全一致。
3. **批量时逐项核对失败项。** 官方进度界面会区分成功与失败，失败项保留提示。把每个失败文件单独处理，不要只看到大部分有输出就结束验收。
4. **先保留原件。** 默认行为是写出新文件，但官方功能说明提到，预设可以在转换后把原文件移到回收站；命令行 `--move-originals` 也会移动原件。在验证流程可靠之前，用副本转换，不要启用移动原件的选项，原件留在回收站也比永久覆盖安全。

## 离线边界、格式兼容与未验证项

### “离线”具体指什么

官方隐私政策称，Filee 在本地转换，从不上传文件，也不收集使用数据或发送遥测。与此同时，README 明确列出它会联网的情形：

- 启动后不久以及之后每隔几小时向 GitHub（`api.github.com`）检查有没有新版本；可在 `Settings → About` 取消勾选“Check for updates automatically”。
- 你按下更新按钮时下载更新；Windows 上 GitHub 不响应时，会从 Filee 的下载服务器 `dl.filee.sh` 取同一文件。
- 你选择安装或更新可选引擎，以及首次使用某种 OCR 语言包时下载这些组件；预设广场窗口打开时从 filee.sh 或 GitHub 加载预设。
- 你把浏览器中的链接拖到 Filee 上时下载该链接指向的文件，或点击链接打开浏览器。

因此，**“转换在本地、文件不上传”不等于程序默认完全不联网**。要让日常使用尽量少联网，可以先确认所需引擎已经在本机，再到 `Settings → About` 关闭自动检查更新；不要使用依赖联网的浏览器拖入和预设广场。官方隐私政策是本文依据，本文没有抓包、查看防火墙日志或拔网线验证。

### 官方写明的兼容与质量边界

- **办公文档与 HWP。** 常见 DOCX、XLSX、PPTX 转 PDF 走内置路线，不需要安装 Office 或 LibreOffice；README 格式表中带数字角标 ² 的旧格式或少见格式依赖 LibreOffice，例如 DOC、PPT、ODT、RTF 等。含阿拉伯文、希伯来文、印度系文字、泰文等需要字形整形文字的 DOCX、TXT、Markdown、HTML、XLSX、PPTX、HWPX，转 PDF 或图片时按官方说明改走 LibreOffice；没有它时文件会失败并给出提示，而不是生成错乱的 PDF。HWP/HWPX 的 PDF、图片与 HWP ↔ HWPX 互转由随安装包提供的 rhwp 处理，官方称无需 Hancom Office。
- **PDF 转出的可编辑性。** 官方 PDF → PPTX 可以生成可编辑文本框和图片，也可以生成每页一张图片的幻灯片；无法安全拆开的页面会保留为图片或背景。扫描版 PDF 要变成可搜索、可复制的文字需要 OCR，并不是普通 PDF 转 DOCX 的默认结果。
- **PDF 压缩与“转为图片页”。** v2.8.0 的压缩预设会按用途缩放或重新压缩图片：Smallest 72 dpi、Balanced 150 dpi、High quality 300 dpi；照片会重新保存为 JPEG，其余部分无损压缩。官方说明，如果某个 PDF 无法变得更小，会原样保留并提示。PDF → 图片页（Rasterize PDF）会让文字不再可选、通常文件更大；清理 PDF 会移除文档信息、附件等并破坏数字签名。这些操作都不会无损保留原件的全部信息。
- **视频、音频与 GIF。** 所有视频和音频转换依赖可选 FFmpeg；没有它，对应格式方向需要先安装。视频预设的硬件编码选项默认关闭，开启后对 H.264、HEVC 使用受支持的显卡编码，官方说明同质量下文件会略大；没有可用显卡时仍按原方式编码。内置 GIF 预设默认 12 fps、宽度上限 480 像素，这是预设限制，不是转换故障。
- **电子书。** 常见电子书路线内置，但部分少见格式的读取和 MOBI、AZW3 等输出依赖可选 calibre，准备离线环境时要一并算入下载和磁盘占用。
- **转换不是还原。** 有损源或中间步骤丢掉的信息不会因换扩展名恢复；把图片转成 PNG 或把文档转成 PDF，也不会自动提高原内容质量。官方并未承诺所有格式所有方向都无损。

### 加密、DRM 与恶意文件风险

受加密或复制保护的文件并非都能转换。官方 [v2.0.0 发布说明](https://github.com/KnifeLemon/Filee/releases/tag/v2.0.0)的早期口径是：受加密或复制保护（DRM）的文件，无论什么格式都不能转换。后续 [v2.6.0 发布说明](https://github.com/KnifeLemon/Filee/releases/tag/v2.6.0)新增了带密码压缩包的例外：有密码的 ZIP、7Z、RAR 等不再直接失败，Filee 会弹窗询问密码，密码只在本次转换结束前保留，不写入预设、历史或日志；但带密码的 ALZ 和 EGG 压缩包仍不能解压。本文没有用加密样本核对哪些受保护文件能转换，应以具体版本和格式的说明为准。对于来源不明的文件，还要考虑文件本身可能携带恶意内容：官方 [v2.7.0 安全说明](https://github.com/KnifeLemon/Filee/releases/tag/v2.7.0)列出了针对 RTF 引入本地图片、管理员权限安装程序加载库、恶意 PDF 消耗内存或中断转换的修复，并建议用户更新。本文没有用恶意样本或安全工具测试 v2.8.0。

### 本次未测的项目

- **GUI 拖放转换、输出检查、卸载与回退未实际操作。** 本次只运行了便携版并记录启动、内存、主界面，以及 CLI 的 PNG→JPG 单文件转换；没有测试 GPU 加速幅度或批量成功率。
- **格式总数和逐项兼容性未验证。** 官网称 300+、README 功能栏写 270，本文没有逐项计数；也没有验证 300+ 中任意一组源格式到目标格式都成功、无损或版式一致。Word、Excel、PowerPoint、HWP/HWPX、电子书、音频和视频的实际输出效果需用你的真实文件验收。
- **大文件边界未知。** 官网常见问答称不设文件数量或大小限制，这是官方口径，不是本文的性能结论。官方更新说明给出过一个明确边界：提取视频帧若将产生超过 100,000 张图片或写满磁盘，会在开始前拒绝。其余大文档、长视频、大型压缩包或批量任务的耗时、峰值内存和磁盘余量，本文均未测试。
- **无网和断网行为未验证。** 关闭自动更新检查后是否仍有其他连接、断网时提示如何处理、离线导入可选引擎的实际界面和错误分支，均未实机核对。
- **界面细节未核对。** 中文界面的具体翻译、主题以及不同版本之间的控件位置可能变化，本文以官方文档的英文名称和动作说明为主。

## 卸载与回退

### 卸载安装版

依据官方仓库 v2.8.0 的 [Uninstaller.cs 源码说明](https://github.com/KnifeLemon/Filee/blob/v2.8.0/src/Filee.Setup/Installation/Uninstaller.cs)，卸载程序会结束本次安装仍在运行的 Filee 程序，清理由该用户副本注册的资源管理器菜单、发送到快捷方式、登录启动项和 Windows 11 包，以及该安装由 Filee 下载的引擎；随后移除快捷方式、安装程序添加到 PATH 的条目、安装目录文件与卸载项。普通操作是在 Windows 的“设置 → 应用”下找到 Filee 并选择卸载（该页面的具体名称随系统版本显示）。

默认情况下，`%APPDATA%\Filee` 中的设置会保留，方便以后重装；只有在卸载过程中明确要求删除时才会删除。若确定不再使用并要清掉配置，可以在卸载时选择删除设置。

### 删除便携版

先退出 Filee，确认托盘里也没有仍在运行的后台进程，再删除解压出来的整个文件夹即可。这会一并删除 `Filee.exe`、`filee.portable` 标记和旁边的 `data`（设置与已下载引擎）；想把配置留给下一份便携版，就先保留 `data`。按官方文档，删除文件夹不会自动清掉仍位于普通位置的转换临时文件和引擎缓存。

### 回退到旧版本

官方 README 说 Filee 会提示新版本并可在应用内更新，Windows 安装版、便携版更新时会保留设置和引擎。本文在官方 README、发布说明和仓库文档中没有查到一键降级入口，也没有找到版本间配置兼容承诺。以下回退步骤是按两种安装方式给出的建议，**本文未实机演练**；可行的前提是更新前先保留退路。

- **安装版：** 更新前保留当前能用的旧版安装包，例如官方 [v2.7.0 Releases](https://github.com/KnifeLemon/Filee/releases/tag/v2.7.0)中的 `Filee-2.7.0-win-Setup.exe`，或你原先下载的那一个。若升级后需要回退，可先卸载新版，再安装保留的旧版。卸载默认保留 `%APPDATA%\Filee` 中的设置，但旧版本能否识别新版本写下的配置，官方文档没有说明；如果回退后配置异常，先备份该文件夹，再卸载并选择删除设置后重装旧版。
- **便携版：** 更新前把整个解压目录复制到别处备份，包括 `filee.portable` 和 `data`。需要回退时退出新版，改回运行备份的旧版目录即可；若要放回原位置，先移走新版目录，不要拿新版的 `data` 覆盖旧备份。官方说明 Windows 和 Linux 的便携副本可以原地更新并保留 `filee.portable` 与 `data`，但这不等于提供自动降级。
- **转换结果本身：** 如果只是某个输出不满意，原文件仍在，可换目标格式、预设或更换另一条可用引擎路线重试；不要为了回退而删除尚未确认可替代的原始文件。

## 结论

Filee 的目标很具体：让格式转换留在本机，用拖放或少量设置完成，并尽量不依赖 Office 和在线网站。v2.8.0 的官方资料显示，它已经覆盖图片、文档、PDF、HWP、电子书、音视频、压缩包等很多方向，Windows 同时提供 Setup 和 Portable 两种入口；MIT 许可、无强制账号和不上传文件的定位，适合文件不宜外传或网络条件受限的场景。与此同时，“离线”需要先把可选引擎搬到本机，“300+ 格式”也不能推导出所有转换都无损或可编辑。

如果你只需要转换带内置路线的常见格式，可以从官方 Releases 下载安装版，或解压便携版先试；如果工作流涉及音视频、旧版办公文档或少见电子书，应先在 [README 格式表](https://github.com/KnifeLemon/Filee/blob/main/docs/readme/README.zh-CN.md#支持格式)确认所需引擎，并按官方离线方法准备。由于本文未做实机验证，建议先用少量非关键副本验收输出，同时保留原件；更新前保留旧版安装包或便携目录，再决定是否把 Filee 用作日常转换工具。
