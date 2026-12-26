---
title: "Rust egui 和 GPUI 怎么选：一份可跑的 demo 与公开实测"
date: 2026-12-26T06:40:00+08:00
summary: "egui 和 GPUI 都是 Rust 原生 GUI，但路线不同：egui 是立即模式，GPUI 是 GPU 加速的保留模式。把同一块重界面放进两个框架，内存和帧时间差多少？再对照 C++ 的 Qt、Dear ImGui、Slint，看看什么时候该选谁。"
tags:
  - Rust
  - GPUI
  - egui
  - C++
  - GUI
  - 性能
cover: /images/rust-egui-gpui-cpp-gui-demo/cover.svg
recommend: 86
---

Rust 写桌面界面，最近被问得最多的两个名字是 **egui** 和 **GPUI**。前者是立即模式，后者是 Zed 团队做的 GPU 加速保留模式框架。C++ 那边则是 Qt、Dear ImGui、Slint、wxWidgets 这些老面孔。

这次不靠“感觉流畅”下结论。下面引用两组公开实测，再给三个最小 demo：egui、GPUI、Qt。代码可以直接当起点，但性能数字要连同测试条件一起看。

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

## 最小 demo：egui

`Cargo.toml`：

```toml
[package]
name = "egui-counter"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = "0.31"
```

`src/main.rs`：

```rust
use eframe::egui;

#[derive(Default)]
struct Counter {
    name: String,
    count: u32,
}

impl eframe::App for Counter {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.text_edit_singleline(&mut self.name);
            if ui.button("Count").clicked() {
                self.count += 1;
            }
            ui.label(format!("{}: {}", self.name, self.count));
        });
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Counter",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(Counter::default()))),
    )
}
```

egui 的写法是“每帧把界面重新描述一遍”。状态就是普通 Rust 结构体，没有控件对象树，适合工具面板、调试界面、快速迭代。

## 最小 demo：GPUI

GPUI 0.3 的入口和 egui 不一样，它用 `gpui_platform::application()` 启动，视图实现 `Render`。下面是一个最小窗口：

```rust
use gpui::{
    App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

struct HelloWorld {
    text: SharedString,
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(0x505050))
            .size(px(500.0))
            .justify_center()
            .items_center()
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("Hello, {}!", self.text))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| HelloWorld { text: "World".into() }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
```

GPUI 是保留模式：视图只在状态变化时重绘，GPU 渲染，内存更省。代价是生态比 egui 新，很多控件要自己搭，跨平台细节也要自己踩。

## 最小 demo：C++ Qt

```cpp
#include <QApplication>
#include <QFormLayout>
#include <QLabel>
#include <QLineEdit>
#include <QPushButton>

int main(int argc, char *argv[]) {
    QApplication app(argc, argv);
    QWidget window;
    window.setWindowTitle("Counter");

    auto *name = new QLineEdit("Ada");
    auto *button = new QPushButton("Count");
    auto *label = new QLabel("Ada: 0");
    auto *form = new QFormLayout(&window);
    form->addRow("Name", name);
    form->addRow(button, label);

    int count = 0;
    QObject::connect(button, &QPushButton::clicked, &window, [&] {
        label->setText(QString("%1: %2").arg(name->text()).arg(++count));
    });

    window.show();
    return app.exec();
}
```

Qt 是保留模式、控件对象树，适合大应用和需要原生观感的工具；代价是库大、许可要看清（LGPL 有义务，闭源商业项目通常要商业授权）。Dear ImGui 是立即模式，适合游戏内工具和调试面板；Slint 用声明式 UI 语言，适合想要现代界面又不想碰 QML 的项目。

## 怎么选

- **Rust 工具面板、调试界面、快速迭代**：egui。上手快，生态成熟，内存比 WebView 低很多。
- **Rust 桌面应用、重界面、追求低内存和高帧率**：GPUI。57.4 MB 的 RSS 很有吸引力，但要接受新生态和 shader 冷启动。
- **C++ 大应用、原生控件、团队熟悉 Qt**：Qt 6 Widgets。29 MB 的启动内存很稳。
- **C++ 游戏内工具、引擎调试面板**：Dear ImGui。立即模式天然贴合游戏循环。
- **C++ 想要声明式 UI、又不想上 Qt**：Slint。注意无显卡环境下内存会偏高，实际桌面 GPU 环境要重新测。
- **只想套网页**：webview 最省事，但 587 MB 的内存和 149 个依赖文件也是真金白银。

最后一句：**别拿不同机器、不同渲染后端、不同界面复杂度的数字直接排名。** 先确定你的界面有多重、目标平台有没有 GPU、能不能接受新生态，再用自己的 demo 跑一遍。
