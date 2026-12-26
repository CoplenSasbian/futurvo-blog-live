---
title: "用 Rust 工具做 Python 订单报表：从 uv、Ruff 到 Polars 和查询界面"
date: 2026-12-26T11:20:00+08:00
summary: "用 uv 管理 Python 项目，用 Ruff 检查导入，再用 Polars 按订单状态汇总 Parquet 文件。报表要交给同事查询时，比较终端、桌面和 HTTP 服务各需要写哪些代码。"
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

每个月做订单报表，要从一批 Parquet 文件里挑出当月订单，按状态汇总金额，导出给同事。这个任务可以一直用 Python 写。Rust 写的 [uv](https://docs.astral.sh/uv/) 管项目环境和依赖，[Ruff](https://docs.astral.sh/ruff/) 找代码问题、统一格式，[Polars](https://pola.rs/) 则提供 Python 可以直接调用的数据处理库。

三者的用法有个区别。uv 和 Ruff 在命令行里运行，报表脚本里不必导入它们。Polars 要写进脚本，运行报表的环境里也得装它。至于要不要再写一个 Rust 程序，先看同事拿到结果后还需要做什么。

## 用 uv 建项目，让 Ruff 检查代码

可以先拿 [Ruff 教程](https://docs.astral.sh/ruff/tutorial/)里的求和函数试一次，不用准备订单数据。装好 uv，在准备存放练习项目的目录运行：

```sh
uv init --lib numbers
cd numbers
uv add --dev ruff
```

`--lib` 创建带 `src/numbers` 包目录的项目，`--dev` 把 Ruff 记为开发依赖。按教程清空自动生成的 `src/numbers/__init__.py`，新建 `src/numbers/calculate.py`，写入下面这个简化版函数。保留这两条导入之间的空行，先别让编辑器自动整理。

```python
from typing import Iterable

import os


def sum_even_numbers(numbers: Iterable[int]) -> int:
    return sum(num for num in numbers if num % 2 == 0)
```

在项目根目录运行 `uv run ruff check src/numbers/calculate.py`。`uv run` 会使用项目环境里的 Ruff。函数只用到 `Iterable`，没用到 `os`，即使不调用这个函数，Ruff 也能从源码中发现多余的导入。要统一换行、空格等排版，再用 `uv run ruff format`。

### 同一份代码为什么会报出不同的问题

我在 Windows 上用 uv 0.14.0 建了 Python 3.12 项目，用 Ruff 0.17.8 检查教程里的原例。上面的安装命令没有固定版本，想对照下图，先核对实际装到的版本。下面三条命令直接调用 `ruff`，可以先激活项目环境，或在每条命令前加 `uv run`。

`--isolated` 忽略本地配置，`--target-version` 指定代码要兼容的 Python 版本。三次检查都用未修复的文件。

```sh
ruff check --isolated --target-version py312 src/numbers/calculate.py
ruff check --isolated --target-version py38 src/numbers/calculate.py
ruff check --isolated --target-version py312 --select F src/numbers/calculate.py
```

![三次检查的诊断矩阵：目标为 Python 3.12 时报三项，3.8 时报两项，3.12 仅开 F 规则时报一项](/images/rust-2026-new-libraries/ruff-checks.svg)

- `py312`：报出未使用的 `os`（F401）、导入顺序（I001），还建议改从 `collections.abc` 导入 `Iterable`（[UP035](https://docs.astral.sh/ruff/rules/deprecated-import/)）。
- `py38`：仍然报告 F401 和 I001。要兼容 Python 3.8，例子里 `Iterable[int]` 的写法要继续用 `typing` 提供的类型。
- `py312 --select F`：只检查 F 类规则，剩下 F401。少报了两项，源码一行都没改。

我给第一条命令加上 `--fix`，Ruff 删除了 `import os`，也改了 `Iterable` 的来源。再按原条件检查得到 `All checks passed!`。如果本机能过、持续集成却报错，先比较两边的 Ruff 版本、最低支持的 Python 版本和启用的规则。

![Ruff 0.17.8 三次检查的命令行输出，修复后的 Python 3.12 检查通过](/images/rust-2026-new-libraries/ruff-run.png)

*本机复测报告截图。把同一份示例另存为 `ruff-sample.py`，用 `--output-format concise` 显示行号和错误码。底部是修复后再查的结果。*

## 用 Polars 汇总一个月的订单

没有现成数据也能试。回到 `numbers` 的上一级目录，另建一个空的报表项目，依次执行 `uv init order-report`、`cd order-report` 和 `uv add polars`。把下面两段 Python 代码按顺序放在同一份 `report.py` 里，用 `uv run python report.py` 执行。已有真实数据时，保留下方的导入语句，跳过生成样本的步骤，别把样本混进月报。

```python
from datetime import date
from pathlib import Path

import polars as pl

# 以下创建样本，仅在空的练习项目里执行
Path("orders").mkdir(exist_ok=True)
pl.DataFrame({
    "order_date": [date(2026, 12, 1), date(2026, 12, 31),
                   date(2026, 12, 31), date(2027, 1, 1)],
    "status": ["paid", "paid", "pending", "paid"],
    "amount": [120, 80, 35, 999],
}).write_parquet("orders/sample.parquet")
```

第二段从 `orders/` 读取所有 Parquet 文件。每份都要有日期列 `order_date`（Date 类型）、状态列 `status` 和数值列 `amount`，金额单位要一致。

```python
report = (
    pl.scan_parquet("orders/*.parquet")
    .select("order_date", "status", "amount")
    .filter(
        (pl.col("order_date") >= date(2026, 12, 1))
        & (pl.col("order_date") < date(2027, 1, 1))
    )
    .group_by("status")
    .agg(pl.col("amount").sum().alias("total_amount"))
    .sort("status")
)

print(report.explain())
result = report.collect()
print(result)
result.write_csv("summary-2026-12.csv")
```

`scan_parquet` 先记下数据来源，选列、筛选和分组也只是查询计划的一部分。执行 `collect()` 才得到结果，每种状态一行。把整套操作先交给 [Polars 优化器](https://docs.pola.rs/user-guide/lazy/optimizations/)，它就有机会在扫描文件时只读需要的列，跳过不符合日期条件的数据。

样本输出的 CSV 应该只有两组：`paid` 合计 `200`，`pending` 合计 `35`。如果 `paid` 变成了 `1199`，就要检查次年 1 月 1 日那笔订单为什么也被加了进来。重新执行会覆盖同名示例文件。

看 `explain()` 时，找扫描 Parquet 的那一步，看看它要读几列，日期条件有没有放到扫描阶段。再用几条已知金额的订单对账：12 月 31 日应计入，次年 1 月 1 日应排除。已有 pandas 脚本的话，先核对两份汇总，再用自己的文件比较耗时，决定是否迁移。

## 给同事一个能查明细的界面

每天只要一份 CSV，脚本导出就够了。有人对某个状态的合计有疑问，想自己翻到具体订单，这时再决定把筛选、选中和查看明细做在哪里。

**通过 SSH 查账。** [Ratatui](https://ratatui.rs/) 用 Rust 在终端里画列表和详情区。可以先做一个左右分栏的小程序：左边列订单，右边显示当前订单的金额和状态。程序收到方向键后改选中行，再按新的选中项绘制详情。只需输出几行查询结果，就不必维护键盘交互。

**在桌面上查账。** 已有网页前端，可以用 [Tauri](https://tauri.app/) 在系统 WebView 里显示原页面。想用 Rust 写组件、让桌面和网页共用部分代码，可以试 [Dioxus](https://dioxuslabs.com/)。两者都通过了[这次输入法和无障碍调查](https://blog.wybxc.cc/blog/rust-gui-survey-2026/)的相应测试。自己的搜索框仍要试一遍：用拼音选词按回车，是否连第一条记录也一起打开了？

给现有 Rust 工具加金额区间和状态开关，可以用 [egui](https://github.com/emilk/egui) 在每次绘制时描述控件，直接读取用户改过的值。表格要固定列、批量选行，详情面板还要拖动停靠，可以先用 [GPUI Kit](https://gpui-kit.com/) 的 `DataTable` 和 `Dock` 试做这两个交互。

比较界面性能时，要把播放和编辑这样的操作分开看。[Minko Gechev 的音乐应用测试](https://blog.mgechev.com/2026/12/09/gpui-vs-egui/)在 Apple M1 Pro、1440 × 900、2 倍缩放下，播放时 GPUI 0.3 和 egui 0.31 的平均帧时间分别为 0.79 和 0.90 毫秒；快速编辑时，egui 用了 0.78 毫秒，GPUI 用了 0.87 毫秒。常驻内存分别是 GPUI 57.4 MB、egui 131.3 MB。这个测试没用 GPUI Kit，也没测订单表格。

## 让多人查询同一份最新数据

如果几个人要随时查最新订单，给每台机器同步文件就容易出现版本差异。可以把汇总逻辑放在一台服务器上，约定一个查询，例如 `GET /orders?month=2026-12&status=Done`，返回月份、状态和金额合计。

用 Rust 实现时，[Axum](https://github.com/tokio-rs/axum) 把 HTTP 请求交给对应的处理函数，[Serde](https://serde.rs/) 把查询参数读进 Rust 结构体，再把结果序列化成 JSON。[Tokio](https://tokio.rs/) 提供异步运行环境，让程序等待一次数据库查询时还能处理别的请求。

订单已经存在 PostgreSQL、MySQL 或 SQLite 里，可以让处理函数通过 [SQLx](https://github.com/launchbadge/sqlx) 查询。要用 [`query!`](https://docs.rs/sqlx/latest/sqlx/macro.query.html) 在编译期核对 SQL，构建时得能连接到结构匹配的数据库，或备好 `.sqlx` 离线元数据。只分发每月结算后的静态报表，就能省下维护查询服务和数据库的工作。
