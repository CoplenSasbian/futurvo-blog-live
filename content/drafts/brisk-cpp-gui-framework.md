---
title: "用 Brisk 写 C++20 桌面界面，值得从 Qt 迁过去吗？"
date: 2026-12-26T07:10:00+08:00
summary: "Brisk 能用 C++ 把滑块、数值和文字绑定在一起。但给普通变量赋值，还得通知界面。用一个带重置按钮的设置页，看看改写 Qt 代码要做哪些事，闭源分发又要核对什么。"
tags:
  - C++
  - GUI
  - Brisk
  - 开源
  - 桌面应用
cover: /images/brisk-cpp-gui-framework/cover.svg
recommend: 66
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

## 哪些项目值得试

Brisk 仍处于 [beta 阶段](https://docs.brisklib.com/)，API 可能变化。如果是新写的 Windows、macOS 或 Linux 工具，团队已经用 C++20，想把 Flexbox 布局、样式和交互都留在 C++ 里，可以先做这一页。用 vcpkg 从源码构建，或按[预编译说明](https://docs.brisklib.com/getting_started/prebuilt_binaries/)配齐同一架构的 Brisk 和依赖包。

如果产品已经用了 QML、Qt WebEngine 或要同时交付移动版，先保留 Qt。这里按示例和源码比较写法，没有编译桌面程序，也没有数据证明改用 Brisk 会省内存或提高帧率。
