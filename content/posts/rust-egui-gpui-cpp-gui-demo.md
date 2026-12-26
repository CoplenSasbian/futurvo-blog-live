---
title: "Rust egui 和 GPUI 怎么选：一份可跑的 demo 与公开实测"
date: 2026-12-26T12:00:00+08:00
summary: "egui 和 GPUI 都是 Rust 原生 GUI，但路线不同：egui 是立即模式，GPUI 是 GPU 加速的保留模式。先看同一块重界面的公开实测，再在本机用 egui、GPUI、Qt 各写一个 5000 行订单表格，带排序、状态筛选、行选中和详情面板，记录启动、内存、体积和截图，最后对照 C++ 的 Qt、Dear ImGui、Slint 看怎么选。"
tags:
  - Rust
  - GPUI
  - egui
  - C++
  - GUI
  - 性能
cover: /images/rust-egui-gpui-cpp-gui-demo/cover.svg
recommend: 92
---

Rust 写桌面界面，最近被问得最多的两个名字是 **egui** 和 **GPUI**。前者是立即模式，后者是 Zed 团队做的 GPU 加速保留模式框架。C++ 那边则是 Qt、Dear ImGui、Slint、wxWidgets 这些老面孔。

这次不靠“感觉流畅”下结论。下面先引用两组公开实测，再给三个在本机跑过的复杂 demo：egui、GPUI、Qt。它们都做一个 5000 行订单表格，带可点击表头排序、状态筛选、行选中、右侧详情和统计卡片。代码可以直接当起点，但性能数字要连同测试条件一起看。

## 先看一组同屏对比：egui vs GPUI

