---
title: "PC 怎么玩 GTA VI：没有 PC 版，先这样玩"
date: 2026-12-23T16:30:00+08:00
summary: "GTA VI 已经发售，但 PC 版仍未公布。想在电脑上先玩？本文整理 Xbox 版资源准备方法，重点介绍开箱即用的 VODKA 与 C++ 重写的 larp-neo，并附可选图形启动器，帮你选一套顺手的方案。"
tags: ["游戏", "教程", "GTA", "VODKA", "larp-neo"]
cover: "/images/gta-vi-pc-guide/cover.jpg"
draft: false
pinned: false
---

2026 年 11 月 19 日，《GTA VI》正式发售——首发只有 PS5 和 Xbox Series X|S。PC 版仍无消息，守着电脑的玩家只能干看着？

好在社区动作很快。11 月 23 日，大葱哥 cyberleek 放出了 Xbox 版约 208 GB 的游戏资源，随后又补发了可执行文件。在社区开发者和 Claude 的参与下，多款 Windows 启动器陆续跑通了 GTA VI；经过一个多月迭代，部分方案已经能在画质或帧率上接近甚至超过 Xbox Series X。

目前我在用并推荐的是两套思路不同的方案：把帧率放在第一位的 **VODKA**，以及用 C++ 重写、更看重渲染正确性的 **larp-neo**。下面先准备共用的游戏文件，再分别看它们的定位、获取方式与实机体验；如果你最终选择 larp-neo，又想要图形界面，文中也会介绍一个可选的第三方启动器。

![GTA VI 上 PC 的两条路线：VODKA 与 larp-neo 方案对比](/images/gta-vi-pc-guide/overview-two-routes.png)

*左：VODKA v0.9.1 实机界面；右：larp-neo Test 15 核心信息。*

## 资源准备

不管最后选哪款启动器，游戏文件都是共用的。启动器不会附带游戏本体，需要自己准备约 208 GB 的完整 Xbox 游戏资源，以及 `game_scarlett_master.exe`。

### 下载链接

**Xbox 游戏资源（约 208 GB）**

- [迅雷网盘（游戏资源）](/go/gta-resource) — 提取码：`vtzf`
- 磁力链接：

```txt
magnet:?xt=urn:btih:465d6a0eac381e68ca77115f44f19f0c968b9590&dn=GTA6.Xbox.v1.0.2.1-CYBERLEEK
```

> 不保证资源的准确性、完整性或安全性，请自行判断并谨慎使用。

资源与可执行文件是分两次发布的。先检查游戏根目录，已有 `game_scarlett_master.exe` 就跳过下一项：

**可执行文件 `game_scarlett_master.exe`（资源包内没有时再下载）**

- [迅雷网盘（可执行文件）](/go/gta-executable) — 提取码：`i8ud`
- 下载后解压到游戏根目录，与资源文件放在同一目录。

![资源准备目录示意：游戏目录放完整 Xbox 资源和 game_scarlett_master.exe，启动器解压到独立目录](/images/gta-vi-pc-guide/resource-layout.png)

*目录以 VODKA 便携版为例：资源解压到游戏目录，启动器放另一个独立目录。使用 larp-neo 时，游戏目录同样指向这一处。*

## 启动器怎么选

`game_scarlett_master.exe` 是 Xbox 版可执行文件，在 Windows 下不能直接双击运行。启动器会用自定义加载器绕过 PE 格式的差异，通过 HLE 模拟 Xbox 专属 API，再用着色器转译器在 RDNA2 与 DXIL 之间搭桥，并辅以内存布局修补和 TLS 重定向。听上去复杂，实际使用只需要选对启动器。

