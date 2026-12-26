---
title: "C++ 游戏面板和桌面设置页怎么选 SDL3、Dear ImGui、Brisk 和 Slint？"
date: 2026-12-26T11:00:00+08:00
summary: "用模拟器的暂停面板和独立设置页区分窗口、渲染、控件与布局。已有 SDL3 循环可以接 Dear ImGui；新写桌面工具还要看界面文件、数据绑定和分发许可。"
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

给正在运行的 C++ 模拟器加一个「暂停」按钮，可以沿用它的窗口和绘制循环。如果要另写一个启动器，让用户选文件、调音量、保存设置，就得从创建窗口和排列表单开始。这两项工作需要的库不一样。

## 区分窗口、渲染、控件和布局

从用户点击「暂停」到屏幕显示「继续」，可以把工作分成四部分：

| 要解决的问题 | 在暂停面板里做什么 | 可以交给谁 |
| --- | --- | --- |
| 平台和输入 | 创建窗口，接收鼠标、键盘和关闭事件 | [SDL3](https://github.com/libsdl-org/SDL)，它也能处理音频 |
| 控件 | 判断按钮有没有被按下，显示当前标签 | [Dear ImGui](https://github.com/ocornut/imgui) 的按钮 |
| 布局 | 安排按钮、滑块和读数，决定间距、对齐和尺寸 | Dear ImGui 的布局函数，或桌面框架的布局容器 |
| 渲染 | 把界面和模拟器画面画到窗口里 | 例如 SDL3 的 `SDL_Renderer` 配合 Dear ImGui 渲染后端 |

这四项不用各选一个库。已有 SDL3 窗口可以继续用，只把面板交给 Dear ImGui。要做一个以表单为主的应用，Brisk、Slint 或 Qt 能一起处理窗口、控件和布局，通常不用再给它们配一层 SDL3。

## 在 SDL3 窗口里加暂停按钮

Dear ImGui 采用 MIT 许可。它用的是立即模式：每次绘制界面时，程序按当前状态写出要显示的控件，并在同一段代码里处理这次交互。比如模拟器保存一个 `paused`，每帧都据此决定按钮该显示 `Pause` 还是 `Resume`。

已有 SDL3 工程可以对照 [SDL3 + SDL_Renderer 官方例程](https://github.com/ocornut/imgui/blob/master/examples/example_sdl3_sdlrenderer3/main.cpp)。例程用了两个后端：`imgui_impl_sdl3` 负责把 SDL 的输入交给 Dear ImGui，`imgui_impl_sdlrenderer3` 负责把绘制数据交给 SDL 渲染器。项目若用其他渲染 API，要相应更换渲染后端。

在循环外初始化 `bool paused = false;`，然后按这个顺序处理每一帧：

1. 用 `SDL_PollEvent` 取出事件，逐个交给 `ImGui_ImplSDL3_ProcessEvent`，应用照常处理退出请求。
2. 调用两个后端的 `NewFrame`，再调用 `ImGui::NewFrame()`。此时可以写下面的面板。
3. 根据 `paused` 决定是否推进模拟。即使暂停，也要继续处理输入、绘制当前画面和面板。
4. 调用 `ImGui::Render()` 生成绘制数据，用 `ImGui_ImplSDLRenderer3_RenderDrawData` 把面板画在模拟器画面上，最后用 `SDL_RenderPresent` 显示这一帧。

```cpp
if (ImGui::Begin("Simulation")) {
    if (ImGui::Button(paused ? "Resume" : "Pause")) paused = !paused;
}
ImGui::End();
```

点击 `Pause` 后，下一帧应该显示 `Resume`，再点一次就能继续。如果按钮总是显示 `Pause`，先检查 `paused` 有没有在每帧开始时被重置。如果连 `Resume` 都点不了，检查暂停分支有没有连事件循环一起停掉。

若面板里还有文本框，按 [Dear ImGui 输入处理说明](https://github.com/ocornut/imgui/blob/master/docs/FAQ.md)检查 `io.WantCaptureKeyboard`。键盘事件仍要交给 Dear ImGui；当它需要键盘输入时，模拟器就不要再把空格当成暂停快捷键。

### 在浏览器里试计数和开关窗口

不搭建工程也能试交互。我在 Edge 里打开 [Dear ImGui 官方 Web 示例](https://www.dearimgui.com/webdemo/master/example_emscripten.html)，点三次 `Button`，`counter` 从 0 变成 3。勾上 `Another Window`，画布里会出现一个能单独关闭的小窗。

![点击三次 Button 后，Dear ImGui 示例中的 counter 等于 3](/images/cpp-2026-new-libraries/counter.png)

这是旧版 Emscripten 演示的局部截图，用来观察计数如何在帧之间保留。这个示例没有跑上面的 SDL3 后端，窗口底部的帧率也不能代表桌面性能。

## 给独立设置页选布局和数据绑定

把音量滑块、读数和「恢复默认」按钮放在独立窗口里，先决定谁维护界面。以「点恢复默认后，读数和滑块一起回到 50」为例：

- **布局也写在 C++ 里**：用 [Brisk](https://brisklib.com/) 的布局容器排列控件，滑块和读数绑定到同一个值，按钮改值后通知界面。站内的 [C++20 设置页示例](/page/a4c8084a7c0e.html)附有源码和构建步骤。Brisk 还在 beta，闭源分发前要核对[商业授权条件](https://brisklib.com/purchase/)。
- **单独维护界面文件**：用 [Slint](https://slint.dev/) 的 `.slint` 文件描述控件和布局，让滑块和读数使用同一个属性，C++ 通过回调处理业务操作。按[授权表](https://slint.dev/pricing)，Royalty-free 方案要求展示 `#MadeWithSlint`，不含嵌入式；个人项目还可核对 Individual 档的资格和设备数限制。
- **已有 Qt 6 工程**：表单、菜单和快捷键都能复用，就沿用 Qt。只加一页设置，引入第二套窗口和事件处理代码会增加维护工作。

## 只需要画面或终端时怎么选

如果程序通过 SSH 使用，只要看任务列表和进度条，[FTXUI](https://github.com/ArthurSonzogni/FTXUI) 可以直接把界面画在终端里，远程机器不必另开图形窗口。

如果模拟器连画面也要从头写，想直接画精灵、播声音，可以从 [SFML](https://www.sfml-dev.org/) 或 [raylib](https://www.raylib.com/) 的 2D 示例入手。窗口和输入已经有了，只缺跨图形 API 的渲染层，再看 [bgfx](https://github.com/bkaradzic/bgfx)。这些绘图需求和按钮怎么排、设置怎么保存可以分开决定。

## 面板卡顿时分段计时

先让面板重复显示同一份数据，保留相同的行数和控件。如果这时流畅，恢复实时数据后才卡，就分别记录每帧解析、计算、绘制和写日志花了多少毫秒。

以 60 帧/秒为目标，一帧约有 16.7 毫秒。假设光解析 JSON 就花 12 毫秒，把面板绘制从 2 毫秒减到 1 毫秒，也只省了 1 毫秒。先拿同一份输入对比 [simdjson](https://simdjson.org/)，更容易判断优化解析能省多少时间。

如果耗时集中在互不依赖的计算，可以试 [oneTBB](https://github.com/uxlfoundation/oneTBB) 分批并行执行。日志慢则要分开测格式化和等待写盘的时间：[fmt](https://fmt.dev/) 处理字符串格式化，[spdlog](https://github.com/gabime/spdlog) 可以把写入放到后台。
