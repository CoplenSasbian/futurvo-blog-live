---
title: "Filee 能否不联网转换文件：安装、拖放流程与离线边界"
date: 2026-12-26T02:30:00+08:00
summary: "Filee 是免费开源的离线文件转换器，图片、文档、PDF、音视频等拖放即可转换。本文说明安装版与便携版怎么选，实测便携版启动内存约 330.7 MB，并记录 CLI 的 PNG→JPG、PNG→WebP 转换。"
tags: ["Windows", "文件转换", "Filee", "离线", "工具"]
cover: "/images/filee-offline-file-converter/cover.svg"
---

Filee 是一款免费、开源的文件格式转换器，v2.8.0 支持 Windows 10/11。它的用途是让你不必把文件上传到在线转换网站，也不必为了转文档先安装 Office，就能在本机完成图片、PDF、Word、Excel、PowerPoint、HWP/HWPX、电子书、视频、音频等常见格式的转换。文件不便外传、电脑在内网或没有外网的场景可以优先考虑它。本文说明安装版和便携版怎么选、怎么拖放转换，以及“离线”和格式覆盖各自成立的条件。

## 下载安装包

到 [Filee GitHub Releases](https://github.com/KnifeLemon/Filee/releases/latest) 下载最新稳定版。本文核对的是 [v2.8.0 发布页](https://github.com/KnifeLemon/Filee/releases/tag/v2.8.0)，2026-12-23 发布（UTC）；官网为 [filee.sh](https://filee.sh/zh-cn/)。Windows 发布包有四个，大小取自 GitHub Releases API：

| 文件 | 用途 | 大小（字节） |
| --- | --- | ---: |
| [`Filee-2.8.0-win-Setup.exe`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Setup.exe) | 常规 Windows 安装版 | 143,456,760 |
| [`Filee-2.8.0-win-Portable.zip`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Portable.zip) | 常规 Windows 便携版 | 180,255,687 |
| [`Filee-2.8.0-win-arm64-Setup.exe`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Setup.exe) | Windows on ARM 安装版 | 128,531,304 |
| [`Filee-2.8.0-win-arm64-Portable.zip`](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Portable.zip) | Windows on ARM 便携版 | 162,645,653 |

在“设置 → 系统 → 系统信息”里看到“基于 ARM 的处理器”，选带 `arm64` 的包，官方称它原生运行；其余电脑选不带 `arm64` 的包。

- **安装版 `Setup.exe`**：适合常规安装、以后在应用内更新，以及需要资源管理器右键菜单、登录时启动或 `filee` 命令的使用。安装阶段会请求一次管理员权限，装好后以普通用户身份运行。
- **便携版 `Portable.zip`**：解压到可写的文件夹，运行其中的 `Filee.exe` 即可，不需要安装。设置、下载的引擎和日志放在程序旁的 `data` 文件夹；该文件夹不可写时 Filee 会报错，不会改用用户目录。

首次启动时，Filee 会弹出“选择转换引擎”窗口，询问要下载哪些可选引擎；安装版只带小型引擎，跳过也能使用内置转换路线，之后可在 **Settings → Engines** 安装或移除。

## 实测：便携版启动、内存和 CLI

实测使用 `Filee-2.8.0-win-Portable.zip`（180,255,687 字节），解压后运行 `Filee.exe`。以下为单次观察，不是基准。

- **内存**：启动后主进程约 **330.7 MB** 工作集，250.0 MB 私有内存。
- **界面**：主界面是深色首页，包含拖放区、最近转换和左侧导航（常规、快捷操作、环形工具栏、预设、领域、自动转换文件夹、主题、转换引擎、关于）。
- **CLI**：`filee-cli.exe --version` 返回 `filee 2.8.0`。用 `filee-cli.exe convert test.png --to jpg -o out` 把一张 1568×965 的 PNG 转为 JPG，输出 184,698 字节，单次耗时约 **976 ms**；同一张图转 WebP 输出 83,978 字节，单次约 **1126 ms**（本机热缓存，不是基准）。
- **实测范围**：验证了便携版启动、内存、主界面和 CLI 的 PNG→JPG、PNG→WebP 单文件转换；GUI 拖放、文档/PDF/音视频和其他格式本次未实机验证。

![Filee 主界面](/images/filee-offline-file-converter/main.png)

*图：Filee 便携版首次启动后的首页。*

## 用拖放完成转换

![Filee v2.8.0 离线转换流程示意](/images/filee-offline-file-converter/flow.svg)

*图：按官方资料整理的流程：准备安装包和所需引擎，选文件与目标格式，转换后检查输出。*

以下步骤据官方 README、官网中文演示和引擎文档整理，界面按钮文案本次未逐项核对。

1. **放入主窗口。** 从资源管理器把文件拖到主窗口的拖放区，主页也有“最近的转换”记录可回看结果；安装了资源管理器菜单的，可在右键菜单选 Filee。
2. **按住 Ctrl 拖到格式上。** 从资源管理器或桌面按住 `Ctrl` 拖动文件，光标处会展开格式圆环，只显示适合这些文件的格式。按 `Tab` 或滚动鼠标滚轮可翻到圆环背面，查看不常用格式和工具。
3. **松开鼠标。** 把文件放到想要的格式上松开，进度环走完后，原文件旁就会出现转换结果。官方演示的例子是 `trip.jpg` 放到 PNG 后生成 `trip.png`。圆环不必先打开主窗口，结果默认保存在源文件所在文件夹。
4. **按需要先调预设。** 每种文件类型有独立的工具栏和预设，涉及质量、尺寸、DPI、PDF 压缩、音视频参数、输出文件夹和文件名。例如内置的视频转 GIF 预设是 12 fps、宽度上限 480 像素并保持宽高比。输出不符合预期时，先检查所用预设。
5. **批量也逐个验收。** 官方称可一次拖放多个文件并并行转换，某个文件失败不影响其他文件；但转换后仍要逐项打开确认，不能由“大部分成功”推断全部可用。

安装时加入了 `filee` 命令的，命令行也使用同一套引擎和预设，例如官方 README 的 `filee convert photo.heic --to jpg` 和 `filee convert *.png --to webp --quality 80 -o converted`，参数见 [filee.sh/cli](https://filee.sh/cli/)。默认只写出新文件；官方说明预设可以把原件在转换后移入回收站，验证可靠之前不要启用这类选项，先保留原件。

## 可选引擎

需要额外引擎的转换方向，没有安装对应引擎时会显示类似“Needs LibreOffice …”的提示。以下是和常见转换直接相关的几个引擎，占用为官方引擎文档给出的约数：

| 引擎 | 用来做什么 | 官方约计占用 |
| --- | --- | --- |
| FFmpeg | 全部视频与音频转换、音频提取等 | 下载约 100 MB，磁盘约 272 MB |
| LibreOffice（连同 H2Orestart、Java） | DOC、PPT、ODT、RTF 等旧格式或少见格式，以及部分文档的跨格式输出 | 下载约 420 MB，磁盘约 1.3 GB |
| Pandoc | 部分标记语言互转、Word 转 Markdown 等 | 下载约 42 MB，磁盘约 240 MB |
| Ghostscript | EPS/PS 与 PDF 互转、部分 PDF/A 等 | 下载约 20 MB，磁盘约 31 MB |
| calibre | 部分少见电子书格式的读取，以及 MOBI、AZW3 等输出 | Windows 下载约 297 MB，磁盘约 660 MB |

官方 IT 管理员文档称所有可选引擎合计下载超过 1 GB，用到哪个装哪个即可。如果目标电脑完全不能联网又要用这些引擎，应按官方 [docs/FOR-IT-ADMINS.md](https://github.com/KnifeLemon/Filee/blob/main/docs/FOR-IT-ADMINS.md) 提前在另一台能联网、Filee 版本相同的电脑上保存引擎文件，再复制过去安装；引擎卡片的 **Offline** 菜单提供“Save the files for another computer…”和“Install from downloaded files…”。本次未实测离线导入。

## 离线边界与格式兼容

“离线”指转换在本机完成，文件不上传到第三方服务器。但程序并非默认完全不联网：按官方隐私政策，启动后不久及之后每隔几小时会访问 GitHub（`api.github.com`）检查新版本，可在 **Settings → About** 取消勾选“Check for updates automatically”。手动安装或更新可选引擎、下载 OCR 语言包、打开预设广场时也会联网。要让日常使用少联网，先把所需引擎装到本机，再关闭自动检查更新。

- **格式数量有两组官方口径**：官网常见问答称可读取 18 大类共 300+ 种格式，其中 220 种安装后即可使用，其余依赖免费的可选引擎；README 功能栏写的是“270 种格式，无需其他软件”。两组数字来源不同，本文不作推断。具体选型请查 [README 格式表](https://github.com/KnifeLemon/Filee/blob/main/docs/readme/README.zh-CN.md#支持格式) 或 [官网格式目录](https://filee.sh/zh-cn/formats/)，确认源格式到目标格式这一组是否列出、是否带引擎角标。
- **常见文档能内置转换，部分格式不行**：DOCX、XLSX、PPTX 转 PDF 不需要 Office 或 LibreOffice；DOC、PPT、ODT、RTF 等旧格式或少见格式，以及部分需要字形整形的文档转 PDF 依赖 LibreOffice。HWP/HWPX 的 PDF、图片与互转由随安装包提供的 rhwp 处理，无需 Hancom Office。
- **转换不是还原**：PDF → PPTX 有可编辑幻灯片和每页一张图片两种路线，可编辑也不等于版式与原文件完全一致；扫描版 PDF 要得到可搜索、可复制的文字需要 OCR，不是普通 PDF 转 DOCX 的默认结果。有损格式丢掉的信息，不会因为换了扩展名而恢复。

## 使用限制

- **输出要自己验收**：文档翻看关键页面，图片查尺寸、透明度和颜色，音视频查时长与首尾。批量任务失败项会保留提示，把失败文件单独处理。
- **加密与受保护文件**：有密码的 ZIP、7Z、RAR 会弹窗询问密码；带密码的 ALZ、EGG 仍不能解压，受 DRM 保护的文件并非都能转换。来源不明的文件还要考虑本身可能携带恶意内容。
- **Windows 10 启动异常**：长期未更新的 Windows 10 上，若 Filee 一启动就退出且既无窗口也无报错，官方建议先安装最新的 Windows 累积更新。
- **大文件与成功率未测**：官网称不设文件数量或大小限制，这是官方口径；本次只测了两次 CLI 的单张图片转换，没有测试大文件、长视频或批量成功率。

## 结论

只需要转换内置路线覆盖的常见格式，可以下载安装版，或解压便携版先试；流程涉及音视频、旧版办公文档或少见电子书，先查出所需的可选引擎并装到本机。文件是否适合交给 Filee，以你用自己的副本转换并打开核对的结果为准。

## 仓库与下载

- GitHub 仓库：[KnifeLemon/Filee](https://github.com/KnifeLemon/Filee)
- Releases 下载：[最新版安装包与便携版](https://github.com/KnifeLemon/Filee/releases/latest)
- 官网：[filee.sh](https://filee.sh/zh-cn/)

Filee 是 C# 写的开源离线文件转换器，仓库里能看到源码、发布说明和格式文档。
