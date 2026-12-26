# 5000 行订单表格 demo

文章《Rust egui 和 GPUI 怎么选：一份可跑的 demo 与公开实测》配套源码。三个 demo 使用同一份订单数据和同一套界面：5000 行订单、可点击表头排序、状态筛选、行选中、右侧详情、统计卡片和状态分布条。

## egui-orders

需要 rustc 1.98.1 或更新版本。

```sh
cd egui-orders
cargo run --release
```

## gpui-orders

需要 rustc 1.101.0 或更新版本；rustc 1.98.1 会在 gpui 0.3.0 报 E0658（std::mem::DropGuard 未稳定）。

```sh
rustup toolchain install 1.101.0
cd gpui-orders
cargo +1.101.0 run --release
```

## qt-orders

需要 Qt 6.8.1 msvc2022_64、MSVC 2022、CMake 和 Ninja。在已加载 MSVC 环境的终端里执行：

```sh
cd qt-orders
cmake -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="<Qt 安装目录>/6.8.1/msvc2022_64" -S . -B build
cmake --build build
```

运行时需要 Qt 的 DLL 和平台插件，可以先用 `windeployqt` 收集运行文件。

## 实测环境

Windows 11 专业版 Insider Preview 26H2（Build 26340）、AMD Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存、NVIDIA GeForce RTX 3080 Ti（驱动 32.0.16.2147）。

实测数据见文章「本机实测：5000 行订单表格」一节。
