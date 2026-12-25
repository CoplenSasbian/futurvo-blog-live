---
title: "RTK 能给编码 Agent 省多少终端输出？"
date: 2026-12-26T02:20:00+08:00
summary: "在 Windows 上，RTK 把一次 git status 的输出从估算 80 个 token 减到 31 个，但 ls 和 grep 都没跑起来。接入 Agent 前，先试自己常用的命令。"
tags: ["RTK", "CLI", "AI 编程", "token 压缩", "Rust", "Windows"]
recommend: 64
cover: "/images/rtk-cli-token-compression/cover.svg"
---

我在 Windows 上试了 `rtk git status`，它只返回两行未跟踪文件，统计显示省了 **61.3%**。换成平时在 PowerShell 里常用的 `ls`，却连目录都没列出来。

[RTK（Rust Token Killer）](https://github.com/rtk-ai/rtk) 会替编码 Agent 执行命令，精简输出后再交给它读。比如一批测试只失败一条，RTK 可以把通过的测试合并成计数，留下失败项和断言。要不要让它自动处理命令，先看两件事：常用命令能不能跑，缩短后的输出够不够查错。

## 先手动试，不改 Agent 配置

Windows 可以用 `winget install rtk-ai.rtk` 安装。我用的是 [v1.4.0 发布页](https://github.com/rtk-ai/rtk/releases/tag/v1.4.0)的完整版，解压后把 `rtk.exe` 所在目录加入 PATH。只想过滤命令输出，选 OSS 包就够了。

| 资产 | 内容 | 许可 |
| --- | --- | --- |
| `rtk-x86_64-pc-windows-msvc.zip` | 钩子核心、全部命令过滤器，以及完整版管线引擎 | Apache-2.0 + BUSL-1.1 |
| `rtk-oss-x86_64-pc-windows-msvc.zip` | 钩子核心与全部命令过滤器，不含引擎 | 仅 Apache-2.0 |

完整版的 `rtk-engine` 允许免费用于生产，但附加授权不允许把该引擎或衍生品作为付费或托管产品、服务提供给第三方。两种包的程序都叫 `rtk.exe`，选一个安装即可。

新开 PowerShell，在 Git 仓库里运行：

```powershell
rtk --version
rtk gain
git status
rtk git status
rtk gain
```

我这里显示 `rtk 1.4.0`。第一次 `rtk gain` 提示 `No tracking data yet.`，还没接入 Agent 也能继续。先跑原命令，再加 `rtk` 前缀，方便对照哪些信息没了。

## 61.3% 省在哪里

第二次 `rtk gain` 只记了一条命令，耗时 133 ms。原始输出估算为 **80 个 token**，过滤后为 **31 个**。少了 49 个，49 ÷ 80 四舍五入就是 **61.3%**。

这里的 `Output tokens` 是过滤后交给模型读的内容，仍属于模型的输入。按[官方说明](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/savings-explained.md)，RTK 用输出字节数除以 4、向上取整来估算 token，没有用模型的分词器计数。系统提示词、对话历史和模型回复都不在这 80 个里。

所以，哪怕百分比看着高，这次也只少读了约 49 个 token。官方给出的 60–90% 针对常见开发命令的输出，不能当作整场会话的费用降幅。我没有接入 Agent，也没比较模型服务商记录的实际用量。

## 为什么 PowerShell 里的 ls 能用，rtk ls 却失败

这次 `rtk read` 能读出 Markdown 正文，另外两条命令都报错：

- `rtk ls D:\blog-depoy\选题素材`：`Failed to resolve 'ls' via PATH`，`Binary 'ls' not found on PATH`。
- `rtk grep`：`Failed to resolve 'grep' via PATH`，`Binary 'grep' not found on PATH`。

在 Windows PowerShell 里，`ls` 通常是 `Get-ChildItem` 的别名。RTK 要找的是能独立运行的程序。用 `Get-Command ls` 看别名，再用 `Get-Command ls,grep -CommandType Application -ErrorAction SilentlyContinue` 看 PATH 里有没有对应程序。找不到时，这些命令先照原来的方式用。

部分过滤器还要用 `rg`。如果提示 `Binary 'rg' not found on PATH`，可以运行 `winget install BurntSushi.ripgrep.MSVC`。装好 `rg` 不会同时提供 `grep`。

## 用一次失败的测试决定要不要接入

从[支持的命令](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/resources/what-rtk-covers.md)里挑一条常用的，比如对同一组测试分别跑 `pytest` 和 `rtk pytest`，或 `cargo test` 和 `rtk cargo test`。只看精简后的输出，还能找到哪条断言失败、该打开哪个文件的哪一行吗？

如果看到 `rtk recall <hash>` 提示，可以取回完整输出。经常需要取回原文，省下的内容又得读一遍。这种情况下，只给少数输出特别长的命令手动加 `rtk` 前缀就够了。

![在 Windows 上对照 git status 和 rtk git status 的输出，再决定是否接入 Agent](/images/rtk-cli-token-compression/flow.svg)

*先用手动命令检查效果。这里没有实测 Agent 自动改写。*

测试日志经常很长，过滤后又能直接定位错误，再考虑自动改写。先查[各工具的接入方式](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/getting-started/supported-agents.md)。Claude Code、Codex CLI 等可用 hook 自动改写；Cline、Windsurf 等的规则文件只能提示模型主动加前缀。默认配置也不会过滤 Agent 内置的 `Read`、`Grep`、`Glob` 结果。

以 Claude Code 为例，先按[安装说明](https://github.com/rtk-ai/rtk/blob/v1.4.0/INSTALL.md)预览全局改动，确认后再执行第二行：

```powershell
rtk init -g --agent claude --dry-run
rtk init -g --agent claude
rtk init --show
```

重启 Agent，让它运行一次 `git status`，用 `rtk gain --history` 查看最近 10 条命令里有没有这一次。再用 `rtk gain --recalls` 看取回原文的情况。[统计](https://github.com/rtk-ai/rtk/blob/v1.4.0/docs/guide/analytics/gain.md)跨项目和会话汇总，不要把累计值当成刚才这次任务的结果。要撤销全局接入，可用 `rtk init -g --uninstall --dry-run` 预览，再执行 `rtk init -g --uninstall` 并重启 Agent。
