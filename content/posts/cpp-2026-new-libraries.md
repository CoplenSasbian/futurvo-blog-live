---
title: "2026 年做 C++ 界面，SDL3、Dear ImGui、Brisk 和 Slint 怎么选？"
date: 2026-12-26T11:00:00+08:00
summary: "给现有游戏加调试面板，SDL3 和 Dear ImGui 可以一起用。独立桌面程序要另选控件库，远程工具可能只要终端。用一段官方事件循环和一次计数按钮实测看清区别。"
tags:
  - C++
  - 开源
  - Brisk
  - Slint
  - Dear ImGui
  - 年度盘点
cover: /images/cpp-2026-new-libraries/cover.svg
recommend: 80
---

假设你在写一个模拟器，想加个暂停按钮。把它放在游戏画面上，和把它放进单独的设置窗口，是两种不同的需求。先问一句：**现在是谁在开窗口、收键盘输入、画下一帧？**

## 已有渲染循环，怎么加面板

如果项目已经用 [SDL3](https://github.com/libsdl-org/SDL) 管窗口、输入和音频，就让它继续管。暂停按钮和调试滑块可以交给 MIT 许可的 [Dear ImGui](https://github.com/ocornut/imgui)。两者能在同一个窗口里工作。

我在 Edge 里打开 [Dear ImGui 官方 Web 示例](https://www.dearimgui.com/webdemo/master/example_emscripten.html)，点了三次 `Button`，`counter` 从 0 变成 3。勾上 `Another Window`，画布里又出现一个能单独关闭的小窗。

![点击三次 Button 后，Dear ImGui 示例中的 counter 等于 3](/images/cpp-2026-new-libraries/counter.png)

这是旧版 Emscripten 演示的局部截图，用来看交互。它没跑下面的 SDL3 后端，窗口底部的帧率也不能代表桌面程序的性能。

看 [SDL3 + SDL_Renderer 的官方例程](https://github.com/ocornut/imgui/blob/master/examples/example_sdl3_sdlrenderer3/main.cpp)，就能知道按钮该写在哪：

1. `SDL_PollEvent` 取出事件，交给 `ImGui_ImplSDL3_ProcessEvent`。
2. 后端准备好新的一帧，调用 `ImGui::NewFrame()`。在面板里写 `if (ImGui::Button(paused ? "Resume" : "Pause")) paused = !paused;`，把 `paused` 保存在帧与帧之间。
3. `ImGui::Render()` 生成绘制数据，`ImGui_ImplSDLRenderer3_RenderDrawData` 画出面板，最后 `SDL_RenderPresent` 显示这一帧。

暂停时只停模拟计算，别把整个循环停掉，否则「继续」按钮也收不到点击。面板里能输文字的话，按 [Dear ImGui 的输入处理说明](https://github.com/ocornut/imgui/blob/master/docs/FAQ.md)检查 `io.WantCaptureKeyboard`，避免输入空格时触发游戏的暂停快捷键。

## 窗口还没写，先看界面放在哪

- **独立桌面程序**：希望布局、样式和值绑定都放进 C++20，试 [Brisk](https://brisklib.com/)。它还在 beta，闭源分发先核对[商业授权条件](https://brisklib.com/purchase/)。已有 Qt 6 的表单、菜单和快捷键都能用，就不必为一个新面板改写。
- **界面文件要单独维护**：[Slint](https://slint.dev/) 用 `.slint` 文件描述控件，C++ 接收回调。按[授权表](https://slint.dev/pricing)，Royalty-free 方案要求展示 `#MadeWithSlint`，不含嵌入式；个人项目还可核对 Individual 档的资格和设备数限制。
- **只想通过 SSH 看任务进度**：[FTXUI](https://github.com/ArthurSonzogni/FTXUI) 在终端里就能画列表和进度条，远程机器不必另开图形窗口。

如果连画面也要从头做，想直接画精灵、播声音，可以从 [SFML](https://www.sfml-dev.org/) 或 [raylib](https://www.raylib.com/) 的 2D 示例入手。已有窗口和输入处理，只缺跨图形 API 的渲染层，再看 [bgfx](https://github.com/bkaradzic/bgfx)。

## 面板卡顿时先测哪一段

先让面板重复显示同一份数据。如果这时流畅，恢复实时数据后才卡，就分别记录每帧解析、计算和写日志花了多少毫秒。

比如有 60 帧/秒的要求，一帧只有约 16.7 毫秒。假设其中 12 毫秒都在解析 JSON，哪怕把面板绘制从 2 毫秒减到 1 毫秒，也只省了 1 毫秒。这时更值得用同一份输入对比 [simdjson](https://simdjson.org/)，或者让能并行的计算通过 [oneTBB](https://github.com/uxlfoundation/oneTBB) 分批执行。

如果卡在日志，先分清是拼字符串还是等文件写完。[fmt](https://fmt.dev/) 处理前者，[spdlog](https://github.com/gabime/spdlog) 可以把写入放到后台。换界面库解决不了这两件事。
