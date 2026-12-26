---
title: "用 Filee 在离线电脑上转换图片、文档和音视频"
date: 2026-12-26T02:30:00+08:00
summary: "以 JPG 转 PNG、DOCX 转 PDF 和视频提取 MP3 为例，按转换方向选择 Filee 引擎，准备离线安装文件。附便携版命令行试转结果和样本限制。"
tags: ["Windows", "文件转换", "Filee", "离线", "工具"]
recommend: 68
cover: "/images/filee-offline-file-converter/cover.svg"
---

[Filee](https://github.com/KnifeLemon/Filee) 是 Windows 10/11 上免费开源的文件转换工具。文件留在电脑里，可以从资源管理器拖放转换，也可以用命令行处理。

Filee 内置了 JPG 转 PNG、普通 DOCX 转 PDF 等功能。要从视频里提取 MP3，它会调用另一个程序 FFmpeg 来处理音视频。准备给一台不能联网的电脑装 Filee 时，要先弄清需要哪些转换引擎，把相应的安装文件一起带过去。

## 按输入和输出格式选引擎

打开 [Filee 格式表](https://github.com/KnifeLemon/Filee/blob/main/docs/readme/README.zh-CN.md#支持格式) 或[官网格式目录](https://filee.sh/zh-cn/formats/)，先找源文件类型，再看目标格式旁的引擎标记。例如，Filee 能直接读 EPUB，但要输出 AZW3，仍得准备 calibre。

普通 DOCX、XLSX、PPTX 转 PDF 不用装 Office。旧版 DOC、PPT，或含有阿拉伯文等需要特殊排版的文档，可能要用 LibreOffice。后者装完约占 1.3 GB，可以先拿一份实际文档转成 PDF，核对排版再决定是否安装。

下面是[官方引擎表](https://github.com/KnifeLemon/Filee/blob/v2.8.0/docs/ENGINES.md)里常用的几项。全部可选引擎合计下载量超过 1 GB。准备离线安装文件时看下载量，给目标电脑留空间时看磁盘占用。

| 引擎 | 用来做什么 | 官方约计占用 |
| --- | --- | --- |
| FFmpeg | 全部视频与音频转换、音频提取等 | 下载约 100 MB，磁盘约 272 MB |
| LibreOffice（连同 H2Orestart、Java） | DOC、PPT、ODT、RTF 等旧格式或少见格式，以及部分文档的跨格式输出 | 下载约 420 MB，磁盘约 1.3 GB |
| Pandoc | 部分标记语言互转、Word 转 Markdown 等 | 下载约 42 MB，磁盘约 240 MB |
| Ghostscript | EPS/PS 与 PDF 互转、部分 PDF/A 等 | 下载约 20 MB，磁盘约 31 MB |
| calibre | 部分少见电子书格式的读取，以及 MOBI、AZW3 等输出 | Windows 下载约 297 MB，磁盘约 660 MB |

## 选安装版或便携版

如果只想把 Filee 和引擎放在同一个文件夹里，选便携版，解压到可写目录，运行 `Filee.exe`。设置和引擎都保存在旁边的 `data` 文件夹。需要右键菜单或直接用 `filee` 命令，选安装版。

下表是我用的 [v2.8.0](https://github.com/KnifeLemon/Filee/releases/tag/v2.8.0)，也可以到[最新版发布页](https://github.com/KnifeLemon/Filee/releases/latest)下载。在 Windows 系统信息里看到“基于 ARM 的处理器”，就选带 `arm64` 的包。

| 电脑类型 | 安装版 | 便携版 |
| --- | --- | --- |
| Intel / AMD | [Setup.exe](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Setup.exe) | [Portable.zip](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Portable.zip) |
| Windows on ARM | [arm64 安装包](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Setup.exe) | [arm64 压缩包](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Portable.zip) |

## 把引擎带到不联网的电脑上

只做内置转换，可以跳过首次启动时的引擎选择，直接试转。要从视频里提取 MP3，可以按[离线安装说明](https://github.com/KnifeLemon/Filee/blob/main/docs/FOR-IT-ADMINS.md)准备 FFmpeg：

1. 在能联网的电脑上打开与离线电脑**同一版本**的 Filee，到 **Settings → Engines** 找到 FFmpeg，选 **Offline → Save the files for another computer…**。
2. 把保存下来的整个文件夹复制到离线电脑。打开 Filee，在 **Settings → Engines** 里选 **Offline → Install from downloaded files…**，从这个文件夹安装。
3. 断网后用一小段视频试转 MP3，打开结果听一听，核对时长。以后更新 Filee，要按新版本重新准备引擎文件，版本不符可能过不了校验。

![Filee v2.8.0 离线转换流程示意](/images/filee-offline-file-converter/flow.svg)

*图：按官方文档整理的离线转换流程。这次没有实测引擎导入和图形界面拖放。*

本地转换不上传文件，程序默认仍会检查更新。按[隐私政策](https://github.com/KnifeLemon/Filee/blob/v2.8.0/README.md#privacy-policy)，可在 **Settings → About** 取消勾选 **Check for updates automatically**。打开预设广场、下载引擎和 OCR 语言包也会联网。要识别扫描件里的文字，语言包也要提前准备。

## 在资源管理器里把 JPG 转成 PNG

按[官网演示](https://filee.sh/zh-cn/)，打开 Filee 后，在资源管理器里按住 `Ctrl` 拖动 `trip.jpg`。光标旁会出现格式圆环，把文件放到 PNG 上，原图旁就会多出 `trip.png`。没看到要选的格式，可以按 `Tab` 或滚动滚轮翻页。换成文档时，如果看到“Needs LibreOffice …”，就要回到引擎设置里补装 LibreOffice。

![Filee 主界面](/images/filee-offline-file-converter/main.png)

*图：便携版首页。也可以把文件拖到这里，从“最近的转换”打开结果。*

## 用便携版命令行分别输出 JPG 和 WebP

我实际试的是便携版里的 `filee-cli.exe`。两条命令读的是同一张 1568×965 的 `test.png`，`--to` 指定目标格式，`-o` 分别指定 `out` 和 `out-webp` 两个输出目录。

```powershell
.\filee-cli.exe convert test.png --to jpg -o out
.\filee-cli.exe convert test.png --to webp -o out-webp
```

JPG 为 184,698 字节，耗时约 976 ms；WebP 为 83,978 字节，约 1126 ms。留存的样本有个问题，`test.png` 的扩展名是 PNG，文件头却是 WebP。**这两次只能确认生成了两种输出，不能据此判断 PNG 解码性能。** 更多命令见 [Filee 命令行文档](https://filee.sh/cli/)。

批量处理前，用准备好的预设在断网状态下转一份副本。图片看颜色和透明度，文档翻到含表格和特殊文字的页面。检查过输出再转其余文件，先保留原件。
