---
title: "减少编码 Agent 的终端输出 token：RTK 安装、命令代理与节省验证"
date: 2026-12-26T02:20:00+08:00
summary: "RTK 是给编码 Agent 用的命令行代理，过滤终端输出以减少读进上下文的 token。本文介绍 Windows 安装、接入 Agent 与 rtk gain 的读法，并实测版本、git status、read 和 Windows 下 ls/grep 失败。"
tags: ["RTK", "CLI", "AI 编程", "token 压缩", "Rust", "Windows"]
cover: "/images/rtk-cli-token-compression/cover.svg"
---

编码 Agent 跑完构建、测试或 `git status` 后，会把大段终端输出读进上下文。RTK（Rust Token Killer，[rtk-ai/rtk](https://github.com/rtk-ai/rtk)）是夹在 Agent 和命令行之间的代理：它执行原命令，把通过的测试折叠成计数、只留失败项和断言，缩小 diff 上下文，再把压缩后的结果交给 Agent。它是用 Rust 写的单个二进制，面向已经在用编码 Agent、又被终端输出挤占上下文的人。

但能省多少取决于命令、Agent 和模型，要单独验证。本文版本以 [v1.4.0 Release（2026-12-16）](https://github.com/rtk-ai/rtk/releases/tag/v1.4.0) 为准，实测了 Windows CLI 的版本、help、gain 和 git status；没有接入 Agent，也没有运行完整基准。官方仓库简介称常见开发命令上的 LLM token 消耗可减少 60–90%，这是官方口径，不是本文结论。

## 下载与安装

v1.4.0 的 Windows 预编译包有两种：

| 资产 | 内容 | 许可 |
| --- | --- | --- |
| `rtk-x86_64-pc-windows-msvc.zip` | 钩子核心、全部命令过滤器，以及完整版管线引擎 | Apache-2.0 + BUSL-1.1 |
| `rtk-oss-x86_64-pc-windows-msvc.zip` | 钩子核心与全部命令过滤器，不含引擎 | 仅 Apache-2.0 |

两种包安装后都叫 `rtk`，不能同时装。完整版能多用 `rtk pipeline`、PostToolUse 压缩等引擎功能，BUSL 的附加许可允许生产中免费运行完整版，但不允许把 RTK 或其衍生品作为商业产品或服务提供给第三方；所在组织要求只用 OSI 认可许可，或要再分发 RTK，就选 OSS 包。发布页里的 `rtk-proxy-x86_64-pc-windows-msvc.zip` 是另一个代理模型 API 流量的守护进程，与本文的命令过滤无关。

安装有两条路：

- **winget**（官方推荐，会处理 PATH）：`winget install rtk-ai.rtk`
- **zip 手动安装**：解压到独立目录，取出 `rtk.exe`，把该目录加入当前用户的 PATH，新开 PowerShell 窗口验证。

不要直接双击 `rtk.exe`，没有参数时它只打印用法并立即退出。验证版本与状态：

```powershell
rtk --version
rtk gain
```

`rtk --version` 应显示 `rtk x.y.z`，`rtk gain` 应显示节省仪表盘。注意有同名的另一个 Rust 类型工具 `reachingforthejack/rtk`，`cargo install rtk` 可能装到它：如果 `rtk --version` 有输出但 `rtk gain` 报 `'gain' is not a rtk command`，按官方安装文档先 `cargo uninstall rtk` 再重装。

部分过滤器会调用 `ripgrep`（`rg`），官方建议安装并保持在 PATH 中，否则可能出现 `Binary 'rg' not found on PATH` 警告，对应命令是 `winget install BurntSushi.ripgrep.MSVC`。所以“零依赖”不等于所有过滤器都不调用外部工具。

## 实测：Windows CLI 能做什么

在 Windows 上使用 `rtk-x86_64-pc-windows-msvc.zip`，文件 7,400,178 字节，解压后运行 `rtk.exe`。以下为单次观察，不是基准：

- `rtk.exe --version` 返回 `rtk 1.4.0`。
- `rtk --help` 列出 ls、tree、read、git、gh、gain、init 等命令。
- `rtk gain` 初始显示 `No tracking data yet.`，并提示未安装 hook。
- `rtk ls D:\blog-depoy\选题素材` 失败：`Failed to resolve 'ls' via PATH` / `Binary 'ls' not found on PATH`。Windows 没有 Unix `ls`，这个代理命令不能直接照搬。
- `rtk git status` 在 live 仓库成功，输出两行未跟踪文件；随后 `rtk gain` 显示 Total commands 1、Input tokens 80、Output tokens 31、Tokens saved 49（**61.3%**）、exec time 133ms。这是单条命令的冒烟测试，不是对官方 60–90% 的复现。
- `rtk read` 读取一篇 Markdown 文章成功，能正常输出正文；`rtk grep` 在 Windows 上失败：`Failed to resolve 'grep' via PATH` / `Binary 'grep' not found on PATH`。它依赖系统里的 grep，Windows 默认没有。

## 接入 Agent

![RTK 输出压缩流程：Agent 发起命令，RTK 代理并过滤输出，Agent 读取压缩结果](/images/rtk-cli-token-compression/flow.svg)

*图：RTK 在 Agent 与 CLI 之间过滤命令输出；图中文字为流程说明，不是终端运行截图。*

### 全局初始化

```powershell
rtk init -g
```

终端会先显示 Agent 选择菜单：本机检测到的默认勾选，空格切换，回车确认。接着询问要运行哪条已审核的管线，默认项 `default-bash-compress` 不安装额外内容，不确定时保留它。随后询问是否共享匿名遥测，官方说明遥测默认关闭，只有明确同意才启用，可用 `rtk telemetry disable` 撤回。完成后重启对应的 AI 助手。

之后在 Agent 里照常运行 `cargo test`、`git status`、`pytest` 等命令，hook 会把支持的命令改写成 `rtk ...` 再执行。官方称过滤器失败时返回原始输出，原命令的退出码不变，不会阻断执行。用 `rtk init --show` 检查 hook 是否注册；Claude Code 全局接入成功时，官方排障文档给出的状态是 `[ok] Hook: rtk hook claude (native binary command)`。

官方支持 18 种 AI 编码工具，接入方式分三层：Claude Code、GitHub Copilot、Cursor、Gemini CLI、Codex CLI 等由 `rtk init` 写入原生 hook；OpenCode、OpenClaw 等通过插件或扩展改写命令；Windsurf、Cline、Kilo Code、Kimi AI 使用规则文件，只能提示模型主动加 `rtk` 前缀，不能透明改写，各 Agent 的入口见 [Supported Agents](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/getting-started/supported-agents.md)。Gemini CLI 的 hook 是围绕 `rtk hook gemini` 的 bash 包装，原生 Windows 仍需可用的 bash 或改用 WSL。

### 常用选项与手动代理

不想走菜单可直接点名 Agent，例如 `rtk init -g --agent claude`；官方 [INSTALL.md](https://github.com/rtk-ai/rtk/blob/v1.4.0/INSTALL.md) 以 Claude Code 为例说明，全局安装会创建 `settings.json.bak` 备份。`--auto-patch` 跳过询问，脚本和 CI 等非交互环境需要显式加上它，否则默认答 N；`--no-patch` 只打印手工配置内容。不加 `-g` 的 `rtk init` 是项目级设置，hook 写入项目内的 `.claude/settings.local.json`。动手前可加 `--dry-run` 预览会改哪些文件，它不写磁盘，也不显示菜单。

不接 hook 时，在命令前直接加 `rtk` 前缀即可，例如 `rtk git status`、`rtk cargo test`、`rtk pytest`。想先知道某条命令会不会被改写，用 `rtk rewrite -- "<command>"`，它打印改写后的命令，退出码 1 表示保持原样；`rtk -v` 至 `-vvv` 会在 stderr 显示过滤细节。

## 输出压缩覆盖哪些命令

官方覆盖清单称支持 100+ 条命令，按领域包括 Git、Rust/Cargo、JavaScript/TypeScript、Python、Go、其他构建与测试、文件与搜索、容器与云设施。处理方式各不相同：测试只留失败与断言、通过计数折叠；构建只留错误和警告；lint 按文件或规则分组；diff 缩小上下文；log 每条一行；文件列表变成树形或按文件分组。完整清单见官方 [What RTK Optimizes](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/what-rtk-covers.md)，以上是官方描述，不是本文逐条实测。

官方边界：默认只过滤 bash 类 shell 工具返回的输出，`Read`、`Grep`、`Glob` 等内置工具结果默认不经过过滤，模型输出、系统提示词和对话历史也不触碰；完整版可另配管线和 PostToolUse 压缩覆盖部分此类输出。过滤器失败时返回原始输出且退出码不变；被截断或被裁掉的长输出，RTK 会把完整内容存入本地 recall 存储并提示 `rtk recall <hash>`，默认用 SQLite，上限为每条 10 MiB、200 条、留存 30 天，超出按 FIFO 淘汰。

## 用 rtk gain 查看节省

跑几条会被过滤的命令后再看 `rtk gain`。加 `--daily`、`--weekly`、`--monthly` 可分别按日、周、月拆分，`--history` 列出最近 10 条命令，`--graph` 是近 30 天 ASCII 图，`--all --format json` 导出结构化数据。`rtk discover` 用来找没有被过滤的命令，`rtk gain --recalls` 查看被隐藏的输出是否被 Agent 再次取回；`rtk gain --reset` 会先询问确认再清零统计。

**怎么读这些数字。** `rtk gain` 把原始命令输出字节数和过滤后字节数都按 `bytes / 4` 估算成 token，RTK 不自带 tokenizer。所以 Input（原始）、Output（过滤后）、Saved（差值）都是近似值，Save% 本质上是 bash 输出字节的减少比例，不保证与厂商账单一致。被压缩的 bash 输出只占输入 token 的一部分，输入 token 又只占账单的一部分，模型输出完全不受影响；官方文档明确说，命令输出少 90% 不等于会话成本便宜 90%。要验证真实花费，要同时记录模型服务的账单或用量。

统计跨所有项目和会话全局汇总，保留 90 天。官方路径表只列出 Linux 的 `~/.local/share/rtk/history.db` 和 macOS 的 `~/Library/Application Support/rtk/history.db`，没有给出原生 Windows 的位置，本文也未核实。

## 限制与注意事项

- **真实节省未实测**：本文只测了上述几条 CLI 命令，没有比较任何命令过滤前后的字节数或真实 token 数，也没有测过官方所称的“每条命令低于 25 ms”。没有匹配过滤器的命令原样通过，按 0% 记录。
- **谁会用到 60–90%**：官方仓库简介写的是“常见开发命令”，文档把度量表述为“最多 90% 的 bash 输出”。本次单条 `git status` 的 61.3% 只是这一个仓库、一次运行的结果，不代表你的项目。
- **被裁掉的内容可能有用**：输出压缩后诊断信息是否足够必须逐命令核对，Agent 常回头用 recall 取全文会抵消节省。
- **尚未验证的兼容项**：Agent 自动改写是否在你的机器上生效、Gemini CLI 在原生 Windows 的 bash 前提、Codex 提权沙箱在 winget 升级后报 `Access is denied` 的问题（官方有对应的权限处理办法，并要求下次升级后复查），本次都未实机验证。

## 结论

RTK 适合已经在用编码 Agent、又希望减少终端输出占用上下文的人。它用 hook 把受支持的 shell 命令改写成 `rtk ...`，对官方列出的 100+ 命令做输出过滤，再用 `rtk gain` 按 `bytes / 4` 估算节省。本次实测 Windows 上 `rtk 1.4.0` 的版本、help、gain 都能跑，`git status` 一次把估算输入从 80 tokens 降到 31 tokens，但 `rtk ls` 因 Windows 没有 Unix `ls` 而失败；接入 Agent 后的自动改写和真实账单变化本次未实机验证。

