---
title: "GPUI Kit 1.1 做批量操作，表格排序后还能选对记录吗？"
date: 2026-12-26T07:00:00+08:00
summary: "在 GPUI Kit 的 5000 行在线示例里，Ctrl 和 Shift 都能多选。真正影响批量操作的是 row_key：不提供稳定标识，排序后选中的仍是原来的位置，那个位置可能已经是另一笔订单。"
tags:
  - Rust
  - GPUI
  - GPUI Kit
  - GUI
  - 开源
cover: /images/gpui-kit-1-0/cover.svg
recommend: 74
---

做一个批量处理订单的窗口，用户先选中两笔订单，再点表头按金额排序。工具栏还是显示「已选 2 条」，选中的却可能是另外两笔。

[GPUI Kit](https://gpui-kit.com/) 是 Longbridge 在 Zed 的 GPUI 上做的组件库，提供至少 75 个组件和基础件，包括表格、编辑器和可拖动的停靠面板。做批量操作时，有个容易漏掉的决定：让表格记住行号，还是记住订单号？

## 在 5000 行示例里试多选

我在 Windows 的 Edge 里打开了[官方 DataTable 演示](https://gpui-kit.com/gallery/?story=DataTable)。示例用模拟行情填表，顶部显示 `Rows: 5000`，左边的行号从 0 开始。

先点行号 1，再按住 Ctrl 点行号 3。两行变成浅蓝色，状态栏显示 `2 selected`。按 Esc 清空选择，重新点行号 1，这次按住 Shift 点行号 3，中间的行号 2 也选中了，状态栏变成 `3 selected`。

![GPUI Kit 在线表格实测截图：按住 Ctrl 选中第 1、3 号行，分别为 Fastly 和 Eaton，中间的 Shineco 未选](/images/gpui-kit-1-0/multi.png)

图中选中的是 Fastly 和 Eaton。这次只验证了 [WebAssembly 示例](https://gpui-kit.com/docs/webassembly/)的选行操作，5000 是示例数据条数，不是桌面版的性能上限。

## 排序后按记录找回选择

如果只是显示几行订单明细，用无状态的 [`Table`](https://gpui-kit.com/component/table/) 就够了。要虚拟滚动、调整列宽、排序和多选，用 [`DataTable`](https://gpui-kit.com/component/data-table/)，创建 `TableState` 时开 `.multiple(true)`。

默认按位置记选择。假如原来的第 1 号行是订单 A，排序后同一位置换成 B，按位置选中的就成了 B。要让选择跟着 A 走，在 `TableDelegate` 里实现 `row_key`。下面把[官方行情示例](https://github.com/longbridge/gpui-kit/blob/v1.1.0/crates/story/src/stories/data_table_story.rs)的股票换成订单，假设 `order.id` 是唯一且不变的 `u64`：

```rust
fn row_key(&self, row_ix: usize, _: &App) -> Option<SelectionKey> {
    self.orders.get(row_ix).map(|order| SelectionKey::from(order.id))
}
```

每条记录都要有键。排序逻辑仍由应用在 `perform_sort` 里处理；在它之外替换数据后，调用 `refresh(cx)`。按文档，带键的记录被筛选条件暂时隐藏时，清掉筛选还能看到它原来的选中状态。

准备把「批量取消」接到真实订单上时，先让按钮只打印将要提交的订单 ID。排序、筛选、清除筛选各做一次，比较 ID，不要只看条数。

## 接入 1.1 需要哪些包

按[发布记录](https://gpui-kit.com/releases/)，1.0 于 12 月 14 日发布。一周后的 1.1 增加了多选、标签拖动重排、可选的底部停靠区和带标签组件的 `accessibility_id`。

新项目按[安装说明](https://gpui-kit.com/docs/installation/)执行 `cargo add gpui-kit@1.1.0`，默认就带上匹配的 GPUI、`gpui-base`、`gpui-component` 和图标资源。要沿用自己的样式，可以只复用 Base 的焦点、选择和浮层行为；要允许 JavaScript 扩展在进程内绘制界面，再看 [gpui-shell](https://gpui-kit.com/shell/)，由宿主逐项授权。

Kit 采用 Apache-2.0 许可。[1.1.0 的依赖配置](https://github.com/longbridge/gpui-kit/blob/v1.1.0/Cargo.toml)中，默认后端仍是 GPUI 0.3.0，GPUI Fast 0.1.24 是可选项。1.x 的兼容承诺只覆盖 Kit 自己的公开接口。Kit 升级次版本时可能连带升级 GPUI，直接调用底层 API 的应用还要看变更说明。