拿不准从哪款开始，可以先去 [Portwatch VI](https://portwatch-vi.xyz/) 看一圈。它汇总了各个 GTA VI PC 移植项目的帧率、画质设置、显存内存占用和崩溃反馈，还能在「估算我的帧率」里填入自己的配置做预估。找到感兴趣的项目后，通常可以在对应仓库的 Releases 下载，按 README 的说明运行。

以 `larp-more-better` 为例：下载 `LarpMoreBetter-0.8.1.zip` 并解压到新文件夹，运行 `larp-launcher.exe`，选择游戏目录（包含 `MicrosoftGame.config` 或游戏可执行文件）和硬件预设后点 Play；进入游戏按 `F10` 打开设置。启动器与 F10 菜单共用 `lmb.toml`。

## 我目前在用的推荐： VODKA

VODKA 是我用过帧率比较高的一款，平均能到 25 FPS 以上；建议 12 GB 及以上显存和内存，8 GB 或 10 GB 显存可以先用 Xbox Series S 配置。它把兼容层、着色器转译和性能优化做进了一套便携目录，选好预设就能直接启动，适合把帧率放在第一位、不想自己折腾核心和运行库的人；不足是高级选项不少，部分画面增强依赖 NVIDIA 组件和首次联网下载。

### 下载与仓库

- 官网：[vodka.build](https://vodka.build/)
- Git 仓库（已迁移）：[VODKA Git 仓库](/go/vodka-repo)
- 官方 Releases：[skuza/vodka Releases](/go/vodka-releases)（建议进入页面选择最新发布版；本文实机演示为 `v0.9.1`）
- 便携下载（可能不是最新版本）：[vodka-win64.zip（迅雷网盘）](/go/vodka-portable) — 提取码：`kvu4`

**下载建议：** 优先从官方 Releases 选择最新发布版；如果原始下载源网络不好，再用上面的迅雷网盘便携包应急，网盘文件可能不是最新版本。请勿用来路不明的第三方包。

官方最低需求是 Windows 10/11 x64、支持 AVX2 的 x86-64-v3 处理器，以及至少 8 GB 显存的 NVIDIA RTX 或 AMD Radeon RX 6000 系列及以上显卡；AMD 支持仍是实验性的，建议优先使用 NVIDIA RTX。

### 需要配置的目录和运行库

| 项目 | 处理方式 |
| --- | --- |
| 启动器目录 | 把 `vodka-win64.zip` 解压到独立、可写、不要放在游戏目录里的文件夹，例如 `F:\GtaLauncher\voka`；确认 `vodka-launcher.exe` 与 `vodka.exe` 在同一个目录 |
| 游戏目录 | 打开后在 `SETTINGS → Launcher → Folders → Game` 选择包含 `game_scarlett_master.exe` 的文件夹，例如 `F:\GTA6v1.0.2.1-CYBERLEEK` |
| 其他路径 | `VODKA core` 指向同目录的 `vodka.exe`；`Saves and settings` 和 `Shader cache` 保持默认的用户目录即可，不需要手动搬家 |

- **运行库**：同一页的 `Install runtimes automatically` 建议保持开启，首次打开到 `SYSTEM → Runtimes` 等它自动补齐。基础项是 Direct3D 12 Agility SDK、SDL3 和 NVIDIA DLSS；其余按显卡和功能需要安装，包括 DLSS Ray Reconstruction、DLSS INT8 Accelerator、NVIDIA Streamline、Reflex 2 Frame Warp、AMD FidelityFX FSR、Intel XeSS、MFG Unlocker 以及 DLSS 5 Neural Rendering。绿色 `Verified` 就表示可用；网络超时没装上的可选组件，之后点 `Install` 重试即可。
- **磁盘和设置**：首次生成着色器缓存会占不少空间，本机缓存约 10 GB，`Health` 建议缓存盘至少留 20 GB。装好后到 `Graphics` 选 Series X / Series S 和画面预设，再到 `Display` 设置分辨率与帧上限，其他保持默认就能玩。

### 界面一览

**Launcher 设置**：`SETTINGS → Launcher` 可改界面语言、字号和主题，也能看到自动装运行库、游戏时最小化等开关；`Folders` 路径也在这里统一设置。

![VODKA 启动器设置：界面语言、主题、运行时自动安装与游戏时最小化](/images/gta-vi-pc-guide/voka-launcher-settings.png)

**Graphics**：Series X / Series S / PS5 Pro 三档主机质量，加 Max FPS / Performance / Balanced / Quality 预设；右侧实时估算显存，手动微调后会显示为 Custom。

![VODKA Graphics 设置：Series X、Custom 预设、DLSS Quality 与显存估算](/images/gta-vi-pc-guide/voka-graphics-settings.png)

**Display**：显示模式、宽高比、分辨率、VSync、帧率上限与平滑帧间隔一屏搞定，下面还有 HDR 和 `F9` 性能浮层、`F10` 设置菜单等快捷键配置。

![VODKA Display 设置：无边框、2560×1440、关闭 VSync、60 帧上限与平滑帧间隔](/images/gta-vi-pc-guide/voka-display-settings.png)

**Game**：游戏语言、跳过片头、第一人称视角与 FOV，以及雨景、动态天气等修复开关都在这里。

![VODKA Game 设置：跳过片头、第一人称视角开关和修正项](/images/gta-vi-pc-guide/voka-game-settings.png)

**Play 与运行状态**：运行库就绪后点右下角 `PLAY`；如果还在补装会显示 `Installing… then starting`，启动后底栏变成 `Running` 与 `STOP GAME`，启动器自动最小化。

![VODKA 启动器底栏显示 Running 和 STOP GAME，表示游戏已经启动](/images/gta-vi-pc-guide/voka-running.png)

**首次启动**：第一次进游戏会显示 `Compiling shaders`，等它把十万条量级的着色器管线编译完即可；有缓存后再次启动会快很多。

![VODKA 首次启动时的 Compiling shaders 着色器编译画面](/images/gta-vi-pc-guide/voka-startup.webp)

## 我目前在用的推荐： larp-neo

`larp-neo` 是用 C++ 重写的核心，也是目前为数不多渲染正确性较高的方案之一，整体表现基本与上游 Larp 一致。重写后的核心运行效率高于原 Rust 实现，比较明显的区别是：当镜头看向地面等 GPU 压力较低的场景时，帧数可以超过 40 帧，这是旧 Rust 核心做不到的。不过 `larp-neo` 目前仍处于测试预发布阶段，还没有正式版，也没有官方图形 UI 启动器，上手有一定门槛。

### 下载与仓库

- 官方仓库：[larpcity/larpcity-neo](/go/larpneo-repo)
- 官方 Releases：[LarpNeo releases](/go/larpneo-releases)（建议进入页面选择最新发布版；本文实机基于 Test 15：`neo-t15`）
- Windows NVIDIA FULL：[下载 NVIDIA FULL 包](/go/larpneo-nvidia)
- Windows AMD FULL：[下载 AMD FULL 包](/go/larpneo-amd)
- NVIDIA 校验：[sha256.txt](/go/larpneo-sha256-nvidia)
- AMD 校验：[sha256-amd.txt](/go/larpneo-sha256-amd)
- 设置与操作指南：[LarpCity Neo 指南 PDF](/go/larpneo-guide)

### 上手要点

按显卡下载对应的 FULL 压缩包，用同一发布页的校验文件确认无误，再把整个 ZIP 解压到全新文件夹，保留旧版本和已有的着色器缓存。运行库和随包组件以官方 FULL 包为准，按包内的 `NEO-GUIDE.html` 或上面的 PDF 指南配置即可；首次启动可能需要准备或重建着色器与管线缓存，进入游戏后 `F9` 看性能、`F10` 开设置。不熟悉高级选项时先保持默认，实验功能一次只试一项。

### 图形启动器：LarpNeoLauncher（第三方，可选）

`larp-neo` 测试阶段没有官方图形 UI 启动器，如果不想手动改配置，可以用我维护的第三方图形前端 **LarpNeoLauncher**。它是独立项目，不是官方组件，目前仍在继续完善，完成度不如 VODKA 自带的一体化启动器。它用 C# / WPF（.NET 8）开发，原生中文界面，把开始游戏、画面与性能、启动选项、按键与鼠标、显示与工具、版本与更新集中到一个窗口，支持管理多核心、共享存档和按需补齐运行库，适合作为入门辅助。

![LarpNeoLauncher 开始游戏页：Series X / Series S、输入方式、常用画面设置与当前设备](/images/gta-vi-pc-guide/larpneo-play.png)

*第三方图形前端 LarpNeoLauncher v1.4.5：开始游戏页，其他页签在左侧。*

#### 可选下载：LarpNeoLauncher（第三方项目）

- 发布仓库：[LarpNeoLauncher 发布仓库](/go/larpneo-launcher-repo)
- 官方 Releases：[LarpNeoLauncher Releases](/go/larpneo-launcher-releases)（建议进入页面选择最新发布版；本文截图基于 `v1.4.5`）
- 便携下载（可能不是最新版本）：[LarpNeoLauncher 便携版（迅雷网盘）](/go/larpneo-launcher-portable) — 提取码：`p46w`

**下载建议：** 优先从官方 Releases 选择最新发布版；如果原始下载源网络不好，再用上面的迅雷网盘便携包应急，网盘文件可能不是最新版本。发布包只有启动器和说明，不含核心、运行库、存档或游戏本体；首次打开会弹出设置向导，按显卡补齐核心与运行库并指定游戏目录即可。

一句话建议：**想开箱即用、把帧率放在第一位，选 VODKA；更看重 C++ 重写的渲染正确性、愿意折腾测试版，选 larp-neo。** 如果确定走 larp-neo，又需要图形界面，再回头参考上面的第三方 LarpNeoLauncher 即可。
