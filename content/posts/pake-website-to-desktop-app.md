---
title: "把常用网页变成独立桌面窗口：Pake V3.23.0 的安装包、CLI 打包与系统 WebView 限制"
date: 2026-12-25T15:00:00+08:00
summary: "Pake 是用 Rust/Tauri 和系统 WebView 把网页打包成独立桌面窗口的开源 CLI。本文按 V3.23.0 官方文档与 Release API 整理：下载预打包安装包或自行打包、首次运行、托盘与快捷键、安装包体积和兼容限制，以及回退方法；未在 Windows 本机完成实机验证。"
tags: ["Pake", "Rust", "Tauri", "桌面应用", "Windows"]
cover: "/images/pake-website-to-desktop-app/cover.svg"
---

读完本文，可以判断自己该直接下载 Pake 官方预打包的 Windows 安装包，还是用 `pake-cli` 把不在列表里的网站打成独立窗口；也能按官方文档核对安装文件、完成首次运行，找到窗口、托盘和快捷键选项，并在遇到站点不兼容时知道怎样退回浏览器或旧版。

**版本与日期口径：** 截至 2026-12-26，[tw93/Pake](https://github.com/tw93/Pake) 的最新正式版是 **V3.23.0**（Release 标题 `V3.23.0 Trim`，`published_at` 为 `2026-12-20T00:05:58Z`，即北京时间 2026-12-20 08:05:58）。本文依据该版本的官方 README、CLI Usage Guide、FAQ、advanced-usage 文档、GitHub Release API 与仓库元数据整理。**本文基于官方资料整理，未在 Windows 本机完成实机验证**，文中没有本文实测的速度、内存或体验数据。

## 项目目的与适用场景

Pake 是一个用 Rust 和 Tauri 构建的开源命令行工具，目标写在仓库简介和 README 里：一条命令把任意网站变成轻量桌面应用，支持 macOS、Windows 和 Linux。它不为每个应用打包一份 Chromium，而是在运行时使用系统 WebView 显示网页，所以项目把「轻量」和「快」列为目标。项目以 GPL-3.0 发布，仓库的许可证元数据为 `GPL-3.0`，`package.json` 的 `license` 字段写的是 `GPL-3.0-or-later`。

适用场景很具体：把一个常用网站放进独立的桌面窗口，不想为此自己开发桌面外壳，也接受应用依赖系统 WebView。想达到这个目的，站点要在官方预打包名单里，或者你愿意准备 Node.js、Rust 和对应平台的构建工具用 CLI 自己打包；同时，站点在该系统 WebView 中的登录和核心功能要能正常使用。如果网站拒绝内嵌 WebView 登录，或者需要 WebView 不提供的特定权限，就应先看后面的「限制、风险与未验证项」一节。

需要分清两个产品：README 开头明确，这个 GitHub 仓库是免费开源的 Pake CLI，`pnpm install -g pake-cli` 只安装 CLI；[pake.run](https://pake.run/) 上的 Pake 桌面应用是单独下载的产品，README 称其功能更多、更易用，V3.23.0 更新日志称它可以用图形界面从现成应用或任意 URL 创建应用，不需要安装 Node.js 或 Rust，并提供广告拦截和应用更新。本文只整理仓库里的 CLI 和官方 Release 资产，不评测桌面应用。

## 下载与校验

拿到一个独立窗口应用有两条路线：站点已有官方预打包资产时直接下载安装包；没有时，用 `pake-cli` 在本地打包。两条路线都先要确认拿到的是对应平台、对应架构的文件。

![Pake 的两条获取路线：下载官方预打包安装包，或用 CLI 在本地打包](/images/pake-website-to-desktop-app/flow.svg)

*图注：站点在官方预打包列表中时直接下载安装包；其他站点要准备 Node.js、Rust 和对应构建环境，再用 pake-cli 打包。*

### 下载官方预打包安装包

截至上述日期，官方 Release 页的最新正式版是 [V3.23.0 · Trim](https://github.com/tw93/Pake/releases/tag/V3.23.0)。Release API 返回 75 个资产，对应 15 个应用，每个应用有 5 种格式。应用名单是：ChatGPT、DeepSeek、Excalidraw、Flomo、Gemini、Grok、LiZhi、Notion、ProgramMusic、Qwerty、Twitter、WeRead、XiaoHongShu、YouTube、YouTubeMusic。

| 平台与架构 | V3.23.0 资产文件名格式 | 资产数量 | Release API 列出的下载大小 |
| --- | --- | ---: | --- |
| Windows x64 | `<AppName>_x64.msi` | 15 | 3.67–4.00 MiB |
| Windows ARM64 | `<AppName>_arm64.msi` | 15 | 3.54–3.87 MiB |
| macOS | `<AppName>.dmg` | 15 | 10.01–14.41 MiB |
| Linux x64（Debian 系） | `<AppName>_x86_64.deb` | 15 | 4.91–5.88 MiB |
| Linux x64（便携） | `<AppName>_x86_64.AppImage` | 15 | 79.74–80.43 MiB |

上表是本文从官方 Release API 的 `assets[].size`（字节）换算成 MiB（1 MiB = 1,048,576 字节）得到的**下载文件大小**，不是安装后的磁盘占用，也不是运行时内存。以 Windows 为例，先看处理器架构，再选 x64 或 arm64 的 MSI：`ChatGPT_x64.msi` 是 3,993,600 字节（约 3.81 MiB），`ChatGPT_arm64.msi` 是 3,858,432 字节（约 3.68 MiB）。

README 的官方说法是安装包通常小于 10 MB，约为 Electron 包的近二十分之一；FAQ 补充这个数字指安装包在磁盘上的大小，不是运行时内存。按 V3.23.0 API 列出的实际字节数，Windows 两种 MSI 都小于 5 MiB，`.deb` 也都小于 10 MiB，但 `.dmg` 全部超过 10 MiB，`.AppImage` 约 80 MiB。因此「通常小于 10 MB」不能当成所有平台、所有格式的统一上限。至于「接近 20 倍」的对比，是官方对整体定位的说法，本文没有制作 Electron 包做对照。

### 核对下载文件

官方 Release API 为每个资产提供了 `digest` 字段，格式是 `sha256:` 加 64 位十六进制。例如 `ChatGPT_x64.msi` 在 V3.23.0 的官方摘要为：

```text
sha256:24595f381ea264fdff105c1b9e0ac12b7e1ff3ed921b3c5f052dccdab42f7bb5
```

下载后可在 Windows PowerShell 中用系统自带的 `Get-FileHash` 对照：

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\ChatGPT_x64.msi
```

如果本机装了 GitHub CLI，也可以直接读官方 API 的同一字段：

```powershell
gh api repos/tw93/Pake/releases/tags/V3.23.0 --jq '.assets[] | select(.name == "ChatGPT_x64.msi") | .digest'
```

把 `Get-FileHash` 输出的 64 位十六进制，与 `digest` 中 `sha256:` 后面的值逐位比较，不区分大小写。校验其他资产时换文件名即可。摘要一致只说明文件与官方 API 记录相符，不代表已在你的机器上验证过功能。若不一致，不要运行，重新从官方 Release 下载。上面的命令是通用校验方法，本文未在 Windows 上实际下载该文件并计算哈希。

### 用 CLI 打包任意网页

如果网站不在 15 个预打包名单里，就要用 `pake-cli` 在本地打包。CLI 接受 `http(s)` URL、本地 HTML 文件，或根目录含 `index.html` 的静态目录（例如 `pake ./dist --name MyTool`）。官方还列出了 [GitHub Actions 在线构建](https://github.com/tw93/Pake/blob/main/docs/github-actions-usage.md) 和 Docker 用法，本文不展开未实测的这两条路线。

官方推荐用 pnpm 全局安装，npm 是替代方案；遇到全局安装权限问题时，也可用 `npx pake-cli` 免安装运行。典型命令如下：

```bash
pnpm install -g pake-cli
pake https://github.com --name "GitHub"
```

`--name` 不给时会提示输入名称；`--icon` 不给时会尝试自动抓取网站图标并转成平台格式。打包产物默认放在当前工作目录。CLI Usage Guide 说明第一次构建要初始化环境、耗时较长，后续构建较快；FAQ 给出的 Windows 首次安装预期为 10–15 分钟，后续因依赖已缓存而更快。这些是官方预期，本文没有计时。

| 前置项 | 官方要求或说明 |
| --- | --- |
| Node.js | ≥22.12.0（CLI 文档与 `package.json` 的 `engines` 一致） |
| Rust | ≥1.85.0。缺失时 CLI 会询问是否安装；非交互运行或 `--json` 运行会以 `ENV_MISSING` 失败 |
| Windows 默认工具链 `msvc` | 需要 Visual Studio Build Tools，并安装「使用 C++ 的桌面开发」工作负载。advanced-usage 文档还列出 Windows 10 SDK（10.0.19041.0）与 Visual Studio Build Tools 2022（≥17.2）；构建 ARM64 还需勾选 MSVC v143 ARM64 生成工具 |
| Windows 备选工具链 `--windows-toolchain gnu` | 使用 MinGW/MSYS2，要求 `PATH` 中有 `gcc`、`ld`、`dlltool`。只支持 x64。生成的 exe 运行时加载 `WebView2Loader.dll`；官方称 MSI 已包含该 DLL，`--keep-binary` 会把 DLL 复制到 `AppName.exe` 旁，两者必须放在一起 |
| macOS / Linux 辅助命令 | CLI 文档列出 `curl`、`wget`、`file`、`tar`，用于依赖管理 |

Windows 上不指定架构时 CLI 会自动检测，也可用 `--targets x64` 或 `--targets arm64` 显式指定。默认的 `msvc` 工具链需要 MSVC 生成工具，第一次构建慢的原因之一是原生模块编译和依赖下载；`gnu` 是为没有 Visual Studio Build Tools 但已有 GNU 工具链的机器准备的替代路径，只适用于 x64。

## 安装与首次运行

下载到现成 MSI，或用 CLI 打出安装包后，Windows 用户的下一步都是把它装上并启动。

### 安装 MSI 并启动

在官方 Release 下载与系统架构匹配的 `.msi`，在 Windows 中运行它，按 Windows Installer 的提示完成安装，然后启动刚装好的应用。自己用 CLI 构建的 MSI 也一样处理，只是文件在当前工作目录。官方 Pake 文档没有展示 Windows 安装向导的页面、默认安装目录或开始菜单快捷方式名称，本文也未在 Windows 上实际点过安装流程，因此这里不写具体界面和路径。

### 首次启动后的页面与登录

首次启动后，应用在一个独立窗口中打开打包时指定的网站，窗口初始大小默认是宽 1200 px、高 780 px，除非该安装包使用了别的 `--width` 或 `--height`。远程网站仍要联网才能显示内容。

登录状态与网站数据保存在应用自己的会话里。按 CLI Usage Guide：

- 默认不是隐私模式，WebView 会保留 cookies、本地存储和浏览历史。Windows 上默认 User-Agent 是 Chrome 字符串，macOS 和 Linux 是 Safari 字符串；可用 `--user-agent` 自定义，FAQ 把自定义 UA 列为网站功能异常时的排查手段。
- Web 应用默认记住主窗口最后访问的完整 URL，关闭或退出后再启动会尝试恢复；打包时的 URL 是主地址，没有保存的 URL 时使用它。`--incognito` 应用与本地 HTML 应用不保存也不恢复 URL。
- 想让每次启动都从打包的 URL 开始，同时保留 cookies、本地存储和登录状态，可用 `--no-restore-last-url`。加 `--incognito` 则以隐私模式运行，不保存 cookies、本地存储或浏览历史。
- `--password-autosave` 默认关闭。在 Windows 开启后，会启用 WebView2 原生的密码保存提示，密码存放在该应用自己的 WebView2 配置文件（profile）里，不与 Chrome 或 Edge 共享；该选项在 macOS 和 Linux 被忽略，在 `--incognito` 下被禁用。
- V3.23.0 新增应用内「前往网址…」：Windows 和 Linux 按 `Ctrl+Shift+L`，可把邮件里的登录链接或 `http(s)://` 地址粘贴到当前应用的 Cookie 会话中打开，不必为了做这件事先开 `--debug` 开发者工具。

## 核心使用流程

窗口装好之后，日常操作分三类：窗口内的导航快捷键、托盘与关闭行为，以及用 CLI 打包时预先设定的窗口和页面选项。后两类要特别注意：`--` 开头的选项是**打包时的构建参数**，不是预打包应用里的运行时设置。下载现成安装包后，安装包在打包时没有开启的功能不会凭命令开关出现；想换初始尺寸、启用托盘或注入样式，需要自己用 CLI 重新打包。

### 窗口内快捷键

下表是 README 列出的 Windows 和 Linux 快捷键。macOS 使用对应的 Cmd 组合，完整对照见 README。

| 快捷键（Windows/Linux） | 作用 |
| --- | --- |
| `Ctrl + [` | 返回上一页 |
| `Ctrl + ]` | 前往下一页 |
| `Ctrl + ↑` | 自动滚动到页面顶部 |
| `Ctrl + ↓` | 自动滚动到页面底部 |
| `Ctrl + R` | 刷新页面 |
| `Ctrl + W` | 隐藏窗口，不退出应用 |
| `Ctrl + -` | 缩小页面 |
| `Ctrl + =` | 放大页面 |
| `Ctrl + 0` | 重置缩放 |
| `Ctrl + L` | 复制当前页面 URL |
| `Ctrl + Shift + V` | 粘贴并匹配样式 |
| `Ctrl + Shift + H` | 回到主页 |
| `Ctrl + Shift + I` | 切换开发者工具（仅调试时可用，需以 `--debug` 打包） |
| `Ctrl + Shift + Del` | 清除缓存并重启 |
| `F11` | 切换原生窗口全屏 |
| `Ctrl + Shift + L` | 打开应用内「前往网址…」（V3.23.0 更新日志，用于粘贴 `http(s)` 地址） |

这些键解决的是在独立窗口内完成前进后退、刷新、缩放、复制地址和全屏等常见动作；需要页面内查找时，还要在打包时开启 `--enable-find`，之后才可用 `Ctrl/Cmd+F`、`Ctrl/Cmd+G` 和 `Ctrl/Cmd+Shift+G`。

### 托盘与关闭行为

托盘默认不显示。以下行为需要在用 CLI 打包时加选项；现成的预打包应用是否开启，取决于它构建时的参数，Release 资产列表本身不标注这些开关，本文也没有逐个安装确认。

- `--show-system-tray`：启用系统托盘。
- `--start-to-tray`：启动后最小化到托盘，不先显示窗口。官方要求它必须和 `--show-system-tray` 同时使用，否则被忽略。托盘菜单用 Show 和 Hide 显示或隐藏窗口；在 Windows 上左键单击托盘图标也会显示或隐藏窗口。官方示例：`pake https://github.com --name GitHub --show-system-tray --start-to-tray`。
- `--system-tray-icon <path>`：自定义托盘图标，仅在启用托盘时生效。图标须是 `.ico` 或 `.png`，建议尺寸 32×32 到 256×256 像素。
- `--hide-on-close`：控制点击窗口关闭按钮时是隐藏窗口还是关闭应用。默认值因平台而异：macOS 为 `true`（隐藏），Windows 和 Linux 为 `false`（关闭应用）。可写 `--hide-on-close true` 或 `--hide-on-close false`。

区分两个动作：`Ctrl + W` 的官方定义是隐藏窗口而不退出；点关闭按钮是否退出则看 `--hide-on-close`，Windows 默认退出。若想让窗口在点关闭后仍可从托盘唤起，要在打包时显式设 `--hide-on-close true` 并启用托盘。官方文档只写到托盘菜单有 Show、Hide，没有列出如何从托盘彻底退出；本文也未运行确认其他托盘菜单项。

### 打包时定制窗口与页面

下表是 CLI Usage Guide 中与窗口、外观和页面定制直接相关的常用选项，均为构建参数。更多选项以官方 [CLI Usage Guide](https://github.com/tw93/Pake/blob/main/docs/cli-usage.md)、`pake --help` 和 [pake.schema.json](https://github.com/tw93/Pake/blob/main/schema/pake.schema.json) 为准。

| 想调整什么 | 选项 | 官方说明与默认值 |
| --- | --- | --- |
| 初始窗口大小 | `--width`、`--height` | 默认宽 1200 px、高 780 px |
| 最小窗口大小 | `--min-width`、`--min-height` | 限制窗口可缩到的最小尺寸 |
| 初始缩放 | `--zoom` | 50–200 的整数，默认 100（即 100%）；之后仍可用 `Cmd/Ctrl` 加 `+`、`-`、`0` 调整 |
| 启动时全屏或最大化 | `--fullscreen`、`--maximize` | 默认均为 `false` |
| 窗口置顶 | `--always-on-top` | 默认 `false` |
| 隐藏原生标题栏和窗口按钮 | `--hide-window-decorations` | 仅 Windows/Linux，默认 `false`。去掉原生装饰后会在窗口顶部加可拖动区域用于移动窗口；`F11` 切换原生全屏；在 macOS 被忽略 |
| macOS 沉浸式标题栏 | `--hide-title-bar` | 仅 macOS，默认 `false`；Windows/Linux 用 `--hide-window-decorations` |
| 标题栏文字 | `--title` | 设置窗口标题文字；Windows/Linux 未指定时回退为应用名，macOS 未指定时不显示标题 |
| 唤起应用的快捷键 | `--activation-shortcut` | 默认为空、不生效。写法是修饰键加一个键，用 `+` 连接，如 `CmdOrControl+Shift+P`；修饰键可为 `CmdOrControl`、`Cmd`/`Super`、`Ctrl`、`Alt`/`Option`、`Shift`，键可为字母、数字、`F1`–`F24` 或 `Space`、`Enter`、`Escape`、`Up` 等名称 |
| 同时运行多份或多开窗口 | `--multi-instance`、`--multi-window` | 默认均为 `false`。`--multi-instance` 允许启动多个应用进程；`--multi-window` 保持一个进程但可开多个窗口，应用已运行时再次启动会开新窗口而不是只聚焦已有窗口 |
| 应用图标 | `--icon <path>` | 可省略，省略时自动抓取网站图标；macOS 用 `.icns`，Windows 用 `.ico`，Linux 用 `.png`。可传本地或远程文件，自动转换，但 FAQ 认为直接提供对应格式更可靠 |
| 强制深色 | `--dark-mode` | 默认 `false`，支持 macOS、Windows、Linux。Linux 经 WebKitGTK 实现，还取决于 WebKitGTK 构建与站点是否实现 `prefers-color-scheme: dark` |
| 注入样式或脚本 | `--inject` | 把本地绝对或相对路径的 CSS/JS 注入目标页面，可逗号分隔，也可重复写 `--inject`；CLI 文档举例可用来做广告拦截脚本或整理页面样式 |
| 页面内查找 | `--enable-find` | 默认 `false`。开启后 `Cmd/Ctrl+F` 打开查找，`Cmd/Ctrl+G` 跳下一个匹配，`Cmd/Ctrl+Shift+G` 跳上一个 |
| 用配置文件或在脚本里构建 | `--config app.json`、`--json` | `--config` 从 JSON 读选项，字段是 camelCase 形式的选项名加 `url`，显式 CLI 参数优先于配置；`--json` 让标准输出只返回一个 JSON 结果，适合脚本和自动化 |

定制窗口时还要看平台差异。想隐藏标题栏，Windows 和 Linux 对应 `--hide-window-decorations`，macOS 对应 `--hide-title-bar`；带空格的名称在 Windows 和 macOS 保留原空格与大小写，Linux 会转为小写并用连字符连接。`--safe-domain` 和 `--internal-url-regex` 则用于控制哪些站内链接留在应用窗口中，见下一节的登录与链接限制。

## 验证方法

下面是可以拿到安装包或完成打包后按官方文档逐项验收的检查方法。**本文没有在 Windows 本机执行这些检查**，因此不给出通过率、耗时或最终占用数据。

### 核对 CLI 打包结果

文件完整性按上一节用 `Get-FileHash` 对照官方 `digest`。用 CLI 构建时，可在命令末尾加 `--json`，此时日志写到标准错误，标准输出只包含一个 JSON 对象：成功时为 `ok: true`，带 `name`、`platform`、`arch`、`outputs`（每项有 `path`、`sizeBytes`、`format`）、`warnings` 和 `error: null`；失败时为 `ok: false`，`error` 给出错误码和提示。

官方文档给出的退出码是：`0` 成功，`2` 输入无效，`3` 构建失败，`4` 缺少环境或依赖设置失败（例如 Rust 未安装、包安装失败），`1` 未预期错误。Linux 多目标构建时，可能出现 `ok: true` 但实际输出少于请求的格式，失败的目标记在 `warnings` 里；因此要对照 `outputs[].format` 是否覆盖了所需格式，而不是只看退出码。

### 启动后按功能核对

1. **页面和窗口**：应用启动后是否显示目标网站，窗口宽高、标题、图标是否符合打包选项（例如自定义 `--width`、`--title`、`--icon`）。
2. **导航与缩放**：按上表试 `Ctrl+R` 是否刷新、`Ctrl+-`/`Ctrl+=`/`Ctrl+0` 是否缩放、`Ctrl+Shift+H` 是否回主页；`Ctrl+L` 后可粘贴查看复制到的是否为当前页面 URL；V3.23.0 按 `Ctrl+Shift+L` 可粘贴登录链接在应用内打开。
3. **托盘与关闭**：若打包时加了托盘选项，确认托盘图标出现，托盘菜单 Show/Hide 和 Windows 上左键单击图标能否切换窗口；若加了 `--start-to-tray`，首次启动应直接到托盘，而不是先弹出主窗口；点关闭按钮的行为是否符合 `--hide-on-close` 的设置，`Ctrl+W` 是否只隐藏窗口。若加了 `--enable-find`，按 `Ctrl+F` 是否能打开页面内查找。
4. **窗口定制**：若加了 `--hide-window-decorations`，确认顶部有可拖动区域且 `F11` 能切换原生全屏；若加了 `--activation-shortcut`，确认按该组合能唤起应用。
5. **你真正要用的站点功能**：打开常用账号，实际走一遍登录、上传下载、支付、弹窗授权等关键操作。窗口能打开不等于这些功能都能用，兼容性取决于站点和所用系统 WebView。若用到托盘、注入或自动登录等效果不太符合预期，先检查打包时是否真的带了对应选项。

要判断「轻量」是否对自己的使用成立，可以在安装后自行查看目标应用相关进程的磁盘占用、常驻内存、CPU 和启动耗时；本文没有这些数字，也不能用安装包大小代替运行时占用。

## 限制、风险与未验证项

### 轻量指安装包，不是运行时内存

README 的「Lightweight」「Fast」是项目目标与定位：安装包通常小于 10 MB，基于 Rust Tauri、使用系统 WebView 而不是自带 Chromium，并列出快捷键、沉浸式窗口、拖放、样式定制和去广告等作为特性。这些是官方定位与功能说明；本文只核实了 V3.23.0 Release API 的文件大小，没有在目标 Windows 机器上测启动速度、内存或 CPU。

FAQ 专门回答了「为什么应用内存占用比预期高」：应用会拉起 Linux 的 `WebKitWebProcess` 或 macOS 的 `WebContent` 进程，可能占用几百 MB 内存；这部分由系统 WebView 引擎和加载的网页决定，不归 Pake 管，重量级单页应用（如 Gemini、Slack、ChatGPT）在同类 WebKitGTK 浏览器中打开也会占用相近内存，Pake 只比 WebView 多出很少一部分，没有能显著降低它的 Pake 设置。这段官方解释点名的进程是 Linux 与 macOS，**没有给出 Windows 的运行时内存数值**；本文也没有测 Windows 内存，所以不能把小安装包理解为运行时内存低，也不能把 FAQ 里的英文进程名直接套到 Windows。

Windows 上，官方 CLI 文档多次提到 `WebView2 profile` 与 `WebView2Loader.dll`：前者保存应用独立的密码等数据，后者在 `gnu` 工具链构建时于运行时加载，`msvc` 默认静态链接。它们与 README 所说的系统 WebView 路线一致，但官方 Pake 文档没有明确列出 Windows 版本门槛、WebView2 Runtime 缺失时的自动安装步骤或最低 WebView2 版本，本文也没有在实机确认这些边界。

### 登录、弹窗与外链限制

- **内嵌 WebView 可能被认证服务拒绝。** FAQ 说明，部分认证提供方尤其是 Google 可能不允许在内嵌 WebView 中登录，即使开启 `--new-window` 或 `--multi-window` 也未必能解决。这是提供方的策略，不是包装过程出错；官方建议改用普通浏览器、浏览器安装的应用或原生客户端。
- **弹窗与其他窗口。** `--new-window` 允许网站打开新窗口，例如认证弹窗、额外标签页；不开时，要求新窗口的链接或 `window.open` 会在当前窗口打开。FAQ 称带独立尺寸的登录弹窗在 macOS 和 Windows 会作为单独窗口打开，完成后自行关闭并把结果交回原页面；Linux 上所有登录弹窗目前都继续留在当前窗口。`--multi-window` 对弹出式认证有帮助，但不能绕开提供方策略。
- **邮件里的登录链接回到浏览器时。** 官方排查建议是复制该链接，回到 Pake 应用按 `Ctrl+Shift+L`，在应用自己的 Cookie 会话里打开；若企业单点登录（SSO）在另一个自定义域名上跳出到浏览器，可用 `--safe-domain` 或 `--internal-url-regex`。`--safe-domain` 只匹配 URL 的主机名（含子域名），会把名单编译为 `internal_url_regex`，且**替换**默认将自己的域名留在应用内的规则，所以要把主站域名也写进去；如同时给了 `--internal-url-regex`，显式正则优先。`--force-internal-navigation` 则把所有点击到的链接都留在 Pake 窗口里，不交给外部浏览器。这些行为来自 CLI 文档，本文未在具体 SSO 站点实测。
- **Cloudflare 等防机器人验证可能循环。** FAQ 说系统 WebView，尤其 Linux 的 WebKitGTK，常被这类挑战标记为非标准浏览器环境，自定义 `--user-agent` 也未必解决，Pake 侧没有可靠绕过方法；遇到时应改用普通浏览器或原生客户端。
- **微信。** FAQ 说微信不允许非官方客户端登录，可能限制账号，例如新设备上扫码登录约两周不可用；Pake 已不再提供微信应用，并建议直接使用官方微信桌面客户端，不要把 `wx.qq.com` 打包使用。

### 许可与分发

仓库主体许可证是 GPL-3.0。另有一个 [Pake Output Exception](https://github.com/tw93/Pake/blob/main/LICENSE-EXCEPTION)：当你使用 Pake 或标准 Pake 构建流程产生的版本来生成目标应用（Pake Output）时，被并入该产物的 Pake 部分本身不会导致整个产物受 GPLv3 约束，你可以按自己选择的条款分发，包括专有条款。这项许可不适用于 Pake 本身，也不适用于对 Pake 源码的修改版本；分发 Pake 或超出标准构建流程修改其源码的衍生品仍受 GPLv3 约束。README 还说，如果把 Pake 分支化成自己的产品，请为避免混淆另取名称并注明 Pake 为来源。以上是官方许可文档的要点，不构成法律意见。

### 本文未实测的项目

- 未在 Windows 下载、安装或启动任何 V3.23.0 资产；MSI 安装向导页面、默认安装目录、开始菜单或快捷方式名称、卸载残留均未验证。
- 未执行 `pnpm install -g pake-cli`、`npm install -g pake-cli` 或任何 `pake` 打包命令；Node/Rust 缺失时的自动安装提示、MSVC 与 GNU 工具链构建、首次构建耗时、实际产物文件名与大小、安装包是否签名均未验证。
- 未测量安装后的磁盘占用、常驻内存、CPU、启动时间、页面渲染速度、成功率或稳定性；文中只有官方定位、官方 FAQ 对运行时内存的说明，以及 Release API 的文件字节数。
- 未验证 Windows 上 WebView2 的版本要求、缺失时的表现，以及具体站点的登录、支付、上传下载、摄像头/麦克风授权、视频播放等兼容性；FAQ 中的站点例子只是官方列出的已知限制，不代表其余站点都能正常工作。
- 未验证 macOS、Linux 和 ARM64 平台，也未运行 [pake.run](https://pake.run/) 桌面应用、GitHub Actions 在线构建或 Docker 打包。

## 卸载或回退

以下只给出回退方向和官方文档能确认的边界。Pake 官方文档没有提供 Windows 卸载指南或版本降级步骤，本文也没有在 Windows 上执行过卸载或回退。

### 卸载安装在 Windows 的应用

通过 MSI 安装的应用可按 Windows 常规方式卸载：打开「设置 → 应用 → 已安装的应用」，找到本次安装的 Pake 应用并选择卸载；传统入口是控制面板的「程序和功能」。实际显示的条目名称、是否需要管理员确认、是否要求先关闭应用，本文没有实机确认。

卸载是否清除该应用自己的 WebView2 配置、缓存和登录状态，官方文档没有说明。CLI 文档只说明 `--password-autosave` 保存的密码位于打包应用自己的 WebView2 profile，且不与 Chrome 或 Edge 共享，不能据此推断卸载一定删除它。官方也没有列出用户数据目录或清理命令，本文不提供猜测的路径。需要干净回退时，可先在站点内退出登录或处理需要带走的数据，卸载后检查残留；具体位置以实际安装与系统工具为准。

### 回退到旧版本

官方 GitHub Releases 保留历史版本。截至 2026-12-26，Release API 能查到当前之前的正式版包括 V3.22.0（2026-12-07 发布）、V3.21.0（2026-11-23 发布）、V3.20.0（2026-11-21 发布）。如果要回退预打包应用，可在 [Releases](https://github.com/tw93/Pake/releases) 找到此前可用版本的对应平台、架构资产，保留当时能用的旧安装包。官方没有说明 Windows Installer 是否支持不卸载直接降级覆盖，还是必须先卸载再装旧版，本文未验证；升级前保留旧安装包，遇到问题时按实际安装器允许的方式处理。

CLI 方面，当前仓库 `package.json` 的版本是 `3.23.0`。官方文档没有提供 `pake-cli` 的版本回退命令或锁定旧版步骤；如果新版本构建异常，至少保留旧版 CLI 生成的安装包、构建命令或 `app.json` 配置，以及出错时 `--json` 给出的错误码和消息。通过包管理器安装指定旧版本属于包管理器的通用操作，本文没有执行，也不能保证旧版在当前的 Node.js/Rust 环境下可以重新构建。

### 站点在独立窗口里无法使用时

这类情况通常不需要卸载：官方 FAQ 建议，遇到内嵌 WebView 被认证服务拒绝或被防机器人验证拦下的网站，改用普通浏览器、浏览器安装的应用或原生桌面客户端；微信使用官方桌面客户端。这是官方给出的主要回退路径，本文没有实测各站点的可用性。

## 结论

Pake V3.23.0 想解决的是：把网页放进独立桌面窗口，同时不随每个应用打包整套 Chromium。若目标网站已在 15 个官方预打包名单中，直接下载对应架构的 MSI、核对 SHA-256、安装并验收登录与核心功能，是步骤最少的一条路；若不在名单内，且愿意准备 Node.js ≥22.12.0、Rust ≥1.85.0 和 Windows 构建工具，则可用 `pake-cli` 自行打包，并用 `--width`、`--show-system-tray`、`--activation-shortcut`、`--inject` 等构建选项调整窗口和页面。

「轻量」目前有官方定位和 Release 资产数据支撑的部分是安装包大小：例如 V3.23.0 的 Windows x64 MSI 为 3.67–4.00 MiB。运行时仍由系统 WebView 渲染网页，FAQ 说明内存主要由 WebView 和页面决定，且未给出 Windows 数值；认证服务、防机器人验证等也不受 Pake 控制。本文基于官方资料整理，未在 Windows 本机完成实机验证；打包流程在本机的可行性、安装后的实际资源占用和具体站点兼容边界，仍要以目标 Windows 机器上的实际验证为准。
