---
title: "用 Filee 离线转文件，要提前装哪些引擎？"
date: 2026-12-26T02:30:00+08:00
summary: "普通图片互转、DOCX 转 PDF 可以直接用 Filee。音视频和部分旧文档要另装引擎，电脑不能联网也可以从另一台电脑导入。"
tags: ["Windows", "文件转换", "Filee", "离线", "工具"]
recommend: 68
cover: "/images/filee-offline-file-converter/cover.svg"
---

要在一台不联网的 Windows 电脑上把 JPG 转成 PNG，带上 Filee 就够了。要从视频里提取 MP3，还得带上 FFmpeg。两件事都在本机完成，区别在于安装包里有没有你需要的引擎。

## 先查要转成什么格式

在 [Filee 格式表](https://github.com/KnifeLemon/Filee/blob/main/docs/readme/README.zh-CN.md#支持格式) 或 [官网格式目录](https://filee.sh/zh-cn/formats/) 里找到源文件类型，再看目标格式旁有没有引擎标记。比如 Filee 能直接读 EPUB，但把它转成 AZW3 还得装 calibre。

普通 DOCX、XLSX、PPTX 转 PDF 不用装 Office。旧的 DOC、PPT，或含有阿拉伯文等需要特殊排版的文档，可能要用 LibreOffice。它装完约占 1.3 GB，不妨先拿一份实际要处理的文件试转。

下面是[官方引擎表](https://github.com/KnifeLemon/Filee/blob/v2.8.0/docs/ENGINES.md)里常用的几项。全部可选引擎合计要下载超过 1 GB，按需选就好。

| 引擎 | 用来做什么 | 官方约计占用 |
| --- | --- | --- |
| FFmpeg | 全部视频与音频转换、音频提取等 | 下载约 100 MB，磁盘约 272 MB |
| LibreOffice（连同 H2Orestart、Java） | DOC、PPT、ODT、RTF 等旧格式或少见格式，以及部分文档的跨格式输出 | 下载约 420 MB，磁盘约 1.3 GB |
| Pandoc | 部分标记语言互转、Word 转 Markdown 等 | 下载约 42 MB，磁盘约 240 MB |
| Ghostscript | EPS/PS 与 PDF 互转、部分 PDF/A 等 | 下载约 20 MB，磁盘约 31 MB |
| calibre | 部分少见电子书格式的读取，以及 MOBI、AZW3 等输出 | Windows 下载约 297 MB，磁盘约 660 MB |

## 给离线电脑准备安装包

免费开源的 [Filee](https://github.com/KnifeLemon/Filee) 支持 Windows 10/11。可以下载[最新版](https://github.com/KnifeLemon/Filee/releases/latest)，下表是我用的 [v2.8.0](https://github.com/KnifeLemon/Filee/releases/tag/v2.8.0)。在 Windows 系统信息里看到“基于 ARM 的处理器”，选带 `arm64` 的包。

| 电脑类型 | 安装版 | 便携版 |
| --- | --- | --- |
| Intel / AMD | [Setup.exe](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Setup.exe) | [Portable.zip](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-Portable.zip) |
| Windows on ARM | [arm64 安装包](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Setup.exe) | [arm64 压缩包](https://github.com/KnifeLemon/Filee/releases/download/v2.8.0/Filee-2.8.0-win-arm64-Portable.zip) |

需要右键菜单或 `filee` 命令就选安装版。便携版解压到可写目录，运行 `Filee.exe` 即可，设置和引擎都在旁边的 `data` 文件夹里。首次启动可以跳过引擎选择，之后再到 **Settings → Engines** 补装。

按[离线安装说明](https://github.com/KnifeLemon/Filee/blob/main/docs/FOR-IT-ADMINS.md)，在能联网的电脑上打开**同一版本**的 Filee，找到需要的引擎，选 **Offline → Save the files for another computer…**。把整个文件夹复制到离线电脑，再选 **Offline → Install from downloaded files…**。更新 Filee 后要重新准备，版本不符可能过不了校验。

![Filee v2.8.0 离线转换流程示意](/images/filee-offline-file-converter/flow.svg)

*图：按官方文档整理的操作步骤。引擎导入和拖放本次未实测。*

文件不上传，程序仍会自动检查更新。按[隐私政策](https://github.com/KnifeLemon/Filee/blob/v2.8.0/README.md#privacy-policy)，可在 **Settings → About** 取消勾选 **Check for updates automatically**。打开预设广场、下载引擎和 OCR 语言包也会联网。要识别扫描件里的文字，记得把语言包也备好。

## 用一份副本试转

按[官网演示](https://filee.sh/zh-cn/)，在资源管理器里按住 `Ctrl` 拖动 `trip.jpg`，把它放到光标旁圆环的 PNG 上，原图旁就会多出 `trip.png`。按 `Tab` 或滚动滚轮能翻到更多格式。看到“Needs LibreOffice …”之类的提示，就说明还缺引擎。

![Filee 主界面](/images/filee-offline-file-converter/main.png)

*图：便携版首页。可以拖入文件，也可以从“最近的转换”打开结果。*

这次用便携版的 `filee-cli.exe`，拿同一张 1568×965 的 `test.png` 转了两次：

```powershell
.\filee-cli.exe convert test.png --to jpg -o out
.\filee-cli.exe convert test.png --to webp -o out-webp
```

JPG 为 184,698 字节，耗时约 976 ms；WebP 为 83,978 字节，约 1126 ms。留存样本的扩展名是 PNG，文件头却是 WebP，这两次只能确认生成了两种输出，不能据此判断 PNG 解码性能。

批量转换前，先断网，用准备好的预设转一份副本。图片检查透明度和颜色，文档翻到表格和特殊文字所在的页面。确认结果可用再批量处理，先保留原件。更多命令见 [Filee 命令行文档](https://filee.sh/cli/)。
