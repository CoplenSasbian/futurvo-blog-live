---
title: "把常用网页变成独立桌面窗口：Pake 的安装包、CLI 打包与系统 WebView 限制"
date: 2026-12-25T15:00:00+08:00
summary: "Pake 是用 Rust/Tauri 和系统 WebView 把网页打包成独立桌面窗口的开源工具。本文整理 V3.23.0 的预打包安装包与 CLI 自行打包、首次运行、快捷键和兼容限制；本次未实机验证。"
tags: ["Pake", "Rust", "Tauri", "桌面应用", "Windows"]
cover: "/images/pake-website-to-desktop-app/cover.svg"
---

Pake 是一个用 Rust 和 Tauri 构建的免费开源工具，能把常用网页变成独立的桌面窗口，支持 macOS、Windows 和 Linux。它不为每个应用打包一份 Chromium，而是用系统 WebView 显示网页，项目把「轻量」和「快」作为目标。适合想把常用网站放进独立窗口、又不想自己开发桌面外壳的人。

**本次未实机验证。** 截至 2026-12-26，最新正式版为 V3.23.0（Release 标题 `V3.23.0 Trim`，2026-12-20 发布），以下来自该版本的官方 README、CLI Usage Guide、FAQ 和 Release API；文件大小是官方发布资产的数值，不是本机实测。

![Pake 的两条获取路线：下载官方预打包安装包，或用 CLI 在本地打包](/images/pake-website-to-desktop-app/flow.svg)

## 直接下载官方安装包

