---
title: "用 Brisk 和 C++20 写桌面设置页，让滑块、读数和重置按钮联动"
date: 2026-12-26T11:40:00+08:00
summary: "在 Windows 上用 Brisk 预编译包编译一个设置页，分别用滑块和按钮修改同一个数值。结合本机实测、数据绑定和分发许可，判断现有 Qt 项目值不值得迁移。"
tags:
  - C++
  - GUI
  - Brisk
  - 开源
  - 桌面应用
cover: /images/brisk-cpp-gui-framework/cover.svg
recommend: 84
---

[Brisk](https://brisklib.com/) 是用 C++20 写 Windows、macOS 和 Linux 桌面程序的界面框架。它提供窗口、按钮、滑块等常用控件，控件怎么排列、用什么样式、读写哪些数据，都可以写在 C++ 里。用 Flexbox 布局时，指定排列方向、间距和对齐方式，容器就能安排子控件的位置，无需另写界面文件。

以音量设置为例，程序只需保存一个音量值。拖动滑块时，旁边的数字要跟着变；点「恢复默认」时，滑块和数字都要回到 50。让控件读写同一份数据，并在数据变化时更新显示，这就是这里要用的**数据绑定**。下面的示例只做界面联动，不控制系统音量。

## 在 Windows 上编译示例

下载 [brisk-slider-demo.zip](/demos/brisk-slider-demo/brisk-slider-demo.zip) 并解压。可以先看 [main.cpp](/demos/brisk-slider-demo/main.cpp) 和[构建说明 README.md](/demos/brisk-slider-demo/README.md)。示例用 CMake 查找 Brisk，链接 `brisk-widgets` 和 `brisk-executable`。

本次使用 MSVC 2022（19.44.35230）、CMake 3.29.3、Ninja 1.12.0。按[预编译包说明](https://docs.brisklib.com/getting_started/prebuilt_binaries/)准备以下两个包，分别解压到同一个 `brisk` 目录下的两个子目录。也可以用 vcpkg 从源码构建。

| Windows x64 用的包 | 解压目录 |
| --- | --- |
| `Brisk-Prebuilt-v0.11.0-x64-windows-static-md.tar.xz` | `brisk/prebuilt` |
| `Brisk-Dependencies-bed3ecd3-x64-windows-static-md.tar.xz` | `brisk/deps` |

打开已加载 MSVC x64 环境的开发者命令提示符（`cmd.exe`），进入示例里放 `CMakeLists.txt` 的目录。把下面三处 `<brisk>` 换成刚才的绝对路径，例如 `D:/brisk`，保留引号。

```bat
cmake -G Ninja -DCMAKE_BUILD_TYPE=Release ^
  -DCMAKE_PREFIX_PATH="<brisk>/prebuilt/lib/cmake" ^
  -DCMAKE_TOOLCHAIN_FILE="<brisk>/deps/scripts/buildsystems/vcpkg.cmake" ^
  -DVCPKG_INSTALLED_DIR="<brisk>/deps/installed" ^
  -DVCPKG_TARGET_TRIPLET=x64-windows-static-md ^
  -DVCPKG_HOST_TRIPLET=x64-windows-static-md ^
  -S . -B build
cmake --build build
```

如果配置时找不到 Brisk，检查 `prebuilt/lib/cmake` 是否存在；如果找不到工具链，检查 `deps/scripts/buildsystems/vcpkg.cmake`。解压时多出一层同名目录，就需要调整路径。两个包和两个 `TRIPLET` 参数都要对应 `x64-windows-static-md`。

构建后运行 `build` 目录里的 `brisk-slider-demo.exe`。窗口里有一个范围为 0–100 的滑块、一行读数和两个按钮。先拖动滑块，再分别点 `Set to 75` 和 `Reset to 50`，观察每次操作后滑块和读数是否一致。

## 把滑块和读数绑定到同一个变量

在完整示例里，`briskMain()` 创建 `GuiApplication`，再用 `createComponent<SliderDemo>()` 启动界面。`SliderDemo` 把初始值 `float m_level = 50.f;` 存成成员，`build()` 用 `VLayout` 从上到下排列标题、滑块和按钮。

单看滑块这一行，可以把它写成下面的函数，在 `build()` 里传入 `m_level`。这段写法取自 [Brisk 官方示例](https://docs.brisklib.com/about/)，参数改叫 `level`，便于区分 C++ 变量和滑块的 `value` 属性。

```cpp
Rc<Widget> makeSlider(float& level) {
    return rcnew HLayout{
        rcnew Slider{
            value = Value{ &level },
            minimum = 0.f, maximum = 100.f,
            width = 250_px,
            hintFormatter = "x={:.1f}",
            borderColor = 0x00e1f6_rgb,
        },
        gapColumn = 10_px,
        rcnew Text{
            text = Value{ &level }.transform([](float v) {
                return fmt::format("Value: {:.1f}", v);
            }),
        },
    };
}
```

`HLayout` 把滑块和文字横排，中间留 10 像素。`Value{ &level }` 把滑块和变量连起来，拖到 75 时，滑块会把 75 写回变量。`Text` 也从这个地址取值，经过 `transform` 格式化后显示 `Value: 75.0`。程序不用额外保存一份读数字符串。

## 让按钮改值后也能更新界面

拖动滑块会经过绑定系统，按钮回调里的 `level = 50.f;` 却只是一次普通的 C++ 赋值。`float` 不会自行通知控件。按 [Brisk 绑定文档](https://docs.brisklib.com/basic/binding/)，在界面线程把重置写成两步：

```cpp
level = 50.f;
bindings->notify(&level);
```

![滑块经过绑定写入时会发通知，直接重置普通变量要补一次通知，才能同步更新两个控件](/images/brisk-cpp-gui-framework/binding.svg)

这里的 `&level` 必须是登记过的地址，在控件使用它期间一直有效。示例把数据放在组件里，两个按钮改完成员都调用 `bindings->notify(&m_level)`。如果数据单独管理，可以用 `BindingRegistration` 登记，让登记对象和数据一起销毁；也可以改用能自动通知的 `Property`。不要把 `build()` 里退出函数就销毁的局部变量交给控件。

## 本机实测：滑块、读数和重置

测试环境：Windows 11 专业版 Insider Preview 26H2（Build 26340）、AMD Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存、NVIDIA GeForce RTX 3080 Ti（驱动 32.0.16.2147）。使用上面的 Brisk v0.11.0 预编译包和工具链。

点 `Set to 75` 后，滑块位置和读数一起变成 75.0。

![Brisk 滑块演示：点击 Set to 75 后，滑块和读数同时变为 75.0](/images/brisk-cpp-gui-framework/brisk-slider-75.png)

再点 `Reset to 50`，两者都回到 50.0。两次操作都由按钮直接修改 `m_level`，再通知绑定系统。

![Brisk 滑块演示：点击 Reset to 50 后，滑块和读数回到 50.0](/images/brisk-cpp-gui-framework/brisk-slider-50.png)

| 指标 | Brisk v0.11.0 滑块 demo |
| --- | ---: |
| 可执行文件 | 17.2 MB（18,010,112 字节） |
| Release 构建耗时 | 13.9 s（配置 3.3 s + 编译链接，预编译包和依赖已下载） |
| 启动到窗口出现（3 次） | 383.4 / 308.2 / 301.3 ms，中位 308.2 ms |
| 工作集（3 次中位） | 77.0 MB |
| 私有内存（3 次中位） | 87.0 MB |
| 线程数 | 20 |
| 空闲 10 秒 CPU（单核） | 6.25%–9.84%，中位 7.97% |

这次空闲 10 秒的单核 CPU 占用为 6.25%–9.84%。同机另测的 [egui 和 Qt 订单表格](/page/8032160c7e25.html) 在这一项都是 0%。两个示例的界面和工作量不同，这次也没区分占用来自持续重绘、动画还是后台线程。没有测帧率，不能用这个小窗口的结果判断 Brisk 和 Qt 谁更快、更省内存。

## 从 Qt 迁移要检查哪些地方

新写 C++20 桌面工具，想把布局、样式和交互放在一起，可以从这个设置页试起。Brisk 仍在 [beta 阶段](https://docs.brisklib.com/)，API 可能变化。已有 Qt 程序如果依赖 QML、Qt WebEngine，或还要交付移动版，我会先保留 Qt。

如果现有程序用了 [Qt 属性绑定](https://doc.qt.io/qt-6/bindableproperties.html)，迁移一页时要把每个写入点都试一遍。比如保存音量 75，重开设置页加载配置，确认滑块和文字都显示 75；再恢复默认，检查两处是否都回到 50。后台同步也会改值的项目，还要检查同步结果交回界面线程后有没有通知控件。

闭源分发前还要核对许可。[Brisk 源码头部](https://github.com/brisklib/brisk/blob/main/include/brisk/core/Binding.hpp)和开发文档写的是 GPLv2 或后续版本，官网[授权页](https://brisklib.com/purchase/)列的是 GPLv3，另有商业授权。商业方案的 Free 档允许年总收入低于 2 万欧元时免费商用，Studio 档的年收入上限是 25 万欧元。应按实际收入、使用版本和分发方式向项目方确认适用条款。

按 [Qt 的 LGPL 说明](https://www.qt.io/development/open-source-lgpl-obligations)，满足条件的应用可以保持闭源，前提包括核对各模块许可、满足用户替换或重新链接库等要求。原项目符合 Qt 的 LGPL 条件，迁到 Brisk 后也要重新判断分发方式。
