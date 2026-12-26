---
title: "用 GPUI Kit 1.1 给 Rust 桌面程序加订单表，排序和筛选后保留多选"
date: 2026-12-26T11:10:00+08:00
summary: "从接入 GPUI Kit、选择 Table 或 DataTable 开始，试用 5000 行在线示例，再给订单设置稳定的 row_key，核对批量操作实际提交的订单号。"
tags:
  - Rust
  - GPUI
  - GPUI Kit
  - GUI
  - 开源
cover: /images/gpui-kit-1-0/cover.svg
recommend: 86
---

[GPUI Kit](https://gpui-kit.com/) 是 Longbridge 为 Rust 应用开发的界面组件库。它用的是 Zed 编辑器的 GPUI 框架。GPUI 负责布局、绘制和交互，Kit 在上面提供了至少 75 个组件和基础构件，包括表格、编辑器和可拖动的停靠面板。

以订单管理窗口为例，左边要显示订单列表，右边要看详情，顶部还要有「批量取消」按钮。用 Kit 可以直接给列表加上列宽调整、排序和多选。应用负责提供订单数据，决定按什么规则排序，以及最后把哪些订单号交给业务系统。

## 把 GPUI Kit 加进 Rust 项目

进入 Rust 项目中 `Cargo.toml` 所在的目录，按[安装说明](https://gpui-kit.com/docs/installation/)添加依赖：

```sh
cargo add gpui-kit@1.1.0
```

默认配置会带上匹配的 GPUI、`gpui-base`、`gpui-component` 和图标资源。想直接用现成的表格和面板，可以从这套配置开始。已有自己的外观设计，只需要焦点、选择和浮层行为，可以单独复用 Base。需要让 JavaScript 扩展在进程内绘制界面，另看 [gpui-shell](https://gpui-kit.com/shell/)，由宿主逐项授权。

这里用到的是 1.1 的多选功能。按[发布记录](https://gpui-kit.com/releases/)，1.0 于 12 月 14 日发布，一周后的 1.1 添加了多选、标签拖动重排、可选的底部停靠区和带标签组件的 `accessibility_id`。如果项目已经装过 Kit，先看 `Cargo.lock` 里实际解析到的版本，再对照对应版本的示例。

Kit 采用 Apache-2.0 许可。[1.1.0 的依赖配置](https://github.com/longbridge/gpui-kit/blob/v1.1.0/Cargo.toml)默认使用 GPUI 0.3.0，也可以选 GPUI Fast 0.1.24。1.x 的兼容承诺只覆盖 Kit 自己的公开接口。Kit 升级次版本时可能连带升级 GPUI，直接调用底层 API 的代码仍要对照变更说明检查。

## 给详情和订单列表选表格

右边的详情如果只列几行商品、数量和单价，用无状态的 [`Table`](https://gpui-kit.com/component/table/) 就够了。左边的订单列表要滚动浏览几千行、调整列宽、按金额排序和多选，用 [`DataTable`](https://gpui-kit.com/component/data-table/)。它支持虚拟滚动，窗口只需绘制当前可见的一段数据。

接入 `DataTable` 时，应用通过 `TableDelegate` 指定每行对应的数据和点击表头后的排序规则。创建 `TableState` 时用 `.multiple(true)` 开启多选。可以先用几条固定订单把选行做通，再接入真实数据。

## 在官方示例里试两种多选

我在 Windows 的 Edge 里打开了[官方 DataTable 演示](https://gpui-kit.com/gallery/?story=DataTable)。示例用模拟行情填表，顶部显示 `Rows: 5000`，左边的行号从 0 开始。

1. 点行号 1，再按住 Ctrl 点行号 3。两行变成浅蓝色，状态栏显示 `2 selected`。截图里选中了 Fastly 和 Eaton，中间的 Shineco 没有选中。
2. 按 Esc 清空选择，重新点行号 1，按住 Shift 点行号 3。中间的行号 2 也被选中，状态栏变成 `3 selected`。

![GPUI Kit 在线表格实测截图：按住 Ctrl 选中第 1、3 号行，分别为 Fastly 和 Eaton，中间的 Shineco 未选](/images/gpui-kit-1-0/multi.png)

这里验证的是 [WebAssembly 示例](https://gpui-kit.com/docs/webassembly/)的选行操作。5000 是演示数据的行数，不能用来推算桌面版的容量或性能。下面的订单例子用来说明如何设计和检查选择逻辑。

## 让选择跟着订单号走

假设表格按下面左列的顺序显示。点第 0 行，再按住 Ctrl 点第 2 行，选中的是订单 101 和 103。接着点表头，按金额从小到大排列。

| 行号 | 排序前（订单号 / 金额） | 排序后（订单号 / 金额） |
| ---: | --- | --- |
| 0 | 101 / 300 元 | 102 / 100 元 |
| 1 | 102 / 100 元 | 103 / 200 元 |
| 2 | 103 / 200 元 | 101 / 300 元 |

表格默认按位置记选择。排序后仍选第 0、2 行，提交的就会是 102 和 101。工具栏照样显示「已选 2 条」，但订单 103 已经换成了 102。要保留原来的两笔，选中位置应该移到第 1、2 行。

在 `TableDelegate` 中实现 `row_key`，给每条记录提供一个唯一且不随排序变化的键。下面把[官方行情示例](https://github.com/longbridge/gpui-kit/blob/v1.1.0/crates/story/src/stories/data_table_story.rs)里的股票换成订单，假设 `order.id` 是不会变的 `u64`，`self.orders` 按表格当前显示的顺序存放：

```rust
fn row_key(&self, row_ix: usize, _: &App) -> Option<SelectionKey> {
    self.orders.get(row_ix).map(|order| SelectionKey::from(order.id))
}
```

`row_ix` 只用来找当前行，返回给表格的是订单号。例如排序后第 1 行返回 103，第 2 行返回 101。如果原始数组一直不动，排序和筛选只修改一份索引列表，这里也要先通过索引列表找到实际订单，和绘制单元格时用同一套查找规则。

`row_key` 只负责标识记录。排序逻辑仍由应用在 `perform_sort` 里处理；如果在它之外替换了数据，调用 `refresh(cx)` 刷新表格。

## 提交批量取消请求前核对订单号

按组件文档，有稳定键的记录被筛选条件暂时隐藏时，清除筛选后可以恢复原来的选中状态。应用还得明确一个规则：隐藏的选中项是否参加这次操作？

先让「批量取消」只打印准备提交的 ID，不发送请求。仍用上面三笔订单，按以下顺序检查：

- **排序后**：输出的集合仍应是 `{101, 103}`，顺序无关。
- **只显示金额不低于 250 元的订单**：此时只看得见 101。若规定只处理可见项，提交名单就只有 101；若处理全部选中项，应明确提示「已选 2 条，其中 1 条被筛选隐藏」，并列出 101 和 103。
- **清除筛选**：101 和 103 都应重新可见并保持选中。再按 Esc 清空选择，提交名单也应清空。

确认窗口显示的订单号和最终提交的订单号要来自同一份名单。这样即使用户刚刚换过排序，也能在提交前看清具体要取消哪几笔。
