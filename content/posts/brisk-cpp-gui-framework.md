---
title: "Brisk：C++20 的新 GUI 框架，值绑定 + CSS 样式，能替代 Qt 吗？"
date: 2026-12-26T07:10:00+08:00
summary: "Brisk 是一个 C++20 跨平台 GUI 框架，主打声明式 UI、值绑定、CSS Flexbox 布局和样式表，支持 Metal/Vulkan/OpenGL/D3D。它想解决 C++ 写界面样板代码多的问题，但 GPLv2+ 许可和 beta 状态决定了它现在更适合评估，不适合无脑替换 Qt。"
tags:
  - C++
  - GUI
  - Brisk
  - 开源
  - 桌面应用
cover: /images/brisk-cpp-gui-framework/cover.svg
recommend: 66
---

C++ 写 GUI 一直有个尴尬：Qt 很稳但重，Dear ImGui 很轻但只适合工具面板，原生 Win32/GTK 写起来又啰嗦。最近冒出来的 **Brisk** 想走另一条路：**用现代 C++20 写声明式 UI，带值绑定和 CSS 样式。**

## Brisk 是什么

[Brisk](https://brisklib.com/) 是一个跨平台 C++ GUI 框架，官方文档说它最初是为一个商业项目开发的，后来开源。它要求 C++20 编译器，用 vcpkg 管理依赖，也提供预编译二进制。目前支持 macOS、Linux、Windows，计划扩展到移动端。

它的核心卖点：

- **声明式 C++ UI**：不用 QML、不用单独 UI 文件，直接写 C++ 组件树。
- **值绑定**：`Property` / `Value` 抽象，普通 C++ 变量、`std::string`、自定义类型都能绑定；支持转换、动态输入、多线程和自定义调度。
- **CSS Flexbox 布局**：`gapColumn`、`padding`、`width` 这些属性直接写在组件上。
- **样式表**：支持 `classes` 和 CSS 样式，自带浅色/深色主题。
- **硬件加速**：Metal、Vulkan、OpenGL、D3D12、D3D11。
- **其他**：拖放、国际化、JSON 序列化、OpenType 字体、剪贴板、系统对话框、多线程。

## 代码长什么样

官方文档给的 Slider 例子很能说明风格：

```cpp
Rc<Widget> makeSlider(float &value) {
    return rcnew HLayout {
        rcnew Slider {
            value = Value { &value },
            minimum = 0.f,
            maximum = 100.f,
            width = 250_px,
            hintFormatter = "x={:.1f}",
            borderColor = 0x00e1f6_rgb,
        },
        gapColumn = 10_px,
        rcnew Text {
            text = Value { &value }.transform([](float v) {
                return fmt::format("Value: {:.1f}", v);
            }),
        },
    };
}
```

没有代码生成，没有 Q_OBJECT 宏，也没有单独的 .ui 文件。状态变了，绑定自动更新界面。这个方向确实比传统 C++ GUI 写起来舒服。

## 能替代 Qt 吗

现在还不能直接说“替代”。

- **许可**：Brisk 是 GPLv2+，闭源商业应用需要买商业授权。Qt 是 LGPL + 商业授权，两者都不是“随便闭源用”。
- **成熟度**：Brisk 官网自己标注还在 beta，持续加功能。Qt 的生态、文档、第三方库、招聘市场都成熟得多。
- **生态**：Qt 有 QML、Qt Quick、Qt WebEngine、Qt Creator、大量现成控件；Brisk 目前更像一个框架核心，周边还在长。
- **平台**：Brisk 支持 macOS/Linux/Windows，但移动端还在计划中；Qt 覆盖更广。
- **性能**：Brisk 用硬件加速，理论上不差，但公开的独立 benchmark 还少，不能只看官网宣传。

## 适合谁看

- **C++ 团队想试声明式 UI**：Brisk 的值绑定和 CSS 样式值得评估，尤其是已经用 C++20 的项目。
- **做闭源商业软件**：先算商业授权成本，再和 Qt 对比。
- **做小工具/内部工具**：Dear ImGui、FLTK 可能更轻；Brisk 的组件和样式系统对简单窗口未必划算。
- **要稳定交付**：Qt 仍然是更稳的选择，Brisk 适合做原型或非关键项目。

一句话：**Brisk 给 C++ GUI 带来了现代声明式写法，但 2026 年的它更像“值得关注的挑战者”，不是“Qt 杀手”。**
