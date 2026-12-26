---
title: "在 Windows 上用 RTK 精简编码 Agent 的终端输出"
date: 2026-12-26T02:20:00+08:00
summary: "手动对照 git status 和 rtk git status，读懂 token 估算，排查 PowerShell 中 ls 和 grep 的报错，再决定哪些命令值得交给 RTK 自动处理。"
tags: ["RTK", "CLI", "AI 编程", "token 压缩", "Rust", "Windows"]
recommend: 64
cover: "/images/rtk-cli-token-compression/cover.svg"
---

编码 Agent 运行测试时，终端返回的日志会和你的提问、代码一起占用模型的上下文。假如一批测试只失败了一条，接下来修代码需要的是失败用例、断言和出错位置，逐行列出的通过记录却也得让模型读一遍。

[RTK（Rust Token Killer）](https://github.com/rtk-ai/rtk) 是一个命令行工具。把 `pytest` 写成 `rtk pytest`，RTK 就代你运行测试，再按这类命令的输出格式做精简。它可以把通过项合并成计数，留下失败项和断言。测试照常执行，送回 Agent 的文本变短了。

这样做有个取舍：省掉的那几行里，会不会刚好有查错需要的细节？在 Windows 上还得先确认，平时在 PowerShell 里敲的命令，RTK 能不能找到。下面先在终端手动试，再决定是否让 Agent 自动加前缀。

![在 Windows 上对照 git status 和 rtk git status 的输出，再决定是否接入 Agent](/images/rtk-cli-token-compression/flow.svg)

## 选择 Windows 安装包

可以用 `winget install rtk-ai.rtk` 安装，也可以从 [v1.4.0 发布页](https://github.com/rtk-ai/rtk/releases/tag/v1.4.0)下载压缩包。下面两个包都适用于 Windows x86_64，解压后把 `rtk.exe` 所在目录加入 PATH。两种包的程序同名，选一种即可。

| 资产 | 内容 | 许可 |
| --- | --- | --- |
| `rtk-x86_64-pc-windows-msvc.zip` | 钩子核心、全部命令过滤器，以及完整版管线引擎 | Apache-2.0 + BUSL-1.1 |
| `rtk-oss-x86_64-pc-windows-msvc.zip` | 钩子核心与全部命令过滤器，不含引擎 | 仅 Apache-2.0 |

只需要过滤器和自动改写命令的钩子，选 OSS 包就够了。我这次用的是完整版。它多出的 `rtk-engine` 允许免费用于生产，但附加授权不允许把该引擎或衍生品作为付费或托管产品、服务提供给第三方。

## 对照一次 Git 输出和 RTK 统计

装好 Git 后新开 PowerShell，进入本地 Git 仓库，按顺序运行下面几条命令。两次查看状态之间不要改动工作区：

```powershell
rtk --version
rtk gain
git status
rtk git status
rtk gain
```

我这里显示 `rtk 1.4.0`。第一次 `rtk gain` 提示 `No tracking data yet.`，表示暂时没有统计记录。中间两条命令查的是同一个工作区，可以把原始结果留在终端里，直接对照两边的文件名和状态。比如要决定哪些文件还得加入版本控制，就看能否找齐所有未跟踪文件。

这次 `rtk git status` 只返回两行未跟踪文件。第二次 `rtk gain` 只记了一条命令，耗时 133 ms，原始输出估算为 **80 个 token**，过滤后为 **31 个**。少了 49 个，49 ÷ 80 换算成百分比、保留一位小数就是 **61.3%**。

看 `rtk gain` 时要分清两件事：

- **谁的输出？** `Output tokens` 指 RTK 过滤后交给模型读的文本，对模型来说仍是输入。按[官方估算方法](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/savings-explained.md)，RTK 取输出字节数除以 4、向上取整，没有用具体模型的分词器计数。
- **省了哪一部分？** 分母是这条命令原来输出的 80 个 token。系统提示词、对话历史和模型回复都没算进去。官方给出的 60–90% 也针对常见开发命令的输出，不能据此推算整场会话的费用降幅。

我这次只手动运行了 RTK，没有接入 Agent，也没对照模型服务商记录的实际用量。

## PowerShell 里的 ls 能用，为什么 rtk ls 会报错？

同一台电脑上，`rtk read` 能读出 Markdown 正文，列目录和搜索却都失败了：

- `rtk ls D:\blog-depoy\选题素材`：`Failed to resolve 'ls' via PATH`，`Binary 'ls' not found on PATH`。
- `rtk grep`：`Failed to resolve 'grep' via PATH`，`Binary 'grep' not found on PATH`。

直接在 PowerShell 里输入 `ls`，由 PowerShell 解释这个名字。运行 `Get-Command ls`，通常会看到它是 `Get-ChildItem` 的别名。输入 `rtk ls` 时，PowerShell 启动的是 `rtk.exe`，轮到 RTK 自己去 PATH 里找能独立运行的 `ls`。

用 `Get-Command ls,grep -CommandType Application -ErrorAction SilentlyContinue` 只查独立程序。哪一项没有结果，就先让那条命令沿用原来的执行方式。

部分过滤器还依赖 `rg`。如果报错里写的是 `Binary 'rg' not found on PATH`，可以运行 `winget install BurntSushi.ripgrep.MSVC`。这只会安装 ripgrep，解决不了上面缺少 `grep` 的报错。

## 用失败用例检查过滤后还能不能定位问题

从[支持的命令](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/what-rtk-covers.md)里选项目平时就在用的测试工具，找一组能稳定复现失败的测试。Python 项目对照 `pytest` 和 `rtk pytest`，Rust 项目对照 `cargo test` 和 `rtk cargo test`。两次运行之间不要改代码。

先只看精简版，试着写下失败的测试名、出错的文件和行号、断言期望值与实际值。再看完整日志，对照刚才的判断。比如你能看出是哪条断言失败，却看不到两个值差在哪里，这条日志就还得读原文。

如果 RTK 提示 `rtk recall <hash>`，可以按提示取回完整输出。经常要取回原文，模型就得再读一次日志。此时只给少数输出冗长又容易核对的命令手动加 `rtk` 前缀即可。对照时也要注意，加前缀会把命令再执行一次。像 `git status` 这样只查看状态的命令适合来回比较，涉及写入或发布的命令别为了对照输出就运行两遍。

## 在 Claude Code 中启用或撤销自动改写

常用命令能正常运行，长日志精简后也够查错，再考虑自动接入。先查[各工具的接入方式](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/getting-started/supported-agents.md)。Claude Code、Codex CLI 等可以用 hook 在执行前自动改写命令；Cline、Windsurf 等的规则文件只能提示模型主动加前缀。默认配置也不会过滤 Agent 内置的 `Read`、`Grep`、`Glob` 结果。

以下以 Claude Code 为例。`-g` 会改动全局配置，影响范围不限于当前仓库。按[安装说明](https://github.com/rtk-ai/rtk/blob/v1.4.0/INSTALL.md)先单独运行第一行预览，确认改动后再运行第二行安装、第三行查看配置。

```powershell
rtk init -g --agent claude --dry-run
rtk init -g --agent claude
rtk init --show
```

重启 Agent，让它执行一次 `git status`，用 `rtk gain --history` 在最近 10 条命令中核对这次调用。再用 `rtk gain --recalls` 看取回原文的情况。[统计数据](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/analytics/gain.md)会跨项目和会话汇总，之前手动试过的命令也在里面，不能只凭累计数字判断钩子生效了。

要撤销全局接入，先用 `rtk init -g --uninstall --dry-run` 预览，再执行 `rtk init -g --uninstall` 并重启 Agent。之后还可以在需要时手动加 `rtk` 前缀。
