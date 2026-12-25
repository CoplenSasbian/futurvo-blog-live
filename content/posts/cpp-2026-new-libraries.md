---
title: "C++ 2026 新库盘点：Brisk、Slint、Dear ImGui、SDL3 怎么选"
date: 2026-12-26T08:20:00+08:00
summary: "C++ 的库生态很老，但 2026 年也有新面孔：Brisk 用 C++20 做声明式 UI 和值绑定，Slint 用声明式语言，Dear ImGui 继续统治游戏内工具，SDL3 补上现代跨平台能力。按场景选，比追新更重要。"
tags:
  - C++
  - 开源
  - Brisk
  - Slint
  - Dear ImGui
  - 年度盘点
cover: /images/cpp-2026-new-libraries/cover.svg
recommend: 66
---

C++ 的库不像 Rust 那样“新”，但 2026 年还是有几个值得关注的方向。

## GUI

- **[Brisk](https://brisklib.com/)**：C++20 跨平台 GUI 框架，声明式 UI、值绑定、CSS Flexbox、样式表，支持 Metal/Vulkan/OpenGL/D3D。GPLv2+，闭源商业需要授权。适合想试现代 C++ UI 写法的团队。
- **[Slint](https://slint.dev/)**：用声明式 UI 语言描述界面，C++/Rust/JS 都能接。适合想要现代界面、又不想碰 QML 的项目。注意桌面端免费版要求显示 Slint 徽标，否则要商业授权。
- **[Dear ImGui](https://github.com/ocornut/imgui)**：立即模式 GUI，游戏内工具、引擎调试面板的事实标准。MIT，轻量，和游戏循环天然契合。
- **[FTXUI](https://github.com/ArthurSonzogni/FTXUI)**：C++ 终端 UI 库，适合 TUI 工具和 CLI 仪表盘。

## 媒体 / 游戏

- **[SDL3](https://github.com/libsdl-org/SDL)**：SDL 的新大版本，跨平台窗口、输入、音频、GPU 等。游戏和模拟器的底层常客。
- **[bgfx](https://github.com/bkaradzic/bgfx)**：跨平台渲染库，支持多种图形 API。
- **[SFML](https://www.sfml-dev.org/)**：更上层的多媒体/游戏库，适合 2D 和小型项目。
- **[raylib](https://www.raylib.com/)**：极简游戏库，学习和小工具很舒服。

## 数据 / 基础设施

- **[simdjson](https://simdjson.org/)**：用 SIMD 加速 JSON 解析，GB/s 级别，适合日志、API 网关等高频 JSON 场景。
- **[oneTBB](https://github.com/uxlfoundation/oneTBB)**：Intel 的线程构建块，任务并行库，适合 CPU 密集型应用。
- **[fmt](https://fmt.dev/)**：现代 C++ 格式化库，很多项目拿它替代 iostream/printf。
- **[spdlog](https://github.com/gabime/spdlog)**：基于 fmt 的快速日志库，异步、header-only 可选。

## 怎么选

- **C++ 大应用、要原生控件**：Qt 6 仍然最稳。
- **想试声明式 C++ UI**：Brisk 或 Slint。
- **游戏内工具/调试面板**：Dear ImGui。
- **终端工具**：FTXUI。
- **游戏/多媒体底层**：SDL3、bgfx、SFML、raylib 按层级选。
- **高频 JSON/并行/日志**：simdjson、oneTBB、fmt、spdlog。

一句话：**C++ 2026 不是“新库取代老库”，而是每个场景都有了更现代的备选。**