Minko Gechev 在 2026 年 12 月 9 日发了一篇 [Comparing egui and GPUI for a Desktop Music App](https://blog.mgechev.com/2026/12/09/gpui-vs-egui)。他把同一个“歌曲工作室”界面分别用 egui 0.31、GPUI 0.3、Tauri/React DOM 和 WebView canvas 实现。

测试界面不是空窗口：主波形、5 条立体声分轨、1440 根波形柱、实时电平表、移动播放头，再加 64 小节十六分音符的 tab 编辑器，1024 列、1536 个以上音符。环境是 Apple M1 Pro、1440×900 @2×、release 模式，10 轮轮转，每轮 120 帧，每个引擎共 1200 帧。

| 指标 | GPUI 0.3 | egui 0.31 | Tauri / React DOM |
| --- | ---: | ---: | ---: |
| 播放场景平均帧时间 | 0.79 ms | 0.90 ms | 16.59 ms |
| 播放场景 p99 | 1.18 ms | 1.85 ms | 18.25 ms |
| 快速编辑平均帧时间 | 0.87 ms | 0.78 ms | 3.47 ms（React Commit+Layout） |
| 快速编辑 p99 | 1.30 ms | 1.10 ms | 10.73 ms |
| 内存 RSS | 57.4 MB | 131.3 MB | 870.7 MB |
| 冷启动到首帧 | 96 ms（热） | 198 ms | 865 ms |

几个结论：

- **GPUI 更省内存**：57.4 MB，对比 egui 的 131.3 MB，差了约 2.3 倍；对比 React DOM 的 870.7 MB，差了约 15 倍。
- **播放场景 GPUI 略快**：0.79 ms 对 0.90 ms，两者都远低于 120 Hz 的 8.33 ms 预算。
- **快速编辑 egui 略快**：0.78 ms 对 0.87 ms，差距很小。
- **GPUI 冷启动有坑**：热启动 96 ms，但第一次未缓存 Metal shader 编译是 307 ms。
- 这是 Apple M1 Pro 上的 Metal/OpenGL 结果，不能直接当成 Windows 上的数字。

## C++ 这边：Qt、Dear ImGui、Slint 的内存

Codez Up 在 2026 年 12 月 24 日更新了一篇 [Best C++ GUI Frameworks: 7 Compared With Real Builds](https://codezup.com/c-gui-programming-desktop-applications/)。同一个“输入名字、点按钮计数”的小窗口，用七种 C++ 方案各写一遍，在 Ubuntu 26.04 ARM64、3 核、GCC 15、无显卡虚拟屏上构建和测量。

| 方案 | 程序大小 | 依赖库 | 启动后内存（PSS） |
| --- | ---: | ---: | ---: |
| Qt 6 Widgets | 67 KB | 59 个，79 MB | 29 MB |
| wxWidgets | 133 KB | 121 个，85 MB | 77 MB |
| GTK 4（gtkmm） | 67 KB | 129 个，91 MB | 215 MB |
| FLTK | 1.1 MB | 61 个，33 MB | 15 MB |
| Dear ImGui | 0.9 MB | 40 个，27 MB | 129 MB |
| Slint | 0.5 MB | 58 个，74 MB | 163 MB |
| webview | 67 KB | 149 个，258 MB | 587 MB |

这组数字有几个重要前提：

- 测试机**没有显卡**，OpenGL/Vulkan 由 CPU 软件渲染。一个空 OpenGL 窗口就占 110 MB，所以 Dear ImGui 的 129 MB 里大部分不是 ImGui 自己。
- GTK 4 换 `GSK_RENDERER=cairo` 后从 215 MB 降到 150 MB；Slint 换 `SLINT_BACKEND=winit-software` 后从 163 MB 降到 28 MB。
- FLTK 关掉 Wayland 和 Pango 后可以做到 6 MB，但会失去部分现代显示支持。
- 所以这张表适合看“相对量级”和“依赖有多重”，不适合拿 129 MB 去和 GPUI 的 57.4 MB 直接比。

## 复杂 demo 的共同界面

三个 demo 用同一份订单数据和同一套布局：

- 5000 行订单，字段是订单号、客户、状态、金额、日期。状态按固定规则生成：Pending 2500 行、Done 2000 行、Cancelled 500 行。
- 顶部是标题和 All / Pending / Done / Cancelled 四个筛选按钮；下面四张统计卡片显示总订单数、当前可见行数、选中订单和可见金额合计。
- 中间是表格，列头可点击排序，默认按金额降序；行可以点击选中，选中行高亮。
- 右侧是选中订单的详情、金额进度条和三种状态的分布条；底部状态栏显示当前行数、排序和选中项。

三个实现都只渲染可见行：egui 用 `egui_extras` 的 `TableBuilder`，GPUI 用 `uniform_list`，Qt 用 `QTableView` 配合 `QAbstractTableModel` 和 `QSortFilterProxyModel`。完整源码、压缩包和运行说明放在本站 [demos/rust-egui-gpui-cpp-gui-demo](/demos/rust-egui-gpui-cpp-gui-demo/README.md)，下面只摘录每个实现的关键部分；代码都是本次实际编译运行过的版本。

## egui：TableBuilder 虚拟化表格

`Cargo.toml`：

```toml
[package]
name = "egui-orders"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = "0.31"
egui_extras = "0.31"
```

排序和筛选只改 `view` 索引数组，不改原始订单：

```rust
fn rebuild_view(&mut self) {
    self.view = (0..self.orders.len())
        .filter(|&i| self.filter.matches(self.orders[i].status))
        .collect();
    let orders = &self.orders;
    let col = self.sort_col;
    let desc = self.sort_desc;
    self.view.sort_by(|&a, &b| {
        let oa = &orders[a];
        let ob = &orders[b];
        let ord = match col {
            SortCol::Id => oa.id.cmp(&ob.id),
            SortCol::Customer => oa.customer.cmp(&ob.customer),
            SortCol::Status => oa.status.label().cmp(ob.status.label()),
            SortCol::Amount => oa.amount.partial_cmp(&ob.amount).unwrap_or(std::cmp::Ordering::Equal),
            SortCol::Date => oa.date.cmp(&ob.date),
        };
        if desc { ord.reverse() } else { ord }
    });
}
```

表格用 `TableBuilder`，只对当前可见的行调用闭包；表头用 `selectable_label` 切换排序，`row.response().clicked()` 处理行选中：

```rust
egui::CentralPanel::default().show(ctx, |ui| {
    TableBuilder::new(ui)
        .striped(true)
        .sense(egui::Sense::click())
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(80.0))
        .column(Column::remainder().at_least(180.0))
        .column(Column::exact(110.0))
        .column(Column::exact(120.0))
        .column(Column::exact(120.0))
        .header(30.0, |mut header| {
            for col in [SortCol::Id, SortCol::Customer, SortCol::Status, SortCol::Amount, SortCol::Date] {
                header.col(|ui| {
                    let arrow = if sort_col == col {
                        if sort_desc { " ▼" } else { " ▲" }
                    } else {
                        ""
                    };
                    if ui.selectable_label(sort_col == col, format!("{}{}", col.label(), arrow)).clicked() {
                        header_clicked = Some(col);
                    }
                });
            }
        })
        .body(|body| {
            body.rows(28.0, view.len(), |mut row| {
                let idx = row.index();
                let order = &orders[view[idx]];
                row.set_selected(selected == Some(order.id));
                row.col(|ui| {
                    ui.label(order.id.to_string());
                });
                row.col(|ui| {
                    ui.label(&order.customer);
                });
                row.col(|ui| {
                    ui.colored_label(order.status.color(), order.status.label());
                });
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.monospace(format!("${:.2}", order.amount));
                    });
                });
                row.col(|ui| {
                    ui.label(&order.date);
                });
                if row.response().clicked() {
                    row_clicked = Some(order.id);
                }
            });
        });
});
```

完整源码：[egui-orders/src/main.rs](/demos/rust-egui-gpui-cpp-gui-demo/egui-orders/src/main.rs) · [egui-orders.zip](/demos/rust-egui-gpui-cpp-gui-demo/egui-orders.zip)

本次用 rustc 1.98.1、eframe 0.31.1 和 egui_extras 0.31.1 编译通过。

## GPUI：uniform_list 虚拟化表格

`Cargo.toml`：

```toml
[package]
name = "gpui-orders"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = "0.3.0"
gpui_platform = "0.3.0"
```

`uniform_list` 只渲染可见范围，行高固定为 28 像素；行点击用 `cx.listener` 改选中状态并 `cx.notify()` 重绘：

```rust
uniform_list(
    "orders",
    self.view.len(),
    cx.processor(|this, range: Range<usize>, _window, cx| {
        let mut items = Vec::with_capacity(range.len());
        for i in range {
            let order = &this.orders[this.view[i]];
            let id = order.id;
            let selected = this.selected == Some(id);
            let bg = if selected {
                rgb(0x1d4ed8)
            } else if i % 2 == 0 {
                rgb(0x1f1f23)
            } else {
                rgb(0x18181b)
            };
            items.push(
                div()
                    .id(i)
                    .flex()
                    .flex_row()
                    .items_center()
                    .w_full()
                    .h(px(28.0))
                    .px_2()
                    .bg(bg)
                    .cursor_pointer()
                    .border_b_1()
                    .border_color(rgb(0x27272a))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = Some(id);
                        cx.notify();
                    }))
                    .child(cell(order.id.to_string(), 80.0))
                    .child(cell(order.customer.clone(), 220.0))
                    .child(div().w(px(110.0)).px_1().text_color(order.status.color()).child(order.status.label()))
                    .child(div().w(px(120.0)).px_1().text_right().child(format!("${:.2}", order.amount)))
                    .child(div().w(px(120.0)).px_1().child(order.date.clone())),
            );
        }
        items
    }),
)
.size_full()
.track_scroll(&self.scroll_handle)
```

完整源码：[gpui-orders/src/main.rs](/demos/rust-egui-gpui-cpp-gui-demo/gpui-orders/src/main.rs) · [gpui-orders.zip](/demos/rust-egui-gpui-cpp-gui-demo/gpui-orders.zip)

筛选按钮和表头也是带 `on_click` 的 `div`，右侧详情和统计卡片直接由当前状态计算。GPUI 0.3 没有内置文本输入框，这个 demo 用四个状态按钮筛选，没有做搜索框。

本次用 rustc 1.101.0 编译通过。rustc 1.98.1 会在 `gpui` 0.3.0 里报 `E0658`：`std::mem::DropGuard` 还是 unstable 特性。先用 `rustup toolchain install 1.101.0` 装新工具链，再用 `cargo +1.101.0 run --release`。

## Qt：QTableView 加 QSortFilterProxyModel

`CMakeLists.txt`：

```cmake
cmake_minimum_required(VERSION 3.21)
project(qt-orders LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 REQUIRED COMPONENTS Widgets)

qt_add_executable(qt-orders WIN32 main.cpp)
target_link_libraries(qt-orders PRIVATE Qt6::Widgets)
```

`OrderModel` 保存 5000 行原始数据，`OrderFilterProxy` 负责状态筛选和按列排序；`lessThan` 用 `Qt::UserRole` 取原始值比较：

```cpp
bool filterAcceptsRow(int sourceRow, const QModelIndex &) const override {
    if (m_status < 0) return true;
    auto *model = static_cast<OrderModel *>(sourceModel());
    return model && model->orderAt(sourceRow).status == m_status;
}
bool lessThan(const QModelIndex &left, const QModelIndex &right) const override {
    const QVariant l = sourceModel()->data(left, Qt::UserRole);
    const QVariant r = sourceModel()->data(right, Qt::UserRole);
    if (l.typeId() == QMetaType::Double) return l.toDouble() < r.toDouble();
    if (l.typeId() == QMetaType::Int) return l.toInt() < r.toInt();
    return l.toString() < r.toString();
}
```

`QTableView` 默认只绘制可见单元格；打开排序和整行选中后，5000 行不需要自己写虚拟滚动：

```cpp
m_table->setModel(m_proxy);
m_table->setSortingEnabled(true);
m_table->sortByColumn(OrderModel::Amount, Qt::DescendingOrder);
m_table->setSelectionBehavior(QAbstractItemView::SelectRows);
m_table->setSelectionMode(QAbstractItemView::SingleSelection);
m_table->setAlternatingRowColors(true);
m_table->verticalHeader()->setVisible(false);
m_table->verticalHeader()->setDefaultSectionSize(28);
m_table->horizontalHeader()->setHighlightSections(false);
m_table->horizontalHeader()->setStretchLastSection(true);
m_table->setColumnWidth(OrderModel::Id, 80);
m_table->setColumnWidth(OrderModel::Customer, 220);
m_table->setColumnWidth(OrderModel::Status, 110);
m_table->setColumnWidth(OrderModel::Amount, 120);
m_table->setColumnWidth(OrderModel::Date, 120);
```

完整源码：[qt-orders/main.cpp](/demos/rust-egui-gpui-cpp-gui-demo/qt-orders/main.cpp) · [qt-orders.zip](/demos/rust-egui-gpui-cpp-gui-demo/qt-orders.zip) · [README.md](/demos/rust-egui-gpui-cpp-gui-demo/README.md)

把 `main.cpp` 和 `CMakeLists.txt` 放在同一目录，在已加载 MSVC 环境的终端里执行：

```sh
cmake -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="<Qt 安装目录>/6.8.1/msvc2022_64" -S . -B build
cmake --build build
```

本次用 Qt 6.8.1 msvc2022_64、MSVC 19.44.35230、CMake 3.29.3 和 Ninja 1.12.0 编译通过。运行时还需要 Qt 的 DLL 和平台插件；直接双击 `build/qt-orders.exe` 前，可以先用 `windeployqt` 收集运行文件。

## 本机实测：5000 行订单表格

测试环境：Windows 11 专业版 Insider Preview 26H2（Build 26340）、AMD Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存、NVIDIA GeForce RTX 3080 Ti（驱动 32.0.16.2147）。

版本：egui 用 eframe 0.31.1、egui_extras 0.31.1（egui 0.31.1、glow 0.16.0、winit 0.30.13）和 rustc 1.98.1；GPUI 用 gpui 0.3.0、gpui_platform 0.3.0 和 rustc 1.101.0；Qt 用 6.8.1 msvc2022_64、MSVC 19.44.35230、CMake 3.29.3、Ninja 1.12.0。

方法：三个程序都用 release 构建。每个 exe 连续启动 3 次，从启动进程到主窗口句柄出现计时（10 ms 轮询）；窗口出现 3 秒后读工作集和私有内存；再空闲 10 秒，用进程 CPU 时间增量算单核占用。工作集是进程当前驻留的物理内存，私有内存是进程独占的提交内存，两者都不含 GPU 显存。体积先看可执行文件大小，Qt 另算 `windeployqt` 收集的运行文件。截图是启动后的默认状态：按 Amount 降序，选中第一行 #5989。

| 指标 | egui 0.31.1 | GPUI 0.3.0 | Qt 6.8.1 Widgets |
| --- | ---: | ---: | ---: |
| 窗口内容 | 5000 行订单表格 | 5000 行订单表格 | 5000 行订单表格 |
| 窗口尺寸（含边框和标题栏） | 1196 × 799 | 1196 × 799 | 1196 × 799 |
| 可执行文件 | 4.7 MB（4,919,808 字节） | 12.4 MB（12,957,696 字节） | 78 KB（79,360 字节） |
| 运行时文件合计 | 单个 exe（不含系统组件） | 单个 exe（不含系统组件） | 45.79 MB（windeployqt 收集 18 个文件） |
| 启动到窗口出现（3 次） | 190.4 / 143.6 / 143.3 ms | 416.3 / 341.9 / 345.7 ms | 249.3 / 153.4 / 157.4 ms |
| 启动到窗口出现（中位） | 143.6 ms | 345.7 ms | 157.4 ms |
| 工作集（3 次中位） | 79.2 MB | 59.3 MB | 39.3 MB |
| 私有内存（3 次中位） | 83.5 MB | 73.1 MB | 12.1 MB |
| 线程数 | 14 | 31–32 | 10 |
| 空闲 10 秒 CPU（单核） | 0% | 1.25%–1.72% | 0% |
| Release 构建耗时 | 34.3 s（依赖已下载） | 76.8 s（依赖已下载） | 2.7 s（增量重编，不含首次 CMake 配置） |

几个限制：

- GPUI 0.3.0 在 rustc 1.98.1 上编译失败，报 `E0658`：`std::mem::DropGuard` 还是 unstable 特性。装 rustc 1.101.0 后编译通过。egui 和 Qt 用 1.98.1 就能编译。
- Qt 的 78 KB 只是 exe。`windeployqt --release --no-translations --no-system-d3d-compiler --no-opengl-sw` 收集了 Qt6Core、Qt6Gui、Qt6Widgets、Qt6Network、平台插件等 18 个文件，共 45.79 MB，其中 `dxcompiler.dll` 一个就占 20.36 MB。只拷 exe 到别的机器上跑不起来。
- 三个 demo 的界面、数据和布局相同，但渲染后端不同：egui 走 glow/OpenGL，GPUI 走 D3D11，Qt 走 Widgets。这些数字只说明这三个实现在这台机器上的表现，不能拿来给框架排名，也不能和前面音乐应用、无显卡环境的数字直接对比。
- 空闲 10 秒里，GPUI 仍有 1.25%–1.72% 的单核 CPU 占用，egui 和 Qt 为 0%。这次没有进一步区分 GPUI 的占用来自重绘、动画还是后台线程。
- 首次启动时 egui 和 GPUI 的工作集分别约 136 MB 和 66 MB，后续 3 次稳定在表中数值；Qt 首次约 41 MB，与后续接近。首次启动可能包含着色器或驱动缓存初始化。表中取连续 3 次启动的数据。
- 这次只测了启动、内存、体积和空闲 CPU，没有测滚动、排序、筛选时的帧时间或操作延迟。

![egui 0.31.1 的 5000 行订单表格](/images/rust-egui-gpui-cpp-gui-demo/egui-orders.png)

*本机运行截图。egui 0.31.1 的订单表格，默认按 Amount 降序，选中第一行 #5989。*

![GPUI 0.3.0 的 5000 行订单表格](/images/rust-egui-gpui-cpp-gui-demo/gpui-orders.png)

*本机运行截图。GPUI 0.3.0 的同一套订单表格，默认按 Amount 降序，选中第一行 #5989。*

![Qt 6.8.1 Widgets 的 5000 行订单表格](/images/rust-egui-gpui-cpp-gui-demo/qt-orders.png)

*本机运行截图。Qt 6.8.1 Widgets 的同一套订单表格，默认按 Amount 降序，选中第一行 #5989。*

## 怎么选

- **Rust 工具面板、调试界面、快速迭代**：egui。上手快，生态成熟，内存比 WebView 低很多。
- **Rust 桌面应用、重界面、追求低内存和高帧率**：GPUI。57.4 MB 的 RSS 很有吸引力，但要接受新生态和 shader 冷启动。
- **C++ 大应用、原生控件、团队熟悉 Qt**：Qt 6 Widgets。29 MB 的启动内存很稳。
- **C++ 游戏内工具、引擎调试面板**：Dear ImGui。立即模式天然贴合游戏循环。
- **C++ 想要声明式 UI、又不想上 Qt**：Slint。注意无显卡环境下内存会偏高，实际桌面 GPU 环境要重新测。
- **只想套网页**：webview 最省事，但 587 MB 的内存和 149 个依赖文件也是真金白银。

最后一句：**别拿不同机器、不同渲染后端、不同界面复杂度的数字直接排名。** 先确定你的界面有多重、目标平台有没有 GPU、能不能接受新生态，再用自己的 demo 跑一遍。
