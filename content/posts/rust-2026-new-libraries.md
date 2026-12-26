---
title: "2026 年选 Rust 工具和库，哪些装上就能用，哪些要写进程序？"
date: 2026-12-26T11:20:00+08:00
summary: "拿 Ruff 官方的同一段 Python 代码实测，换目标版本和规则后，诊断从 3 项变成 2 项、1 项。再看 Polars、Ratatui、GPUI Kit 和 Axum 各适合接手项目的哪一部分。"
tags:
  - Rust
  - 开源
  - GPUI
  - uv
  - Polars
  - 年度盘点
cover: /images/rust-2026-new-libraries/cover.svg
recommend: 82
---

想给一个 Python 数据项目加代码检查、做报表，再把结果交给同事看，需要先建 Rust 工程吗？前两步都不用。到第三步，得看同事要的是一条命令、一个窗口，还是一个网址。

## 不写 Rust，先把 Python 项目检查一遍

[uv](https://docs.astral.sh/uv/) 管 Python 项目和依赖，[Ruff](https://docs.astral.sh/ruff/) 检查和格式化代码。两者用 Rust 写，但你用的是命令行程序。

我在 Windows 上用 uv 0.14.0 建了一个 Python 3.12 项目，把 [Ruff 教程](https://docs.astral.sh/ruff/tutorial/)的求和函数放到 `src/numbers/calculate.py`。它从 `typing` 导入 `Iterable`，空一行又写了 `import os`，函数里没有用 `os`。

同一份文件，Ruff 0.17.8 给出三种结果。下面的命令在项目根目录执行，`--isolated` 排除本地配置干扰。

```sh
ruff check --isolated --target-version py312 src/numbers/calculate.py
ruff check --isolated --target-version py38 src/numbers/calculate.py
ruff check --isolated --target-version py312 --select F src/numbers/calculate.py
```

![三次检查的诊断矩阵：目标为 Python 3.12 时报三项，3.8 时报两项，3.12 仅开 F 规则时报一项](/images/rust-2026-new-libraries/ruff-checks.svg)

三次都报了未使用的 `os`（F401）。前两次还要求整理导入顺序（I001）。只有第一次建议把 `Iterable` 改从 `collections.abc` 导入（[UP035](https://docs.astral.sh/ruff/rules/deprecated-import/)）。第三次少报两项，是因为只选了 F 类规则，文件还没改。

按第一次的条件加上 `--fix`，Ruff 删除了 `import os`，也改了 `Iterable` 的来源。再次检查得到 `All checks passed!`。要让本机和持续集成跑出同一结果，除了固定 Ruff 版本，还要对齐目标 Python 版本和规则集。

![Ruff 0.17.8 三次检查的命令行输出，修复后的 Python 3.12 检查通过](/images/rust-2026-new-libraries/ruff-run.png)

*本机复测报告截图。把同一份示例另存为 `ruff-sample.py`，用 `--output-format concise` 显示行号和错误码。底部是修复后再查的结果。*

## 生成报表，还是做一个交互工具

只想从一批 Parquet 文件里选三列、筛出本月记录再汇总，可以直接用 [Polars](https://pola.rs/) 的 Python 接口。用 `scan_parquet` 建立惰性查询，把筛选和选列写在 `collect()` 前面，[优化器](https://docs.pola.rs/user-guide/lazy/optimizations/)就有机会在扫描时少读一些数据。先看 `explain()` 里的扫描计划，再决定要不要把现有 pandas 脚本迁过去。

如果同事只在 SSH 里操作，要用方向键翻记录、切换筛选条件，才值得写个 [Ratatui](https://ratatui.rs/) 终端程序。每天只导出一次 CSV，原脚本就够了。

## 同事需要一个桌面窗口

已有网页想打包到桌面，先看 [Tauri](https://tauri.app/)，前端仍用系统 WebView。想用 Rust 写组件、让桌面和网页共用部分代码，试 [Dioxus](https://dioxuslabs.com/)。两者在[这次输入法和无障碍调查](https://blog.wybxc.cc/blog/rust-gui-survey-2026/)里都通过了相应测试。自己的搜索框还要试一次：用拼音选词按回车，会不会连第一条记录也一起打开？

要在现有工具里加几个调参控件，[egui](https://github.com/emilk/egui) 可以每帧直接描述界面。要让用户固定列、批量选行、拖动停靠面板，[GPUI Kit](https://gpui-kit.com/) 有现成的 `DataTable` 和 `Dock`。

[Minko Gechev 的音乐应用测试](https://blog.mgechev.com/2026/12/09/gpui-vs-egui/)能说明为什么不宜只排一个名次。Apple M1 Pro、1440 × 900、2 倍缩放下，播放时 GPUI 0.3 和 egui 0.31 的平均帧时间分别为 0.79 和 0.90 毫秒，快速编辑时反而是 egui 较短（0.78 对 0.87 毫秒）。常驻内存则是 GPUI 57.4 MB、egui 131.3 MB。这测的是音乐应用，没用 GPUI Kit，不能据此估算报表窗口要占多少内存。

## 多人要查同一份数据

如果每个人都得拿到最新结果，做一个查询接口比给每台电脑同步文件更合适。[Axum](https://github.com/tokio-rs/axum) 接 HTTP 请求，[Tokio](https://tokio.rs/) 负责异步运行，[Serde](https://serde.rs/) 把查询条件和结果在 Rust 类型与 JSON 之间转换。

数据已经进了 PostgreSQL、MySQL 或 SQLite，再接 [SQLx](https://github.com/launchbadge/sqlx)。要用 [`query!`](https://docs.rs/sqlx/latest/sqlx/macro.query.html) 在编译期核对 SQL，构建时得能连接到结构匹配的数据库，或备好 `.sqlx` 离线元数据。只给同事看一张静态报表，用不着为此维护数据库和服务。
