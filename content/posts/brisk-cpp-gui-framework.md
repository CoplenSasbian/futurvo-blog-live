---
title: "用 Brisk 写 C++20 桌面界面，值得从 Qt 迁过去吗？"
date: 2026-12-26T11:40:00+08:00
summary: "Brisk 能用 C++ 把滑块、数值和文字绑定在一起。但给普通变量赋值，还得通知界面。用一个带重置按钮的设置页，看看改写 Qt 代码要做哪些事，闭源分发又要核对什么。"
tags:
  - C++
  - GUI
  - Brisk
  - 开源
  - 桌面应用
cover: /images/brisk-cpp-gui-framework/cover.svg
recommend: 84
---

如果现有的 Qt 设置页只有一个滑块、一行读数和一个「恢复默认」按钮，我不会为了少写一个槽函数就把它换掉。新项目倒值得用 [Brisk](https://brisklib.com/) 写一遍。最能看出区别的是按下「恢复默认」之后，滑块和读数会不会一起回去。

## 让滑块和文字共用一个值

[Brisk 的官方示例](https://docs.brisklib.com/about/)把布局、控件和绑定都写在 C++ 里，不另写界面文件。下面保留它的滑块和读数，参数改名为 `level`，以免和控件的 `value` 属性混淆。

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

`HLayout` 把两个控件横排，中间留 10 像素。拖到 75 时，滑块把值写回 `level`，旁边的 `Text` 把同一个值格式化成 `Value: 75.0`。显示精度写在文字绑定里，不用为读数再存一个字符串。

## 重置按钮还要通知谁

假设默认值是 50。在按钮回调里只写 `level = 50.f;`，普通 `float` 不会自己发通知。按 [Brisk 的绑定文档](https://docs.brisklib.com/basic/binding/)，可以在界面线程这样写：

```cpp
level = 50.f;
bindings->notify(&level);
```

![滑块经过绑定写入时会发通知，直接重置普通变量要补一次通知，才能同步更新两个控件](/images/brisk-cpp-gui-framework/binding.svg)

这段代码有个前提：`level` 的地址已经登记在绑定系统里，而且控件使用它期间，地址一直有效。可以把它放在组件里；单独管理的数据可用 `BindingRegistration` 登记，登记对象和数据一起销毁。也可以用会自动通知的 `Property`。别把构建界面时的临时局部变量传进去。

如果原来的 Qt 项目用了[属性绑定](https://doc.qt.io/qt-6/bindableproperties.html)，迁移时别只改控件。加载配置、恢复默认、后台同步都可能改值，要逐个检查界面有没有跟着更新。

## 闭源分发要核对两份说明

[Brisk 源码头部](https://github.com/brisklib/brisk/blob/main/include/brisk/core/Binding.hpp)和开发文档写的是 GPLv2 或后续版本，官网[授权页](https://brisklib.com/purchase/)列的是 GPLv3，另有商业授权。商业方案里的 Free 档允许年总收入低于 2 万欧元时免费商用，Studio 档的年收入上限是 25 万欧元。准备闭源分发，先拿要用的版本和实际收入条件向项目方确认适用协议，别只看价目表。

[Qt 的 LGPL 说明](https://www.qt.io/development/open-source-lgpl-obligations)允许符合条件的应用保留闭源，但要逐项确认所用模块的许可，并满足用户替换或重新链接库等要求。原来能按 LGPL 分发，换到 Brisk 后不能直接沿用这套做法。

## 本机实测：滑块、读数和重置

测试环境：Windows 11 专业版 Insider Preview 26H2（Build 26340）、AMD Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存、NVIDIA GeForce RTX 3080 Ti（驱动 32.0.16.2147）。

版本：Brisk v0.11.0 预编译包 `Brisk-Prebuilt-v0.11.0-x64-windows-static-md` 和依赖包 `Brisk-Dependencies-bed3ecd3-x64-windows-static-md`，MSVC 19.44.35230、CMake 3.29.3、Ninja 1.12.0。

demo 只有一个 0–100 的滑块、一个绑定到同一个 `float` 的读数，以及「Reset to 50」「Set to 75」两个按钮。点击「Set to 75」后，滑块位置和读数同时变成 75.0；点击「Reset to 50」后，两者一起回到 50.0。这说明 `bindings->notify(&m_level)` 确实把普通 `float` 的改动同步到了两个控件。

![Brisk 滑块演示：点击 Set to 75 后，滑块和读数同时变为 75.0](/images/brisk-cpp-gui-framework/brisk-slider-75.png)

*本机运行截图。点击 Set to 75 后，滑块位置和读数同时变为 75.0。*

![Brisk 滑块演示：点击 Reset to 50 后，滑块和读数回到 50.0](/images/brisk-cpp-gui-framework/brisk-slider-50.png)

*本机运行截图。点击 Reset to 50 后，滑块和读数回到 50.0。*

| 指标 | Brisk v0.11.0 滑块 demo |
| --- | ---: |
| 可执行文件 | 17.2 MB（18,010,112 字节） |
| Release 构建耗时 | 13.9 s（配置 3.3 s + 编译链接，预编译包和依赖已下载） |
| 启动到窗口出现（3 次） | 383.4 / 308.2 / 301.3 ms，中位 308.2 ms |
| 工作集（3 次中位） | 77.0 MB |
| 私有内存（3 次中位） | 87.0 MB |
| 线程数 | 20 |
| 空闲 10 秒 CPU（单核） | 6.25%–9.84%，中位 7.97% |

几个限制：

- 这是一个只有滑块、读数和两个按钮的小窗口，不是重界面；这些数字只说明这个 demo 在这台机器上的表现，不能拿来给 Brisk 和 Qt 排名。
- 空闲 10 秒里 Brisk 仍有 6.25%–9.84% 的单核 CPU 占用，比前面 egui、Qt 的 0% 高。这次没有进一步区分它来自持续重绘、动画还是后台线程。
- 这次没有测帧率，也没有和 Qt 做同条件对比；不能据此说 Brisk 更省内存或更快。

完整源码：[brisk-slider-demo/main.cpp](/demos/brisk-slider-demo/main.cpp) · [brisk-slider-demo.zip](/demos/brisk-slider-demo/brisk-slider-demo.zip) · [README.md](/demos/brisk-slider-demo/README.md)

## 哪些项目值得试

Brisk 仍处于 [beta 阶段](https://docs.brisklib.com/)，API 可能变化。如果是新写的 Windows、macOS 或 Linux 工具，团队已经用 C++20，想把 Flexbox 布局、样式和交互都留在 C++ 里，可以先做这一页。用 vcpkg 从源码构建，或按[预编译说明](https://docs.brisklib.com/getting_started/prebuilt_binaries/)配齐同一架构的 Brisk 和依赖包。

如果产品已经用了 QML、Qt WebEngine 或要同时交付移动版，先保留 Qt。这次编译并运行了一个滑块 demo，数据和截图见上；它只能说明这个 demo 能跑，不能证明改用 Brisk 会省内存或提高帧率。
