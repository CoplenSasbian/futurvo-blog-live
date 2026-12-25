---
title: "Mister Download Manager 能否替代 IDM 或 Motrix：纯 Rust 下载管理器 v0.6.1 的安装、浏览器接管与回退"
date: 2026-12-26T02:40:00+08:00
summary: "Mister Download Manager 是从零用纯 Rust 编写的 GPL-3.0 开源下载管理器，官方 README 以 IDM 为对照。本文按 v0.6.1 资料梳理下载校验、安装、浏览器接管、多连接下载、续传、队列与扩展，并实测便携版启动、内存和主界面。"
tags: ["下载工具", "Mister Download Manager", "Rust", "Windows", "开源软件"]
cover: /images/misterdownloadmanager-rust-download-manager/cover.svg
---

读完本文，你可以判断 Mister Download Manager（官方缩写 MDM）是否适合接替你正在用的 IDM、Motrix 一类下载管理器，并按官方说明在 Windows 上完成 v0.6.1 的下载、校验、安装、首次运行、浏览器接管和基本使用。

**版本与日期口径：** 本文核对日期为 2026 年 12 月 26 日；截至此时，GitHub Releases API 返回的最新版为 v0.6.1，发布日期为 2026-12-20T04:07:44Z。**本文基于官方资料整理，并实测了便携版启动、内存和主界面：** 没有实际下载文件，没有实测下载速度、续传成功率或浏览器兼容性，也没有与 IDM、Motrix 做同机对比。下文文件名、大小、命令、路径和界面名称均来自官方 README、Release、帮助文档与仓库 API；实际使用时若已有更新，以 [Releases 页面](https://github.com/anefzaoui/misterdownloadmanager/releases) 为准。

## 项目目的与适用场景

[官方 README](https://github.com/anefzaoui/misterdownloadmanager/blob/main/README.md) 把 Mister Download Manager 定位于从零编写的 clean-room 下载管理器，使用纯 Rust，面向 Windows、Mac 和 Linux。仓库语言标注为 Rust，GitHub API 标注许可证为 GPL-3.0；README 的许可说明是 GNU GPL 第 3 版或任意后续版本。项目声明与 IDM 的开发商 Tonec Inc. 无关，没有使用 IDM 的代码或资源，并在 “Why switch from IDM?” 一节把 IDM 作为替代对象，公开了对比表。

“纯 Rust”是项目的技术定位，不等于所有下载路径只靠单个 Rust 程序完成。README 的组件说明同时列出 egui、librqbit、zip 等库，并写明视频下载使用以独立程序运行的 yt-dlp，7z 和 RAR 可选调用 7-Zip。

从官方说明看，它适合这些需求：

- **Windows 桌面下载管理器。** 官方提供 Windows 10/11 的 x64、ARM64 和 32 位构建，安装版可注册浏览器助手，便携版可从独立文件夹运行。
- **希望在浏览器里接管下载。** 官方提供 Chrome Web Store 和 Firefox 附加组件页的扩展，配套本地助手把点击的下载链接交给 MDM。
- **需要分段多连接、续传、队列或定时任务。** README 和帮助页给出了这些功能的操作入口与限制，本文在“核心使用流程”中按实际使用顺序说明。
- **关注开源许可和跨平台。** 官方另提供 Linux 的 deb、rpm、AppImage、tar.gz 和 macOS 的 dmg；各平台当前的已知缺口见“限制、风险与未验证项”。

如果你主要想确认“它是不是比 IDM 或 Motrix 更快”，先看文末对官方基准口径和未实测项的说明：本文不给出这类结论。

## 下载与校验

官方下载渠道是 [misterdownloadmanager.com](https://misterdownloadmanager.com/) 或 [项目 GitHub Releases](https://github.com/anefzaoui/misterdownloadmanager/releases)。v0.6.1 的发布页是 [v0.6.1 Release](https://github.com/anefzaoui/misterdownloadmanager/releases/tag/v0.6.1)，文件都列在 Assets 中。官方下载页说明 Chrome Web Store 和 Firefox 附加组件页只提供浏览器扩展，应用程序要从上述两个渠道获取；社区打包（例如 AUR）由志愿者维护，不是官方发布。

常规 Intel 或 AMD 处理器的 64 位 Windows 10/11，先看这四个文件：

| v0.6.1 的文件名 | 是什么 | Release API 列出的大小 |
| --- | --- | --- |
| `MisterDownloadManager-0.6.1-setup.exe` | 安装版。官方 Getting started 默认建议选它；可设置浏览器集成、`.torrent` 与磁力链接关联 | 34,004,676 字节（约 34.0 MB） |
| `MisterDownloadManager-0.6.1-portable.zip` | 便携版。解压即用，列表、设置等数据放在程序旁的 `data` 文件夹；浏览器集成需要安装版 | 41,622,530 字节（约 41.6 MB） |
| `MisterDownloadManager-0.6.1-x64.zip` | 不含安装器的程序包。数据仍保存在 `%APPDATA%\misterdownloadmanager`；可按官方文档手动注册浏览器助手 | 41,621,468 字节（约 41.6 MB） |
| `MisterDownloadManager-0.6.1-extension-chromium.zip` | 手动加载 Chromium 扩展用的压缩包；一般用户从商店安装更方便 | 506,685 字节（约 0.5 MB） |

这里的字节数来自 Release API 的资产大小，是安装程序或压缩包本身的大小，不是安装后的磁盘占用。同一 Release 还提供 ARM64 和 32 位的安装与便携文件，例如 `MisterDownloadManager-0.6.1-setup-arm64.exe` 为 30,974,142 字节、`MisterDownloadManager-0.6.1-setup-x86.exe` 为 32,718,298 字节，另有 Windows 7 SP1 的 `setup-win7-x64.exe`、`setup-win7-x86.exe` 及对应 zip，以及 macOS、Linux、Android 的资产。选安装文件前先确认处理器架构：Getting started 说明 x64 文件在 Windows 11 ARM 电脑上也能经 Windows 转译运行，但官方称更慢；ARM64 安装版覆盖已安装的 x64 版时，列表和设置仍保留。

### 核对 SHA-256 和发布清单

官方下载页的 “Check your download” 一节要求从同一 Release 下载 `SHA256SUMS.txt` 和其签名 `SHA256SUMS.txt.sig`，计算所下文件的 SHA-256，再和清单中同名文件的一行比较。Windows 上官方给出 `Get-FileHash` 或 `certutil`，Linux 和 macOS 用 `shasum -a 256`。以安装版为例，在文件所在目录的 PowerShell 中运行：

```powershell
Get-FileHash .\MisterDownloadManager-0.6.1-setup.exe -Algorithm SHA256
```

官方 `SHA256SUMS.txt` 对本文提到的四个文件列出的是：

- `MisterDownloadManager-0.6.1-setup.exe`：`f459d0f181af30eeff4e6d21de6fc1f7a16a0ee0714e7953e48ed53c8a863e37`
- `MisterDownloadManager-0.6.1-portable.zip`：`75773fb74ca20b32b4a9e93ba78b358c8af4c5744f09605d946db48a1f991d75`
- `MisterDownloadManager-0.6.1-x64.zip`：`c9e0355962ec1cce19c3f9cb16e202f67f5c6806c0ef8baa6ab377a2d7c677d1`
- `MisterDownloadManager-0.6.1-extension-chromium.zip`：`bcfe6b7298a58201a6c532f060a37c77be7cc39c44021b019360bac9b44a4347`

比较时大小写不敏感，哈希一致说明文件和官方清单指向的副本相同。本文只读取了官方 Release 的清单文本，没有下载这些安装包，也没有在本机计算哈希。

若还要确认清单本身没被替换，官方页面给出的做法是用 GnuPG 导入 MDM 的发布密钥后运行 `gpg --verify SHA256SUMS.txt.sig SHA256SUMS.txt`，预期报告来自指纹 `5826 D399 249D E856 EA08 7D80 2E29 3C28 E8A6 9D74` 的 Good signature。本文未执行验签，也不把哈希或签名核对写成对程序行为的独立安全审计。

### 官方安装包的 Windows 提示

官方下载页说明 v0.6.1 的安装程序尚未代码签名，所以 SmartScreen 可能显示 “Windows protected your PC”。官方建议先核对文件名 `MisterDownloadManager-0.6.1-setup.exe`，再选择 **More info → Run anyway**；README 的状态一节也把 code signing 列为 “Not yet”。如果哈希不符，或文件不是从上述官方渠道取得，官方要求不要运行它。官方另在[安全说明](https://misterdownloadmanager.com/safety.html)解释杀毒软件误报、数据收集与隐私口径；这些内容本文未独立核实。

### 用 WinGet 安装或升级

官方 README 还列出 Windows 包管理器 WinGet 的命令：

```powershell
winget install AhmedNefzaoui.MisterDownloadManager
winget upgrade AhmedNefzaoui.MisterDownloadManager
```

据官方 Getting started，WinGet 会下载 setup 并跳过安装向导里的问题直接安装。写作时，`microsoft/winget-pkgs` 仓库的 `manifests/a/AhmedNefzaoui/MisterDownloadManager` 目录下已有 `0.5.2`、`0.6.0`、`0.6.1` 三个版本。本文未运行这两条命令。

## 安装与首次运行

### 运行安装版

官方 Getting started 的 “Install with the setup” 给出以下顺序。以下按钮、位置和路径均照官方文档，未在本机逐步点击验证。

1. 运行 `MisterDownloadManager-0.6.1-setup.exe`。
2. 选择安装后的界面语言，Windows 的显示语言已经预选；安装程序列出 MDM 支持的所有语言。
3. 选择安装范围：只为你自己安装不需要管理员权限，位置是 `%LOCALAPPDATA%\Programs\Mister Download Manager`；为这台电脑上所有人安装则进入 `Program Files`。
4. 勾选安装程序要执行的动作：**Set up browser integration (Chrome, Edge, Brave, Firefox)**、**Open .torrent files and magnet links with Mister Download Manager**、**Start Mister Download Manager when Windows starts**、**Create a desktop shortcut**（默认不勾）。
5. 点击 **Install**，再点击 **Finish** 启动 MDM。

安装程序最后一步会检查 MDM 能否在这台电脑运行：缺少或损坏 Microsoft Visual C++ 运行库时会提示，并可选从 Microsoft 下载安装后再检查；找不到绘制窗口的图形驱动时会提示解决办法。这些检查是官方文档描述，本次未执行安装，无法确认实际弹窗。Getting started 说明 WinGet 安装时，安装向导的提问会被跳过。

### 首次启动向导

第一次启动会打开 **Welcome to Mister Download Manager** 窗口，按顶部步骤用 **Back**、**Next** 前进到最后一步的 **Finish**。官方说明每一步都可以直接按 **Next** 跳过，也可以在任何一步按 **Close** 或关闭窗口结束向导；结束后向导不再回来，设置仍可在菜单里找到。用安装版安装并在安装程序中选过语言时，首次启动的语言步骤不再出现。

- **Language**：其他安装方式首次运行会列出语言，点击后立即切换。之后可在 **View → Language** 修改。
- **Video helpers**：向导检查 yt-dlp、ffmpeg 和 Node.js，缺失项各有自己的 **Install** 按钮；**Yes, download them (recommended)** 下载全部缺失项，官方称总共约 100 MB，一次下载，关闭向导也会继续。不点就不会下载任何一项；按 **Next** 可以留到首次下载视频时再装。README 说明 Windows 安装包已自带对应处理器的 ffmpeg，因此首次视频下载不需要另取 ffmpeg；yt-dlp 等在需要时由用户确认安装。不下载视频的用户不需要为了试用下载管理器而安装它们。
- **Browser extension**：列出 MDM 找到的浏览器，并提供 **Add the extension**。便携版不会出现此步骤；如果某个浏览器的扩展已经连上 MDM，该浏览器也不再列出。

### 程序数据放在哪里

官方 Getting started 和 portable 文档给出以下位置，均未在本次 Windows 上实际查看：

| 运行方式 | 列表和设置等数据位置 | 说明 |
| --- | --- | --- |
| 安装版、`-x64.zip` | `%APPDATA%\misterdownloadmanager`，列表文件为 `downloads.json` | 以用户配置目录保存，不在程序目录 |
| `-portable.zip` | 程序旁的 `data` 文件夹 | 下载列表、设置、日志、主题、视频辅助程序（若安装）等留在该文件夹；官方称便携版不写注册表，但在 Torrent settings 手动开启 `.torrent`/磁力关联会写入当前账户的注册表 |
| 下载的成品文件 | 默认在用户的 **Downloads** 文件夹，按文件类型分子目录 | 可在 **Options → Save to** 修改；便携版的下载文件默认也去这里，除非另行指定 |

README 状态一节提醒：翻译是机器生成的，部分等待母语者审校。因此首次启动看到的中文界面由机器翻译生成并不意外，这属于官方当前状态。

## 实测：启动、内存和界面

测试环境同上。使用 `MisterDownloadManager-0.6.1-portable.zip`，文件 41,622,530 字节，SHA-256 与 Release 一致；解压后运行 `misterdownloadmanager.exe`。

- **内存**：启动后主进程约 **134.1 MB** 工作集，辅助进程约 15.4 MB，合计约 **149.5 MB**。
- **界面**：深色主窗口，左侧分类（压缩包、文档、音乐、程序、视频、种子、未完成、已完成、队列），顶部工具栏（添加 URL、添加种子、续传、停止、删除、选项、计划任务、启动队列、停止队列、预览），空状态提示“尚无下载任务”。
- **本次未测**：没有实际下载文件，也没有测多连接速度、续传、浏览器接管或与 IDM 的对比；只验证了便携版能启动、内存和主界面。

![Mister Download Manager 主界面](/images/misterdownloadmanager-rust-download-manager/main.png)

*图：首次启动后的主界面，尚未添加下载任务。*

## 浏览器接管

### 开启接管：安装时注册助手，启动后添加扩展

浏览器集成由两部分组成：安装版在 Windows 注册一个浏览器与 MDM 通信的本地助手（`misterdownloadmanager-nmhost.exe`），浏览器侧还要安装扩展。官方文档写明：

1. 在安装向导勾选 **Set up browser integration (Chrome, Edge, Brave, Firefox)**；该选项默认已勾选。如果之前没勾，可以重跑安装程序。
2. 按浏览器添加扩展：Firefox 从 [Mozilla Add-ons 的 Mister Download Manager 页面](https://addons.mozilla.org/firefox/addon/mister-download-manager/) 点击 **Add to Firefox**；Chrome、Edge、Brave、Opera、Vivaldi、Helium 等 Chromium 系浏览器从 [Chrome Web Store 页面](https://chromewebstore.google.com/detail/mister-download-manager/ejoleppdfgjdndddcjoehopknmlglojp) 安装。Edge 中按钮显示为 **Get**，商店版本同时支持 Edge、Brave、Opera、Vivaldi 和 Helium。Firefox 页面也用于 Zen 和 LibreWolf。
3. 回到网页点击 ZIP、EXE 等下载链接，预期打开 MDM 的 **Download File Info**，点击 **Start Download** 开始。

官方 browser-integration 文档列出的扩展最低版本为 Chrome 和 Edge 109 或更高、Firefox 115 或更高；Safari 17 或更高（要求 macOS 14 或更高）仅用于 macOS 版。这是官方给出的最低版本，不是本文对所有浏览器发行版的实际兼容测试。

### 哪些下载会被接管

browser-integration 文档说明扩展会检查 MDM 的选项，下列条件都通过才交给 MDM：

- **Options → General → Use advanced browser integration** 已开启；关闭后不把下载交给 MDM。
- **Options → General → Capture downloads from the following browsers** 中该浏览器已勾选。
- 文件类型在 **Options → File types → Automatically start downloading the following file types** 中，且文件不小于 “Don't take files smaller than” 所设的大小下限（0 表示不限）。默认列表包含 ZIP、RAR、7Z、EXE、MSI、ISO、PDF、MP4 等很多类型，未列出的可以自行加入。
- 来源站点既不在扩展中临时暂停，也不在 **Don't start downloading automatically from the following sites** 的排除列表里。

官方文档还给出手动豁免方式：点击链接时按住 **Options → General → Keys...** 里选定的键（默认 **Alt**），下载由浏览器自己处理；或者在链接上右键，选择 **Download with Mister Download Manager**，由你明确指定，这种方式不看文件类型和站点排除列表。扩展弹窗的 **Pause on** 可临时暂停当前站点，浏览器关闭后失效；**Never take downloads from** 则把站点加入排除。改变选项后官方称浏览器一分钟内收到调整，无需重启。

### 未先启动 MDM 时

官方 browser-integration 写明：点击下载时不需要先打开 MDM，助手会在它没运行时启动它。若助手未注册或 MDM 被卸载导致完全联系不上，官方称下载留在浏览器，扩展按钮显示红色 **!**。这时可以检查 **Options → General → Test browser integration...**，它用于确认浏览器能否连到 MDM；日志位置见“验证方法”。

### 便携版的边界

portable 文档明确说明：Windows 上浏览器通过注册表找到 MDM 的本地助手，而便携版不写注册表，因此便携版不能接管浏览器下载，需要改用 **Add URL**、剪贴板和拖放目标。若想要浏览器接管，应选安装版。`-x64.zip` 在官方 browser-integration 中另有手动注册助手的命令，位于解压目录：`misterdownloadmanager-nmhost.exe --register`（仅当前 Windows 账户，撤销用 `--unregister`），再从 zip 的 `extension` 文件夹手动加载扩展。

![MisterDownload Manager 从下载安装到浏览器接管与回退的流程示意](/images/misterdownloadmanager-rust-download-manager/flow.svg)

*图：按官方 v0.6.1 文档整理的主要路径；便携版走应用内下载入口，不包含浏览器接管。*

## 核心使用流程

### 直接添加一个下载

官方 [Tutorial: download a file](https://github.com/anefzaoui/misterdownloadmanager/blob/main/docs/guide-first-download.md) 的顺序如下，适用于从浏览器复制了下载地址、或没有安装扩展的情况：

1. 在浏览器中右键文件链接选择 **Copy link**。
2. 在 MDM 点击工具栏 **Add URL**，或按快捷键 **Ctrl+N**。官方称剪贴板中已有地址时地址栏会自动填好；若没有填入，手动粘贴到 **Address**。
3. 点击 **OK**。
4. **Download File Info** 窗口显示文件名、大小和保存位置。保存目录取决于文件类型，例如 ZIP 到 `Downloads\Compressed`、视频到 `Downloads\Video`。目录或类别可在这一步核对或修改。
5. 点击 **Start Download**。
6. 进度窗口显示当前速度、剩余时间以及每个连接在做什么。
7. 完成后出现 **Download complete**，可选择 **Open** 打开文件或 **Open folder** 查看所在文件夹。

下载完成后条目留在列表的 **Finished** 分类。官方教程提醒：选中条目按 **Delete** 时，只有勾选 **Also delete the file from disk** 才会同时删除磁盘上的文件。

如果粘贴的是视频网页地址，官方说明打开的是视频下载窗口，而非普通文件下载。

### 多连接分段下载

官方 [Connections and speed](https://github.com/anefzaoui/misterdownloadmanager/blob/main/docs/connections-and-speed.md) 说明 MDM 把文件分成若干部分，通过多个连接同时请求：

- **默认连接数 8。** 可在 **Options → Connection → Default max. conn. number** 设为 1 到 32；勾选 **Allow more than 32 connections** 后最高可到 128。官方同时提醒：只有服务器对单个连接限速且允许同一地址建立这么多连接时，增加连接数才有帮助，多数服务器允许的连接数远低于此。
- 下载开始时文件被切成与连接数相同的等份，每个连接只请求自己负责的范围。连接完成自己的部分后，会接管剩余最大部分的一半，以减少空闲。官方文档也写明 MDM 会识别只允许少量连接的服务器，并把学到的连接数记在 **Options → Connection → Exceptions** 的 **(auto)** 项下；也可以为站点手工设置连接数。
- 下载运行中，可在进度窗口的 **Speed Limiter** 标签页调整该下载的 **Number of connections**，官方称立即生效，不必重下。官方还说明可对单个下载或全部下载设置速度上限。
- 数据直接写入最终文件旁的 `<name>.mdm.part` 分片文件；全部完成后检查大小并重命名为最终文件，没有临时目录或末尾合并步骤。

官方 [Site rules](https://github.com/anefzaoui/misterdownloadmanager/blob/main/docs/connections-and-speed.md#site-rules) 还允许在 **Options → Connection → Site rules...** 为某个站点的下载统一设置 User-Agent、请求头、连接数、是否始终模拟浏览器连接、代理或直连。另在已停止下载的 **Properties → Connection...** 中，可为单次下载设置镜像（mirrors）：每行填写同一文件的一个完整 `https://` 或 `http://` 地址，官方说明镜像启用前会比对文件大小和开头、中间、结尾的若干字节，确认是同一文件才使用；失败的镜像会被放弃，不会导致整个下载失败。上述均为官方文档说明，本文没有实测某个站点或镜像的实际表现。

### 断线、崩溃与过期链接

官方 [Resume a broken download](https://github.com/anefzaoui/misterdownloadmanager/blob/main/docs/guide-resume-broken-download.md) 和 connections-and-speed 文档给出的处理顺序：

- **网络临时中断：** MDM 自行重试，进度窗口连接表显示 **Retrying** 和原因。若最终显示 **Error**，选中条目点击工具栏 **Resume**，或右键 **Resume Download**。官方称遇到 500、502、504、Cloudflare 520–524 或 530 等服务器暂时故障时，下载会等待重试，最长约 10 分钟，间隔最长约 30 秒，有新进度重新计时。
- **崩溃或重启后：** MDM 边下边保存各分片进度。重新打开后，未完成的下载在 **Unfinished** 分类下，选中并点击 **Resume**。
- **续传前校验同一文件：** 继续前 MDM 检查服务器上的文件是否仍是同一个（大小，以及服务器提供的 ETag、Last-Modified 等）。文件变了就停止并报 **the file changed on the server**；要取新文件，右键 **Redownload** 重新从头下载；官方说明已完成文件只在重下完成后才替换。
- **链接过期：** 旧地址失效时 MDM 先尝试自动续期；官方文档说明它可能重新检查原页面找新链接，或需要用扩展或剪贴板提供新地址。对无法自动找回的站点，右键 **Refresh download address**，按窗口提示从原页面重新触发下载，或把新链接粘贴进去；MDM 会确认指向同一文件。
- **服务器不支持分段续传：** 进度窗口的 **Resume capability** 显示 **No** 时，服务器不能按范围发送，MDM 使用单连接，中断后必须从头再来。官方建议这类服务器避免中断或设置过低的速度上限。

因此官方宣传的 “Resumes after a crash, a restart or a dropped connection” 是一项有条件的引擎功能，不表示任何服务器、任何链接都能续传。

### 队列与定时下载

官方 [Queues and the Scheduler](https://github.com/anefzaoui/misterdownloadmanager/blob/main/docs/queues-and-scheduler.md) 说明：

- 内置 **Main download queue** 和 **Synchronization queue** 两条队列，可在 Scheduler 或下载条目的右键菜单 **Create new queue** 新建队列。
- 把下载加入队列有三种入口：在 **Download File Info** 点 **Download Later** 再选队列；在列表选中下载后右键 **Add to queue**；或直接拖到左侧分类面板的 **Queues** 下。队列运行后按列表顺序启动下载，官方称默认同时四个；失败的下载移到队尾，30 秒后再试。
- 在工具栏点击 **Scheduler** 打开调度窗口，可设置 **Start download on Mister Download Manager startup**、在某个时间一次或按周几每天启动、设置 **Stop download at**、失败重试次数，以及完成后打开文件、退出 MDM 或让电脑睡眠、休眠、关机。
- **唤醒休眠电脑：** 需要启用 **Wake the computer to run this queue**，且电脑处于睡眠而非关机，调度时间时 MDM 仍在运行。Windows 只有在电源计划允许唤醒定时器时才会唤醒，若不允许，Scheduler 会说明并提供 **Change** 入口；Linux 上需要管理员先配置唤醒权限，否则该选项为灰色；macOS 的唤醒选项为灰色不可用。
- 对流量有限的网络，可在调度窗口的 **Download limits** 设置例如 N MBytes 每 H 小时内的下载上限，达到后 MDM 停止下载，新下载条目显示等待，周期结束后自行恢复；官方文档和 README 也把速度上限与统计列为官方功能。

这些功能的输入项来自官方文档，本文没有在 Windows 上运行队列、设定定时任务或验证唤醒/关机行为。

### 浏览器扩展与可选媒体功能

扩展装载后，官方 browser-integration 文档列出的常见入口包括：网页链接点击后由 MDM 打开 **Download File Info**；链接右键 **Download with Mister Download Manager**；工具栏按钮显示扩展是否连上 MDM，以及正在运行的下载数或暂停状态；扩展弹窗列出最近 60 个匹配的下载。此外还有视频上方的 **Download video** 按钮和页面内媒体列表。这些入口适用于整个本地集成，有一个前提是浏览器扩展已安装并与 MDM 连通。

README 的 “What it does” 还列出视频网页、播放列表、图库、BitTorrent 与磁力链接、Debrid 账户、链接抓取器、批量下载、RSS、主题等大量功能；其中视频下载依赖 yt-dlp（README 说明图库使用 gallery-dl），7z、RAR 需可选调用 7-Zip。它们不是把 MDM 当作普通下载管理器接替 IDM/Motrix 的必需项，本文未逐个核实各功能的操作细节，需要时应查看官方 [文档索引](https://github.com/anefzaoui/misterdownloadmanager/tree/main/docs) 中对应页面。

## 验证方法

以下检查来自官方帮助文档与站点说明，用来确认你机器上的 MDM 是否按官方描述工作；本文没有替你执行，也没有给出预期速度、成功率或耗时。

### 安装包与版本

- 下载后先比对 `SHA256SUMS.txt` 里的哈希与 `Get-FileHash` 结果；不一致就不运行。需要确认清单来源时按官方步骤做 GnuPG 验签。
- 启动后打开 **Help → About Mister Download Manager**，官方说明这里显示当前版本；再用 **Help → Check for updates** 核对是否有新版。

### 浏览器是否真正接管

- 安装完成后先打开 **Options → General**，确认 **Use advanced browser integration** 处于开启状态。
- 官方 browser-integration 说明可以运行 **Options → General → Test browser integration...**，该入口用来确认浏览器是否连到 MDM；扩展工具栏按钮弹窗也会显示连接状态，连不上时按钮为红色 **!**。
- 用同一站点的一次普通下载验证：浏览器点击 ZIP 等列表内的文件链接后，预期 MDM 的 **Download File Info** 出现；如果留在浏览器，检查文件类型、最小大小阈值、站点排除列表和扩展站点权限，扩展按钮也会提示是哪项条件导致。
- 官方说明 MDM 的每次决定会在日志留一行，日志位于 MDM 数据文件夹下的 `logs\mdm.log`（便携版对应其 `data` 文件夹）。这是排查问题的官方线索，不是性能数据。

### 连接、续传与文件完整性

- 下载时的进度窗口会显示实时速度、剩余时间和每个连接的份额；据此可确认下载确实走 MDM，而不是仍由浏览器处理。官方文档也说明进度窗口会列出连接及 **Resume capability**。
- 想检查续传，可用官方描述的观察点：断开网络后进度窗口连接表是否显示 **Retrying**，出现 **Error** 时点击 **Resume** 是否继续；重启 MDM 后未完成条目是否出现在 **Unfinished**，选中点击 **Resume** 是否从断点继续。服务器不支持分段时 **Resume capability** 显示 **No**，这种情况只单连接重下。
- 若站点提供校验值，完成后可右键下载条目，选择 **Verify checksum...** 对照站点的校验值。官方还提醒：链接失效后换新地址时，同一性校验可能发现不了只改动少数字节的另一个版本，因此有站点校验值时最好核对。本文没有测试过文件续传后的完整性。

## 限制、风险与未验证项

### 官方基准不是本文实测

官方 README 的 “Why switch from IDM?” 和 “The benchmark in detail” 报告了与 IDM 6.42 的对比：按 README 的说明，两者运行在同一台电脑、使用相同文件和默认设置，从该机的本地回环测试服务器下载，测试的是两个程序，不是真实互联网连接；基准说明还写明每个场景七次。README 顶部宣称 “Downloads faster than IDM”，公开对比表列出大文件（1 GB）等场景的耗时，例如首页图示为 1 秒对 5.5 秒。这些是项目方在其测试条件和版本下报告的结果。**本文既没有复现这些数字，也没有证明 MDM 在任何真实网络环境下比 IDM 更快，更没有任何与 Motrix 的实测对比。** 真实速度取决于服务器是否支持分段、限速与允许的连接数、网络状况、同时下载数和本机设置。

### 与 Motrix 的对照范围

本文在查阅的官方 README、Release 和帮助文档中没有发现对 Motrix 的点名对比。官方 README 与站点资料提到的可互操作性包括兼容 aria2 的 JSON-RPC（供 AriaNg 等工具把下载交给 MDM）、导入 IDM 的导出文件 `.ef2`，以及兼容部分 IDM 命令行开关。这些是官方写在 README 或功能说明里的项目目标与接口，不表示 Motrix 的每一项配置、任务或 Web 界面都能原样迁移；本文没有验证任何迁移步骤。把 MDM 作为 Motrix 的替代选项时，应按自己的功能需求逐项对照，而不是仅凭两者都能下载就认定可替换。

### 已由官方说明的当前缺口

- **代码签名与 SmartScreen：** 官方安全页和下载页称安装程序尚未代码签名，新版本可能出现 SmartScreen 提示；README 状态一节也把 code signing 列为 “Not yet”。README 另介绍 SignPath 提供的代码签名政策，本文未检查任何安装包的实际 Authenticode 签名，不把该政策当作已签名的证据。
- **翻译质量：** 官方状态说明界面翻译由机器完成，等待母语者校对；因此中文文案可能出现机器翻译措辞。
- **平台成熟度：** README 自述项目年轻，称下载引擎、主窗口和浏览器集成在 Windows 与 Linux 上已比较稳定，有些部分目前只做到够用；macOS 构建偏新、作者称尚未在真实 Mac 上测试；Windows 7 SP1 版本只在虚拟机中试过，未在真实 Windows 7 电脑上验证，且 README 提到需要 OpenGL 或软件渲染器及面向 Windows 7 的 yt-dlp。Linux 上 Orca 屏幕阅读器读不了 MDM 窗口，Flatpak 浏览器无法连接 MDM。Android 不在本文主线内。
- **浏览器接管不能覆盖所有下载：** 扩展需要读取站点的权限；官方文档说明若把扩展限制在部分站点，或私密窗口未放行扩展，这些下载留在浏览器。某些站点只允许浏览器访问、带人机验证或使用一次性链接，MDM 可能被拒绝，或它模拟浏览器方式的连接也失败。
- **无法续传的服务器：** 需要服务器支持范围请求。官方文档明确称不支持分段的服务器用单连接，中断要重来；部分站点要求额外请求头、Cookies 或代理，官方提供每站点规则和代理设置，但需要用户按站点调。
- **许可与再分发：** 仓库 API 标注 GPL-3.0，README 写 GNU GPL 第 3 版，或由使用者选择任何后续版本。若修改并再分发，应阅读仓库 `LICENSE` 并遵守相应条款。
- **渠道：** 官方下载页提醒只从其网站或 GitHub Releases 下载应用程序，Chrome Web Store 和 Firefox Add-ons 只放扩展；其他下载站、网盘或聊天群里的副本不在官方保证范围内，社区包由志愿者制作。

### 本次未测与无法确认之处

本次只运行了便携版并记录启动、内存和主界面；以下项目仍未执行，应视为待你在自己机器上验证：

- 下载安装版、扩展等其他文件并执行 GnuPG 验签；本次只下载了便携版 zip 并核对 SHA-256；
- 运行 `setup.exe`、处理 SmartScreen 或 Visual C++ 运行库提示，首次启动向导的实际显示；
- 在任何一款 Chrome、Edge、Brave、Firefox、Opera、Vivaldi 或其衍生浏览器上安装扩展、接管下载、在 MDM 未运行时自动拉起、失败时回退给浏览器；
- 多连接下载的实际加速、下载时的 CPU/内存/磁盘占用、安装后体积、在限连接服务器上的行为、断网和重启后的续传成功率、链接过期后刷新是否成功；
- 队列并发数、定时任务、唤醒睡眠电脑、关机、下载流量限额或速度上限的实际效果；
- 便携版打包的 `data` 目录是否如文档般工作、手动加载扩展或 `--unregister` 的效果、升级或降级旧版时的列表保留、卸载程序对保留或删除设置的询问。Windows、macOS、Linux、Android 均未实机运行；也未与 IDM 或 Motrix 在同机同网上测试。

仍有一点待确认：安装向导的浏览器集成选项只写了 Chrome、Edge、Brave、Firefox，而帮助页另称 Opera、Vivaldi、Helium 等也能使用同一商店扩展；本文也没有实测这些浏览器是否都在安装向导中完成助手注册。

## 卸载或回退

在决定替换原有下载管理器之前，可以先用安装版做一次验证；不合适再按下面顺序退回。

### 卸载 MDM

- **安装版：** 官方 Getting started 的 Uninstall 写明在 Windows **Settings → Apps** 中卸载 MDM。卸载程序会询问是否同时删除下载列表和设置；官方强调已下载到磁盘的文件不会被删除。是否保留列表取决于卸载时的选择，本文未实际运行卸载器确认它的界面文字。
- **手动注册过浏览器助手：** 如果曾对 `-x64.zip` 运行 `misterdownloadmanager-nmhost.exe --register`，官方文档说明以同一程序的 `--unregister` 撤销注册。
- **便携版：** 官方 portable 文档说明列表和设置都在其 `data` 文件夹。退出 MDM 后删除整个便携目录即可；官方 Getting started 说明关闭主窗口不退出 MDM，而是隐藏到通知区域，要彻底退出用 **Tasks → Exit**。删除前确认已退出，以免仍有下载或写入。
- **浏览器扩展：** 卸载 MDM 后，如果扩展仍在，官方说明按钮会显示连不上 MDM，下载会留在浏览器。不再需要时可在浏览器的扩展管理页移除扩展。
- **清理范围：** 卸载时选择删除下载列表和设置会清掉 MDM 的配置；如果不选择删除，这些数据会保留以便再次使用。除官方明确说明已下载文件不被删除外，日志、缓存或临时文件的具体清理范围本文没有实测。

### 选择继续用旧方法或退回旧版

- 如果只是不想让 MDM 接管浏览器，优先在 MDM 的选项里关闭浏览器接管，或在扩展里取消接管，而不必立刻卸载；原下载管理器的恢复按其自身设置操作。具体如何恢复切换前浏览器的下载设置，MDM 官方文档未给出步骤，本文也未测试。
- 从旧版升级时，官方 Getting started 称更新后列表和设置保持不变，更新方式是 **Help → Check for updates → Update now**、运行新版安装程序或 `winget upgrade AhmedNefzaoui.MisterDownloadManager`。这些是官方说明，未经本次实测。
- 退回旧版本方面，官方 Getting started 未提供一键降级流程；v0.6.1 的 Release notes 提到曾存在回到旧版时丢失下载列表的问题并称该版本已修复。保守做法是升级前按 README 提到的官方入口导出设置并备份下载列表，保留旧安装包或便携压缩包，再按官方安装步骤重新安装旧版；跨版本降级是否总能无冲突，本文无法确认，也未实测。

## 结论

Mister Download Manager 想解决的是提供一个不收费、开源、以纯 Rust 从零编写的下载管理器，覆盖分段多连接、续传、队列和浏览器接管等常见桌面下载流程。官方以 IDM 为对照，也提供与 aria2 RPC、IDM 部分导出和命令开关的兼容入口。是否需要用它替换 IDM 或 Motrix，按下面几种情况判断：如果要浏览器自动接管，选安装版并添加扩展，同时留意未签名安装包的 SmartScreen 提示；如果只需要独立程序或便携使用，选便携版或 zip 包，并接受便携版不能接管浏览器。若最在意速度与稳定性，应以自己机器和真实站点的验证结果为准；在验证前，不要把官方对比表当成比 IDM 更快的保证。

本文能确认的是 v0.6.1 发布事实、文件名与哈希、许可、官方操作路径与已知限制；不能确认的是你的 Windows 机器上安装、浏览器接管、多连接速度、续传、定时与卸载的实际结果。