[V3.23.0 Release](https://github.com/tw93/Pake/releases/tag/V3.23.0) 已为 15 个常用网站提供预打包应用：ChatGPT、DeepSeek、Excalidraw、Flomo、Gemini、Grok、LiZhi、Notion、ProgramMusic、Qwerty、Twitter、WeRead、XiaoHongShu、YouTube、YouTubeMusic。每个应用有 5 种格式，下表大小由 Release API 的资产字节数换算成 MiB（1 MiB = 1,048,576 字节），是下载文件大小：

| 平台 | V3.23.0 文件格式 | 下载大小 |
| --- | --- | ---: |
| Windows x64 | `<AppName>_x64.msi` | 3.67–4.00 MiB |
| Windows ARM64 | `<AppName>_arm64.msi` | 3.54–3.87 MiB |
| macOS | `<AppName>.dmg` | 10.01–14.41 MiB |
| Linux x64（Debian 系） | `<AppName>_x86_64.deb` | 4.91–5.88 MiB |
| Linux x64（便携） | `<AppName>_x86_64.AppImage` | 79.74–80.43 MiB |

Windows 用户先看处理器架构，再选 x64 或 arm64 的 MSI：`ChatGPT_x64.msi` 为 3,993,600 字节（约 3.81 MiB），`ChatGPT_arm64.msi` 为 3,858,432 字节（约 3.68 MiB）。下载后运行 MSI，按 Windows Installer 的提示完成安装，再启动应用；官方文档没有展示安装向导页面或默认安装目录。README 说安装包通常小于 10 MB、约为 Electron 包的近二十分之一，FAQ 补充这指安装包大小，不是运行时内存；但上表中 `.dmg` 都超过 10 MiB、`.AppImage` 约 80 MiB，所以「小于 10 MB」不是所有平台的统一上限，「近二十分之一」也未经本文对照验证。

## 用 CLI 打包其他网站

不在名单里的网站要用 `pake-cli` 自行打包。它接受 `http(s)` URL、本地 HTML 文件，或根目录含 `index.html` 的静态目录，例如 `pake ./dist --name MyTool`；官方还列出 GitHub Actions 在线构建和 Docker 用法，这里不展开。

```bash
pnpm install -g pake-cli
pake https://github.com --name "GitHub"
```

官方推荐用 pnpm 全局安装，npm 是替代方案；遇到全局安装权限问题，可用 `npx pake-cli` 免安装运行。不给 `--name` 时会提示输入名称，不给 `--icon` 时会尝试自动抓取网站图标并转换格式；打包产物默认放在当前工作目录。另外，[pake.run](https://pake.run/) 上的 Pake 桌面应用是另一个产品，可按 V3.23.0 更新日志用图形界面创建应用，不需要 Node.js 或 Rust，并提供广告拦截；本文不评测它。

Windows 上用 CLI 需准备 **Node.js ≥22.12.0** 和 **Rust ≥1.85.0**：前者与官方 CLI 文档和 `package.json` 的 `engines` 一致，后者缺失时 CLI 会询问是否安装，非交互运行或加 `--json` 时会以 `ENV_MISSING` 失败。还需要构建工具：默认 `msvc` 工具链要求 Visual Studio Build Tools 并勾选「使用 C++ 的桌面开发」，构建 ARM64 还要勾选 MSVC v143 ARM64 生成工具；已有 MinGW/MSYS2 的机器可改用 `--windows-toolchain gnu`，该工具链只支持 x64，要求 `PATH` 中有 `gcc`、`ld`、`dlltool`。它生成的可执行文件运行时加载 `WebView2Loader.dll`，官方称 MSI 已包含该 DLL，`--keep-binary` 会把 DLL 复制到 `AppName.exe` 旁，两者须放在一起。

Windows 上不指定架构时 CLI 会自动检测，也可用 `--targets x64` 或 `--targets arm64`。官方说明首次构建要初始化环境、耗时较长，后续因为依赖已缓存会更快；FAQ 给出的 Windows 首次安装预期是 10–15 分钟，这是官方预期，不是本文计时。

## 首次启动后

- 应用在独立窗口中打开打包时指定的网站，默认初始大小宽 1200 px、高 780 px，除非打包时用了其他 `--width` 或 `--height`。远程网站仍要联网才能显示。
- 登录状态和网站数据保存在应用自己的会话里。默认不是隐私模式，WebView 会保留 cookies、本地存储和浏览历史；Windows 默认 User-Agent 是 Chrome 字符串，macOS 和 Linux 是 Safari 字符串，可用 `--user-agent` 修改。
- 应用默认记住主窗口最后访问的完整 URL，关闭后再启动会尝试恢复；打包时的 URL 是主地址。想每次从打包的 URL 开始、同时保留登录状态，需在打包时加 `--no-restore-last-url`；加 `--incognito` 则以隐私模式运行，不保存也不恢复上次 URL，本地 HTML 应用同样不恢复。
- `--password-autosave` 默认关闭。Windows 开启后使用 WebView2 原生的密码保存提示，密码存放在该应用自己的 profile 里，不与 Chrome 或 Edge 共享；macOS 和 Linux 忽略该选项，`--incognito` 下禁用。
- V3.23.0 新增应用内「前往网址…」：Windows 和 Linux 按 `Ctrl+Shift+L`，可以把邮件里的登录链接或其他 `http(s)://` 地址粘贴到应用的 Cookie 会话中打开，不必先以 `--debug` 打包。

## 常用快捷键与托盘

Windows/Linux 下常用快捷键：`Ctrl+[` 返回上一页，`Ctrl+]` 前往下一页，`Ctrl+R` 刷新，`Ctrl+Shift+H` 回主页，`Ctrl+L` 复制当前页面 URL；`Ctrl+-`、`Ctrl+=`、`Ctrl+0` 缩小、放大、重置缩放；`Ctrl+W` 隐藏窗口但不退出，`F11` 切换原生全屏，`Ctrl+Shift+Del` 清缓存并重启。macOS 使用对应的 Cmd 组合，完整对照见 README。页面内查找需在打包时加 `--enable-find`，之后可用 `Ctrl/Cmd+F`、`Ctrl/Cmd+G`、`Ctrl/Cmd+Shift+G`；开发者工具 `Ctrl+Shift+I` 仅在以 `--debug` 打包时可用。

托盘默认不显示，以下都是**打包时的选项**，现成预打包应用是否开启取决于它构建时的参数，Release 列表并不标注：

- `--show-system-tray` 启用系统托盘；`--start-to-tray` 让应用启动后先最小化到托盘，官方要求必须与前者同时使用，否则被忽略。托盘菜单用 Show、Hide 显示或隐藏窗口，Windows 上左键单击托盘图标也可切换。`--system-tray-icon <path>` 自定义图标，须为 `.ico` 或 `.png`，建议尺寸 32×32 到 256×256 像素。
- `--hide-on-close` 决定点窗口关闭按钮时隐藏还是退出：macOS 默认 `true`（隐藏），Windows 和 Linux 默认 `false`（退出应用）。`Ctrl+W` 则始终只隐藏窗口。想让点关闭后仍能从托盘唤起，需在打包时启用托盘并设 `--hide-on-close true`。官方文档只列出托盘菜单的 Show、Hide，没有说明如何从托盘彻底退出。

## 打包时定制窗口和页面

`--` 开头的选项都是构建参数，不是预打包应用里的运行时设置；安装后不能靠命令开关补出打包时没开启的功能，需要自己用 CLI 重新打包。下表是常用选项：

| 想调整什么 | 选项（打包时） | 默认或说明 |
| --- | --- | --- |
| 窗口大小、全屏与置顶 | `--width`、`--height`、`--min-width`、`--min-height`、`--fullscreen`、`--maximize`、`--always-on-top`、`--zoom` | 初始宽 1200 px、高 780 px；全屏、最大化和置顶默认 `false`；`--zoom` 取 50–200 的整数，默认 100 |
| 标题栏与图标 | `--title`、`--icon <path>`、`--hide-window-decorations`、`--hide-title-bar` | `--icon` 省略时尝试抓取网站图标，macOS 用 `.icns`、Windows 用 `.ico`、Linux 用 `.png`，FAQ 认为直接提供对应格式更可靠；`--hide-window-decorations` 仅 Windows/Linux，默认 `false`，隐藏原生标题栏后顶部会加可拖动区域，`F11` 仍可切换全屏；macOS 的对应项是 `--hide-title-bar`，默认 `false` |
| 快捷唤起与多开 | `--activation-shortcut`、`--multi-instance`、`--multi-window` | 唤起快捷键默认为空，写法如 `CmdOrControl+Shift+P`；两个多开选项默认均 `false`：`--multi-instance` 允许多个应用进程，`--multi-window` 保持一个进程但可开多个窗口，应用已运行时再次启动会开新窗口而不是只聚焦已有窗口 |
| 外观与页面定制 | `--dark-mode`、`--inject` | 强制深色默认 `false`，支持三平台，Linux 经 WebKitGTK 实现并取决于站点；`--inject` 把本地绝对或相对路径的 CSS 或 JS 注入页面，可逗号分隔或重复写，例如拦截广告或整理样式 |

更多选项以官方 [CLI Usage Guide](https://github.com/tw93/Pake/blob/main/docs/cli-usage.md)、`pake --help` 和 [pake.schema.json](https://github.com/tw93/Pake/blob/main/schema/pake.schema.json) 为准。

## 必要限制

- **登录可能被认证服务拒绝。** FAQ 说部分认证提供方尤其是 Google 可能不允许在内嵌 WebView 中登录，即使开了 `--new-window` 或 `--multi-window` 也未必解决。这是提供方的策略，不是打包出错；官方建议改用普通浏览器、浏览器安装的应用或原生客户端。
- **弹窗与外链。** `--new-window` 允许网站打开新窗口，例如认证弹窗或额外标签页；不开时，要求新窗口的链接会在当前窗口打开。带独立尺寸的登录弹窗在 macOS 和 Windows 会作为单独窗口打开，完成后自行关闭并把结果交回原页面；Linux 上所有登录弹窗目前都留在当前窗口。`--multi-window` 对弹出式认证有帮助，但不能绕开提供方策略。邮件里的登录链接被带回浏览器时，官方建议复制链接，回到 Pake 应用按 `Ctrl+Shift+L` 打开。
- **企业单点登录跳出应用。** 若 SSO 会跳到另一个自定义域名，可用 `--safe-domain` 或 `--internal-url-regex`；前者只匹配主机名（含子域名），并且会替换默认把自身域名留在应用内的规则，所以要把主站域名也写进去，同时给了显式正则时以正则优先。`--force-internal-navigation` 把所有点击到的链接都留在 Pake 窗口里。这些来自 CLI 文档，未在具体 SSO 站点实测。
- **防机器人验证可能循环。** FAQ 说系统 WebView，尤其是 Linux 的 WebKitGTK，常被 Cloudflare 这类挑战判为非标准浏览器环境，自定义 `--user-agent` 也未必解决，Pake 侧没有可靠绕过方法；遇到时改用普通浏览器或原生客户端。
- **微信不要自行打包。** FAQ 说微信不允许非官方客户端登录，可能限制账号，例如新设备扫码登录约两周不可用；Pake 已不再提供微信应用，并建议使用官方微信桌面客户端，不要打包 `wx.qq.com`。
- **小安装包不等于运行时内存低。** FAQ 解释应用会拉起 Linux 的 `WebKitWebProcess` 或 macOS 的 `WebContent` 进程，可能占用几百 MB 内存，取决于系统 WebView 引擎和加载的网页，不归 Pake 管；重量级网页应用在同类 WebKitGTK 浏览器里也会占用相近内存，Pake 只比 WebView 多出很少一部分，没有能显著降低它的 Pake 设置。官方没有给出 Windows 的运行时内存数值，本次也没有测量。
- **Windows 的 WebView2 边界未明确。** 官方文档提到应用自己的 WebView2 profile 和工具链构建时加载的 `WebView2Loader.dll`，但没有列出 Windows 版本门槛、WebView2 Runtime 缺失时的自动安装步骤或最低版本，本次也未实机确认。

