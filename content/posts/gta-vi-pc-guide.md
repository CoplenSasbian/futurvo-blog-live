---
title: "在 PC 上运行 GTA VI，怎么选 VODKA 和 larp-neo？"
date: 2026-12-26T01:10:00+08:00
summary: "想在图形界面里配好运行库和画质，先用 VODKA。遇到光影或材质问题，再用同一存档对照 larp-neo。"
tags: ["游戏", "教程", "GTA", "VODKA", "larp-neo"]
recommend: 100
cover: "/images/gta-vi-pc-guide/cover.jpg"
pinned: false
---

VODKA 在日常场景里通常能跑到 25 FPS 以上，larp-neo 有一次超过了 40 FPS。只看这两个数字，我也会想选后者。但测出 40 FPS 时，镜头正对着地面，GPU 负载很低。拿这一刻和正常游玩比，选不出更快的启动器。

**第一次配置，建议先用 VODKA。** 它把目录、运行库状态、画质预设和显存估算放在同一套界面里。已经能进游戏，却发现某个场景光影或材质不对，再试 larp-neo。测试时它在这两项上的表现较稳定，但不保证每个场景都能修好。

![GTA VI 上 PC 的两条路线：VODKA 与 larp-neo 方案对比](/images/gta-vi-pc-guide/overview-two-routes.png)

## 先看显卡和磁盘空间

这两种都是社区方案，运行的是 Xbox 版资源，不是官方 PC 版。两边可以指定同一个游戏目录，启动器和缓存各放各的。试新版本前先备份存档。

VODKA v0.9.1 需要 64 位 Windows 10/11、支持 x86-64-v3（含 AVX2）的处理器，以及至少 8 GB 显存的 RTX 或 RX 6000 系列以上显卡。AMD 适配仍在测试。内存和显存建议各有 12 GB，显存只有 8 GB 或 10 GB 就从 Series S 预设开始。

