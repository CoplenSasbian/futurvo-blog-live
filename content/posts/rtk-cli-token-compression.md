---
title: "减少编码 Agent 的终端输出 token：RTK 安装、命令代理与节省验证"
date: 2026-12-26T02:20:00+08:00
summary: "编码 Agent 读终端输出会消耗上下文 token。本文按官方 v1.4.0 资料整理 RTK 的下载校验、Windows 安装、接入与命令代理、输出压缩、rtk gain 的验证口径，并实测 Windows CLI 的版本、help、gain 和 git status。"
tags: ["RTK", "CLI", "AI 编程", "token 压缩", "Rust", "Windows"]
cover: "/images/rtk-cli-token-compression/cover.svg"
---

编码 Agent 执行构建、测试或 `git status` 后，会把大段终端输出读进上下文。RTK（Rust Token Killer，仓库 `rtk-ai/rtk`）是位于 Agent 与 CLI 之间的命令代理：它执行原命令、过滤输出，再把压缩后的结果交给 Agent。读完本文，你可以按官方资料完成 Windows 下载与校验、配置 Agent 接入、手动代理命令、用 `rtk gain` 查看估算节省，并知道如何回退。它能否降低你的实际 token 花费，取决于命令、Agent 和模型，需要单独验证。

本文基于官方资料整理，并实测了 Windows CLI 的版本、help、gain 和 git status；没有接入 Agent 或运行完整基准。版本口径为 [v1.4.0 的 Release（2026-12-16）](https://github.com/rtk-ai/rtk/releases/tag/v1.4.0)；官方 README 与默认分支可能已更新，本文以该版本的 [README](https://github.com/rtk-ai/rtk/blob/v1.4.0/README.md) 和 [官方文档](https://github.com/rtk-ai/rtk/tree/v1.4.0/docs/guide) 为准。文中的 60–90%、100+ 命令、单命令 25 ms 以内等数字均来自官方口径，不是本文实测；示意图只说明流程，不是运行截图，文末列出待补测项目。

## 项目目的与适用场景

Agent 通过工具调用运行测试、查看 diff 或安装依赖时，工具返回的文本会进入它的上下文；输出越长，占用的输入 token 越多。RTK（[rtk-ai/rtk](https://github.com/rtk-ai/rtk)）的做法是在命令执行后压缩输出：把通过的测试折叠成计数、只留失败项和断言，缩小 diff 上下文，或按文件聚合 lint 结果。截至本文资料口径，官方仓库简介（GitHub API 当前值）把它描述为“reduces LLM token consumption by 60-90% on common dev commands”的 CLI proxy，并注明“Single Rust binary, zero dependencies”。

按 v1.4.0 README，RTK 支持 18 种 AI 编码工具，接入方式分三层：Claude Code、GitHub Copilot（VS Code Chat 与 Copilot CLI）、Cursor、Gemini CLI、Codex CLI、Mistral Vibe、Factory Droid、Trae 等由 `rtk init` 写入原生 hook；OpenCode、OpenClaw、Pi/Oh My Pi、Hermes 通过插件或扩展改写命令；Windsurf、Cline、Kilo Code、Kimi AI 使用规则文件，只能提示模型主动用 `rtk` 前缀，不能透明改写。各 Agent 的入口和卸载方式见 [Supported Agents](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/getting-started/supported-agents.md)。

另一条用法是在终端直接运行 `rtk <命令>`。官方边界也很明确：默认只过滤 bash 类 shell 工具返回的命令输出；`Read`、`Grep`、`Glob` 等内置工具结果默认不经过过滤（完整版可另配管线和 PostToolUse 压缩覆盖部分此类输出，本文不展开）。RTK 不触碰模型输出、系统提示词和对话历史；官方称过滤只在输出进入对话前发生一次，不会破坏提示缓存。

![RTK 输出压缩流程：Agent 发起命令，RTK 代理并过滤输出，Agent 读取压缩结果](/images/rtk-cli-token-compression/flow.svg)

*图 1：RTK 在 Agent 与 CLI 之间过滤命令输出；图中文字为流程说明，不是终端运行截图。*

## 下载与校验

### Windows 选哪个包

与命令过滤直接相关的 v1.4.0 Windows 预编译资产有两类：

| 资产名 | 包含什么 | 许可 |
| --- | --- | --- |
| `rtk-x86_64-pc-windows-msvc.zip` | 钩子核心、全部命令过滤器，以及完整版管线引擎 | Apache-2.0 + BUSL-1.1 |
| `rtk-oss-x86_64-pc-windows-msvc.zip` | 钩子核心与全部命令过滤器，不含引擎 | 仅 Apache-2.0 |

按 [Editions and Licensing](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/editions.md)，两类下载都安装名为 `rtk` 的二进制，不能同时安装，切换前要先卸载一版。完整版里 **rtk CLI 本身是 Apache-2.0**，但它链接的 `rtk-engine` 采用 BUSL-1.1。BUSL 的附加使用许可允许在生产中免费运行完整版 `rtk`（包括引擎），不允许的是把 RTK 或其衍生品作为商业产品或服务提供给第三方。

如果所在组织要求运行的二进制只带 OSI 认可的许可，或你要把 RTK 作为商业产品的一部分再分发，官方指向仅 Apache-2.0 的 `rtk-oss-<target>` 包。OSS 版保留钩子核心与全部命令过滤器，但不含 `rtk pipeline`、PostToolUse 压缩等引擎功能。发布页还提供 `rtk-proxy-x86_64-pc-windows-msvc.zip`，那是独立的 `rtk-proxy` 守护进程（BUSL-1.1），用于代理 Agent 的模型 API 流量，与本文的命令过滤不是同一组件；`rtk` 从不链接它。

官方 Release 的 [checksums.txt](https://github.com/rtk-ai/rtk/releases/download/v1.4.0/checksums.txt) 为每个资产列出 SHA-256。Windows 完整包与 OSS 包对应的条目如下：

```text
cf37502dbbc57591600469164729770d8669ce59beaa15862e6a92f4c3644ee4  rtk-x86_64-pc-windows-msvc.zip
21b784caca5ade58b7db59ef91cd57d6ba453fe16f4416d47351526b0f65ae37  rtk-oss-x86_64-pc-windows-msvc.zip
```

下载后可在 PowerShell 中复核：

```powershell
Get-FileHash .\rtk-x86_64-pc-windows-msvc.zip -Algorithm SHA256 | Format-List
Get-Content .\checksums.txt
```

### 压缩包随附文件

官方安装文档要求从 zip 中取出 `rtk.exe`；Editions and Licensing 文档说明完整版归档随附 `LICENSE` 与 `LICENSE-ENGINE`，仅 Apache-2.0 的归档只随附 `LICENSE`。官方 [DISCLAIMER.md](https://github.com/rtk-ai/rtk/blob/v1.4.0/DISCLAIMER.md) 说明预编译二进制按“现状”提供、不含担保，使用者应自行核对完整性与适用性，有校验清单时应核对。

## Windows 安装与首次运行

先在终端检查是否已有安装：

```powershell
rtk --version
rtk gain
```

若 `rtk gain` 显示节省仪表盘，说明已有的是本项目的 RTK，可跳到接入部分。注意同名项目：`reachingforthejack/rtk` 是另一个 Rust 类型工具，`cargo install rtk` 可能装到它。按 [Installation 文档](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/getting-started/installation.md)，若 `rtk --version` 有输出，但 `rtk gain` 报 `'gain' is not a rtk command` 或完全找不到命令，先用 `cargo uninstall rtk` 卸载，再按下面的方式重装。

**方式一：winget**

官方说若可用优先用 winget，因为它会处理 PATH：

```powershell
winget install rtk-ai.rtk
```

**方式二：zip 手动安装**

1. 解压到独立目录，确认其中的 `rtk.exe`，例如放入 `C:\Users\<you>\.local\bin` 或自定义目录。
2. 把该目录加入当前用户的 PATH。
3. 新开 PowerShell 窗口，执行 `rtk --version` 与 `rtk gain`，应分别显示 `rtk x.y.z` 形式的版本号和节省仪表盘。

不要直接双击 `rtk.exe`：官方说明没有参数时它只打印用法并立即退出。

其他官方途径：Linux、macOS、WSL 或 Git Bash 可用 `curl -fsSL https://raw.githubusercontent.com/rtk-ai/rtk/refs/heads/master/install.sh | sh`，安装到 `~/.local/bin`，该目录不在 PATH 时需加入。Cargo 用户应使用官方 Git 地址 `cargo install --git https://github.com/rtk-ai/rtk --branch master rtk`，因为 crates.io 的同名 crate 可能来自另一个项目。

**Windows 前置条件与常见问题**：原生 Windows hook 自 v0.37.2 起是原生二进制命令（如 `rtk hook claude`），官方称不再需要 Unix shell、bash 或 jq；更早版本装的 `rtk-rewrite.sh` 旧 hook 需重跑 `rtk init -g` 迁移。部分过滤器会额外调用 `ripgrep`（`rg`），官方建议安装并保持在 PATH 中，以免出现 `Binary 'rg' not found on PATH` 警告，对应命令是 `winget install BurntSushi.ripgrep.MSVC`。因此，仓库简介里的“零依赖”不等于所有过滤器都不调用外部工具，`rg` 是部分过滤器的实际前提。另外，官方排障文档提醒：hook 按名称调用 `rtk`，若 `rtk.exe` 不在 PATH，hook 会以 127 退出，Agent 照常执行原命令，看起来像 RTK 没生效。

## 实测：Windows CLI 能跑什么

测试环境同上。使用 `rtk-x86_64-pc-windows-msvc.zip`，文件 7,400,178 字节，SHA-256 与 Release 一致；解压后 `rtk.exe --version` 返回 `rtk 1.4.0`。

- `rtk --help` 列出 ls、tree、read、git、gh、gain、init 等命令。
- `rtk gain` 初始显示 `No tracking data yet.`，并提示未安装 hook。
- `rtk ls D:\blog-depoy\选题素材` 失败：`Failed to resolve 'ls' via PATH` / `Binary 'ls' not found on PATH`。Windows 没有 Unix `ls`，这个代理命令不能直接照搬。
- `rtk git status` 在 live 仓库成功，输出两行未跟踪文件；随后 `rtk gain` 显示 Total commands 1、Input tokens 80、Output tokens 31、Tokens saved 49（**61.3%**）、exec time 133ms。这是单条命令的 smoke test，不是对官方 60–90% 的复现。

## 接入 Agent 并代理命令

### 全局初始化

```powershell
rtk init -g
```

官方把这套基础用法称为“安装后即可忽略”。在终端运行时，它会先显示 Agent 选择菜单：本机检测到的默认勾选，用空格切换、回车确认；再询问要运行哪条已审核的管线。全局菜单里的默认项 `default-bash-compress` 不安装任何额外内容，不确定时保留它即可。随后它会询问是否共享匿名遥测；官方说明遥测默认关闭，只有明确同意才启用，可用 `rtk telemetry disable` 撤回授权。详见 [Quick Start](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/getting-started/quick-start.md)。

完成后按官方要求重启对应的 AI 助手。此后在 Agent 中正常运行 `cargo test`、`git status`、`pytest` 等命令，hook 会把支持的命令改写为 `rtk ...` 再执行。官方称 RTK 不会阻断命令执行：过滤器失败时返回原始输出，原命令的退出码不变。可运行 `rtk init --show` 检查 hook 是否注册；Claude Code 全局接入成功时，官方排障文档给出的状态是 `[ok] Hook: rtk hook claude (native binary command)`。

### 指定 Agent、预览改动与项目范围

不想走菜单时可直接点名 Agent：

```powershell
rtk init -g --agent claude
```

以 Claude Code 为例，全局命令会先询问，再把原生 hook `rtk hook claude` 注册到 `~/.claude/settings.json`，并写入 `~/.claude/RTK.md`；官方 [INSTALL.md](https://github.com/rtk-ai/rtk/blob/v1.4.0/INSTALL.md) 说明这会创建 `settings.json.bak` 备份。可用 `--auto-patch` 跳过询问，或用 `--no-patch` 只打印手工配置内容。官方排障文档指出：非交互环境中不能询问时默认答 N，所以脚本和 CI 需要显式加 `--auto-patch`。

不加 `-g` 的 `rtk init` 是项目级设置：Claude Code 的 hook 写入项目内的 `.claude/settings.local.json`，说明加到项目 `CLAUDE.md`，并生成 `.rtk/filters.toml` 模板（若全局设置已经注册同一 hook，Claude Code 在每个项目只运行一次）。

动手前想确认会改哪些文件，可加 `--dry-run`：

```powershell
rtk init --global --dry-run
rtk init --global --dry-run -v
```

官方称 dry-run 会逐项打印 `[dry-run] would ...`，最后输出 `[dry-run] Nothing written.`，不修改磁盘；它不显示菜单，所以未指定 `--agent` 时预览的是 Claude Code。其他 Agent 的入口各有不同，例如官方 Supported Agents 文档列出 `rtk init --codex`（项目级，写 `.codex/hooks.json` 与 `AGENTS.md`）、`rtk init --global --codex`、`rtk init --global --agent cursor`、`rtk init --copilot`；这些 Agent 的细节请以该文档对应小节为准，本文未逐一验证。

### 手动代理命令与检查改写

不接 hook，或在终端里自行尝试时，直接加 `rtk` 前缀：

```powershell
rtk git status
rtk cargo test
rtk pytest
```

内置文件工具不经过 Bash hook，官方建议改用 shell 命令（`cat`、`head`、`tail`、`rg`、`grep`、`find`）或直接调用 `rtk read`、`rtk grep`、`rtk find`。想先知道某条命令会不会被改写，用 `rtk rewrite -- "<command>"`：它打印改写后的命令，退出码 1 表示保持原样。官方还提供 `rtk -v` 至 `-vvv`，在 stderr 显示过滤细节。

## 支持的命令与输出压缩

官方 [What RTK Optimizes](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/what-rtk-covers.md) 说明覆盖 100+ 条命令。下表按该页归纳常见项，字段来自官方描述，不是本文逐条实测：

| 领域 | 常见命令 | Agent 读到的内容 |
| --- | --- | --- |
| Git | `git status`、`git diff`、`git log` | status 紧凑分组；diff 上下文减小、头部精简；log 每条一行。 |
| Rust / Cargo | `cargo test`、`cargo build`、`cargo check`、`cargo clippy` | 测试只留失败与断言、通过计数折叠；构建只留错误和警告；lint 按文件分组。 |
| JavaScript / TypeScript | `jest`、`vitest`、`tsc`、`eslint`、`pnpm list`、`playwright test` | 测试只留失败；类型错误按文件；lint 按规则分组；依赖树更紧凑。 |
| Python | `pytest`、`ruff check`、`mypy`、`pip install` | 失败只留断言；违规或类型错误按文件分组；只保留已安装包。 |
| Go | `go test`、`golangci-lint run`、`go build` | 测试只留失败项；lint 按文件；构建只留错误。 |
| 其他构建与测试 | `dotnet build`、`make`、`rspec`、`rubocop`、`next build` | 官方列出各自规则，如构建只看错误和警告、按规则或文件聚合。 |
| 文件与搜索 | `ls`、`find`、`grep`、`cat`、`head`、`tail`、`diff`、`ast-grep` | 树形列表与计数、按文件分组、截断长行或减少上下文；`cat`/`head`/`tail` 转交 `rtk read`。 |
| 容器与云设施 | `docker ps`、`docker logs`、`kubectl get pods`、`terraform plan`、`aws`、`curl`、`helm list` | 只保留关键列、去重日志、精简 JSON 或响应头等。 |

官方 README 还列出三项承诺：过滤器失败时返回原始输出且退出码不变（never blocks）；RTK 不会输出比原命令更多的字节（never worse）；被截断的输出会说明完整内容的取回方式（nothing hidden）。按 [Configuration 文档](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/getting-started/configuration.md)，命令失败或过滤器裁掉长列表时，RTK 会把完整输出存入本地 recall 存储并打印 `rtk recall <hash>` 提示。默认使用 SQLite，默认上限为每条 10 MiB、200 条、留存 30 天，超过上限按 FIFO 淘汰；可用 `rtk config recall` 切换为旧版 tee 文件模式或禁用召回存储。

## 用 `rtk gain` 查看与验证节省

官方建议先跑几条会被过滤的命令，再查看仪表盘：

```powershell
rtk gain
rtk gain --daily
rtk gain --history
rtk gain --all --format json
```

[Token Savings Analytics 文档](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/analytics/gain.md) 说明：`rtk gain --history` 列出最近 10 条命令；`--daily`、`--weekly`、`--monthly` 分别按日、周、月拆分；`--graph` 是近 30 天的 ASCII 图；`--all --format json` 导出结构化数据，便于自己处理。`rtk discover` 用来找没有被过滤的命令，`rtk gain --recalls` 用来查看被隐藏的输出是否被 Agent 再次取回。

**怎么读这些数字。** `rtk gain` 把原始命令输出字节数与过滤后字节数都按 `bytes / 4` 估算成 token，RTK 不自带 tokenizer。所以仪表盘里的 Input（原始）、Output（过滤后）、Saved（差值）都是近似 token 数，而 Save% 本质上是 **bash 输出字节的减少比例**，不保证与厂商账单一致。官方仓库简介（GitHub API 当前值）的“在常见开发命令上减少 LLM token 消耗 60–90%”是官方口径；[How RTK Savings Work 文档](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/savings-explained.md) 把度量表述为“最多 90% 的 bash 输出”。

还要分清两层：被压缩的 bash 输出只占输入 token 的一部分，输入 token 又只占账单的一部分，模型输出完全不受影响。官方文档明确说，命令输出少 90% 不等于会话成本便宜 90%。要验证真实花费，应同时记录模型服务的账单或用量，不能只拿 `rtk gain` 的百分比当结账单。

**数据在哪里。** 官方文档列出 Linux 的 `~/.local/share/rtk/history.db` 与 macOS 的 `~/Library/Application Support/rtk/history.db`；统计保留 90 天，跨所有项目与 Claude 会话全局汇总，可用环境变量 `RTK_DB_PATH` 覆盖路径。文档的路径表没有列出原生 Windows 的对应位置，本文也未核实，需在目标机器上用 `rtk gain` 查看。`rtk gain --reset` 会先询问确认再清零节省与召回统计。

## 限制、风险与未验证项

- **节省基准未实测。** 本文没有比较任何命令过滤前后的字节数或真实 token 数，也没有测过 60–90% 是否在你的项目成立，更没有测官方所称的“每条命令低于 25 ms”。官方文档注明，没有匹配过滤器的命令会原样通过，并按 0% 记录。
- **覆盖与召回。** 默认只处理 shell 输出，不管 Read/MCP 等内置工具输出；完整版才含引擎的 PostToolUse 压缩。被裁掉的输出可能丢失上下文，recall 可恢复，但受默认 200 条、每条 10 MiB、留存 30 天的上限影响。召回率高说明 Agent 常回头取全文，会抵消节省；诊断信息是否足够必须逐命令核对。
- **兼容性与平台前提。** 规则文件方式依赖模型遵从指令，无法保证必用 RTK；Gemini CLI 的 hook 是围绕 `rtk hook gemini` 的 bash 包装，原生 Windows 仍需可用的 bash 或改用 WSL。旧版 RTK 在 Windows 上找不到 Node.js 的 `.CMD`/`.BAT` 包装，官方称 v0.23.1+ 已修复，本文未验证。官方还记录了 Codex 提权沙箱在 winget 升级后报 `Access is denied` 的问题，需在安装 RTK 的账户下用 `icacls.exe` 给 `rtk.exe` 授予 `CodexSandboxUsers:(RX)`，并在下次升级后复查；本文未复现。
- **许可与版本变更。** 默认完整包是 Apache-2.0 + BUSL-1.1，OSS 包仅 Apache-2.0 且不含引擎；再分发或作为商业服务嵌入前，以官方 Editions and Licensing 文档及许可原文为准。v1.4.0 的 Release 说明列出新功能（如 `rtk init` 的 Agent 与管线引导菜单）及若干修复（涉及 hook、init、pipeline、proxy、telemetry、vitest 等）；本文未逐项复现。
- **待补测清单。** 本文均未做：Windows 10/11 上 winget 或 zip 安装后的 `rtk --version` 与 `rtk gain`；每条命令低于 25 ms 的实际耗时；接入任一 Agent 后的自动改写与重启生效；在你的仓库中 `rtk gain` 的数值与可重复性；真实模型用量、成本、提示缓存命中的对比；`rtk recall` 的可用性与完整输出一致性；与已有 hook、权限规则、PowerShell 执行策略、Node `.CMD`、代理环境共用的表现。

## 卸载与回退

**只停用一条命令。** 在该命令前设置环境变量 `RTK_DISABLED=1`。官方文档的写法是 `RTK_DISABLED=1 git status`（类 Unix shell 语法）；在 PowerShell 中需先单独把 `RTK_DISABLED` 设为 `1`，执行后再清除，这是通用 PowerShell 用法，本文未单独验证。也可用 `rtk bypass <命令>` 运行不过滤的单条命令，官方称它仍会计入 `rtk gain`。

**永久排除某些命令。** 在 `config.toml` 的 `[hooks]` 段设置 `exclude_commands`，例如 `exclude_commands = ["git rebase", "git cherry-pick", "docker exec"]`。官方配置文档只列出 Linux 与 macOS 的 `config.toml` 路径，没有给出原生 Windows 的路径；`rtk config` 可显示当前配置，`rtk config --create` 可创建默认配置文件，`rtk trust`/`rtk untrust` 管理自定义过滤器信任。原生 Windows 下的具体文件位置本文未核实，以本机 `rtk config` 输出和官方文档为准。

**取消 Claude Code 集成。** 官方 Installation 文档给出两条卸载命令：

```powershell
rtk init -g --uninstall
rtk init --uninstall
```

按官方说明，`rtk init -g --uninstall` 移除 Claude Code 的全局 hook、`RTK.md` 与 `@RTK.md` 引用，以及 init 在各项目加过的 hook，并停止、移除 `rtk-proxy`；不加 `-g` 的 `rtk init --uninstall` 清理当前项目在 `.claude/settings.local.json` 里的 hook 与 daemon 路由，以及 `CLAUDE.md` 中的 RTK 块。这些是 Claude Code 的命令，其他 Agent 的卸载入口不同，例如 `rtk init --global --codex --uninstall`、`rtk init --uninstall --agent cline`，操作前查 Supported Agents 文档。若修改前的备份 `~/.claude/settings.json.bak` 对应本次改动且确认无误，可按官方 INSTALL.md 的 `cp ~/.claude/settings.json.bak ~/.claude/settings.json` 还原（PowerShell 可用 `Copy-Item`）。`--dry-run` 同样适用于 `--uninstall`，可先预览。

**移除二进制。** 按安装方式选择 `winget uninstall rtk-ai.rtk`、`cargo uninstall rtk` 或 `brew uninstall rtk`。zip 手动安装没有专门的卸载命令：删除放进去的 `rtk.exe` 及同包解出的文件，再把它们所在目录从 PATH 移除。

**回退到旧版本。** 官方 Releases 按版本列出历史资产。本文没有验证旧版回退；若新版本在某个 Agent 上出现问题，可先按上面的方法卸载当前版本，再下载此前确认可用的版本，并用对应版本的 `checksums.txt` 核对。回退前请阅读该版本 Release 说明并备份 Agent 配置；切换后重新运行 `rtk init --show` 与 `rtk gain` 确认状态。

## 结论

RTK 针对的是编码 Agent 读入终端输出时，上下文被大量无关行数占用的问题。按 v1.4.0 官方资料，它通过 hook 在执行前改写受支持的 shell 命令，对 100+ 命令做输出过滤，并用 `rtk gain` 以 `bytes / 4` 估算节省；官方仓库简介强调它是单 Rust 二进制、零依赖，并把常见开发命令上的 LLM token 消耗降幅写为 60–90%，但官方文档同时说明，`rtk gain` 统计的是 bash 输出字节，且部分过滤器会调用外部 `ripgrep`（`rg`）。它不能压缩默认路径下的内置文件工具结果或模型输出，也不能承诺会话账单同比例下降。是否在你的项目中有效，应按待补测清单核对真实用量、召回率和兼容性；需要退出时，可用 `RTK_DISABLED`、`rtk bypass`、`exclude_commands` 或 `rtk init --uninstall` 分级处理。