游戏资源约 208 GB。第一次运行还要联网装运行库、编译着色器。测试时缓存就占了接近 10 GB，按 `Health` 页的建议，给缓存盘留出至少 20 GB。更多硬件组合可以参考 [Portwatch VI](https://portwatch-vi.xyz/)，别把估算帧率当成实测。

![资源准备目录示意：游戏目录放完整 Xbox 资源和 game_scarlett_master.exe，启动器解压到独立目录](/images/gta-vi-pc-guide/resource-layout.png)

*目录摆放示例：游戏文件和 VODKA 启动器分别放在独立目录。使用 larp-neo 时，可以继续指定同一个游戏目录。*

### 检查游戏目录

根目录里除了资源包，还应该有 `game_scarlett_master.exe`。它不是普通的 Windows 程序，需要靠兼容核心处理 Xbox 系统调用和着色器。

只使用你有权使用的游戏副本。以下是社区分享，文件安全性和完整性没有保证。尤其是单独提供的主程序，来源不明就不要运行。

**1. Xbox 版游戏本体（约 208 GB）**

- [迅雷网盘（游戏资源）](/go/gta-resource) — 提取码：`vtzf`
- 磁力链接：

```txt
magnet:?xt=urn:btih:465d6a0eac381e68ca77115f44f19f0c968b9590&dn=GTA6.Xbox.v1.0.2.1-CYBERLEEK
```

**2. 主程序 `game_scarlett_master.exe`（已有则跳过）**

- [迅雷网盘（可执行文件）](/go/gta-executable) — 提取码：`i8ud`

## 用 VODKA 先跑起来

- 项目主页：[vodka.build](https://vodka.build/)
- Git 源码仓（已搬迁）：[VODKA Git 仓库](/go/vodka-repo)
- 官方发布页：[skuza/vodka Releases](/go/vodka-releases)（截图基于 `v0.9.1`）
- 国内网盘备用（版本可能滞后）：[vodka-win64.zip（迅雷网盘）](/go/vodka-portable) — 提取码：`kvu4`

优先用项目发布页的版本。把 `vodka-win64.zip` 解压到游戏目录以外的可写文件夹，例如 `F:\GtaLauncher\voka`。确认 `vodka-launcher.exe` 和 `vodka.exe` 在同一层。

在 `SETTINGS → Launcher → Folders → Game` 选游戏根目录。`VODKA core` 保持指向同目录的 `vodka.exe`。打开 `Install runtimes automatically`，到 `SYSTEM → Runtimes` 检查进度，失败的组件点 `Install` 重试。

![VODKA 启动器设置：界面语言、主题、运行时自动安装与游戏时最小化](/images/gta-vi-pc-guide/voka-launcher-settings.png)

### 第一次只调画质预设和分辨率

在 Graphics 选 Series X 或 Series S 和性能预设，先看预计显存占用。手动改过细项，预设会显示为 Custom。

![VODKA Graphics 设置：Series X、Custom 预设、DLSS Quality 与显存估算](/images/gta-vi-pc-guide/voka-graphics-settings.png)

在 Display 设分辨率和帧率上限。图中是 2560×1440、上限 60 FPS，不代表实际跑到了 60 帧。

![VODKA Display 设置：无边框、2560×1440、关闭 VSync、60 帧上限与平滑帧间隔](/images/gta-vi-pc-guide/voka-display-settings.png)

字幕语言、第一人称视角和雨天反射修正都在 Game 页。要对比两个核心，先别一次改太多选项。

![VODKA Game 设置：跳过片头、第一人称视角开关和修正项](/images/gta-vi-pc-guide/voka-game-settings.png)

### 点 PLAY 后卡在哪一步？

看到 `Installing… then starting`，说明还有组件没装完，回 Runtimes 查。底栏变成 `Running` 并出现 `STOP GAME`，说明进程已经启动。

![VODKA 启动器底栏显示 Running 和 STOP GAME，表示游戏已经启动](/images/gta-vi-pc-guide/voka-running.png)

出现 `Compiling shaders` 就是在编译着色器，第一次会久些。等编译结束，再用 `F9` 看帧率，`F10` 调参数。

![VODKA 首次启动时的 Compiling shaders 着色器编译画面](/images/gta-vi-pc-guide/voka-startup.webp)

## 画面有问题，再对照 larp-neo

larp-neo 是用 C++ 重写的兼容核心。本文用的是预发布版 Test 15。按显卡厂商选 FULL 包，用同一版本的清单核对 SHA-256。

- 官方仓库：[larpcity/larpcity-neo](/go/larpneo-repo)
- 发布页（Releases）：[LarpNeo releases](/go/larpneo-releases)（测试版本：`neo-t15`）
- N 卡完整包：[下载 Windows NVIDIA FULL 包](/go/larpneo-nvidia)
- A 卡完整包：[下载 Windows AMD FULL 包](/go/larpneo-amd)
- N 卡哈希校验：[sha256.txt](/go/larpneo-sha256-nvidia)
- A 卡哈希校验：[sha256-amd.txt](/go/larpneo-sha256-amd)
- 官方配置手册：[LarpCity Neo 指南 PDF](/go/larpneo-guide)

把新版本解压到单独目录，保留旧版和缓存，方便退回。按包里的 `NEO-GUIDE.html` 或上面的手册安装运行库。游戏内同样用 `F9` 看帧率、`F10` 打开菜单。

### 想用中文界面切换核心

larp-neo 没有官方图形界面。我用 C# / WPF（.NET 8）做了一个第三方启动器 **LarpNeoLauncher**，可以切换核心、设置分辨率和键鼠映射、共用存档。它由我个人维护，和 larp-neo 官方无关。

![LarpNeoLauncher 开始游戏页：Series X / Series S、输入方式、常用画面设置与当前设备](/images/gta-vi-pc-guide/larpneo-play.png)

- 项目仓库：[LarpNeoLauncher 发布仓库](/go/larpneo-launcher-repo)
- 启动器发布页：[LarpNeoLauncher Releases](/go/larpneo-launcher-releases)（上图版本为 `v1.4.5`）
- 国内网盘备用（更新可能略晚）：[LarpNeoLauncher 便携版（迅雷网盘）](/go/larpneo-launcher-portable) — 提取码：`p46w`

压缩包只含启动器和说明文档，不含核心、运行库或游戏。首次启动按向导下载组件，再选择已有的游戏目录。

## 用同一段路比较

找一个能稳定复现问题的位置，比如一面贴图异常的墙。用同一份存档，固定时间、天气、视角、分辨率和画质，等两边都编译完着色器，再各走一遍相同的路线。

先看那面墙有没有恢复，再看沿路帧率和卡顿。画面修好了，玩起来也顺，换核心才值得。只在镜头朝地时多出几帧，我会继续用原来那套。
