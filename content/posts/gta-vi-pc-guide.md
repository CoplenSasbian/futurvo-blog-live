---
title: "在 PC 上运行 GTA VI：准备游戏资源与选择启动器"
date: 2026-12-23T16:30:00+08:00
summary: "介绍 Xbox 版游戏资源的准备方法，并对比 VODKA 和 larp-neo 两种 PC 启动方案，附第三方中文图形启动器。"
tags: ["游戏", "教程", "GTA", "VODKA", "larp-neo"]
cover: "/images/gta-vi-pc-guide/cover.jpg"
draft: false
pinned: false
---

截至本文写作时，《GTA VI》已于 2026 年 11 月 19 日推出 PS5 和 Xbox Series X|S 版本，尚无官方 PC 版。本文介绍社区启动器运行 Xbox 版资源的相关方法。

社区在 11 月 23 日发布了约 208 GB 的 Xbox 版资源，之后补充了主程序文件。随后出现了多种面向 Windows 的转译启动器。不同硬件和设置下的画质、帧率差异较大，不能直接据此与 Xbox Series X 作统一比较。

本文介绍两种方案：**VODKA** 提供便携包和图形界面；**larp-neo** 是使用 C++ 重写的核心。先准备两种方案共用的游戏资源，再分别说明安装与设置。文末还介绍一个第三方中文图形启动器。

![GTA VI 上 PC 的两条路线：VODKA 与 larp-neo 方案对比](/images/gta-vi-pc-guide/overview-two-routes.png)

*左：VODKA v0.9.1 一体化界面；右：larp-neo Test 15 核心说明*

## 准备游戏资源

两种启动器使用同一份 Xbox 版游戏资源。启动器不包含游戏文件，需要准备约 208 GB 的资源包和 `game_scarlett_master.exe`。

### 资源获取

**1. Xbox 版游戏本体（约 208 GB）**

- [迅雷网盘（游戏资源）](/go/gta-resource) — 提取码：`vtzf`
- 磁力链接：

```txt
magnet:?xt=urn:btih:465d6a0eac381e68ca77115f44f19f0c968b9590&dn=GTA6.Xbox.v1.0.2.1-CYBERLEEK
```

> 免责提醒：网盘与磁力均整理自公开社区，不对文件的完整性与安全性作担保，下载运行前请自行甄别。

资源包和主程序可能分开提供。解压后检查游戏根目录：如果已有 `game_scarlett_master.exe`，跳过下面的下载；如果没有，再单独下载：

**2. 主程序 `game_scarlett_master.exe`（仅缺文件时补下）**

- [迅雷网盘（可执行文件）](/go/gta-executable) — 提取码：`i8ud`
- 解压后直接丢进游戏根目录，跟那堆资源包放一块儿就行。

![资源准备目录示意：游戏目录放完整 Xbox 资源和 game_scarlett_master.exe，启动器解压到独立目录](/images/gta-vi-pc-guide/resource-layout.png)

*目录摆放示例：游戏文件和 VODKA 启动器分别放在独立目录。使用 larp-neo 时，可以继续指定同一个游戏目录。*

## 选择启动器

Xbox 版的 `game_scarlett_master.exe` 不是标准 Win32 程序，不能直接在 Windows 中运行。相关启动器通过加载器和高层模拟（HLE）处理 Xbox 系统调用，并将主机着色器转译为 PC 显卡可用的 DXIL，同时调整内存布局和 TLS。

选择时，先检查项目对显卡和处理器的要求，再比较配置方式和功能。

可以查看 [Portwatch VI](https://portwatch-vi.xyz/) 汇总的项目帧率、画面功能、内存和显存需求及常见问题。网站也提供帧率估算工具，但估算结果不等同于实际测试。下载前请到对应 GitHub 仓库的 Releases 查看最新版本，并阅读 README。

例如使用 `larp-more-better` 时，可下载 `LarpMoreBetter-0.8.1.zip` 并解压，运行 `larp-launcher.exe`，再选择游戏目录（包含 `MicrosoftGame.config` 或 `.exe` 的目录）和硬件预设。项目说明中列出了游戏内按 `F10` 调整参数的方式，设置保存在 `lmb.toml`。

## 使用 VODKA

**VODKA** 提供便携包和图形界面。作者实测中，帧率通常在 25 FPS 以上；实际表现取决于硬件和设置。建议内存、显存均有 12 GB。使用 8 GB 或 10 GB 显存的显卡时，可以先选择 Xbox Series S 预设。

便携包包含兼容核心、着色器转译和性能补丁，可通过图形界面配置。部分高级选项较多；一些画质功能依赖 NVIDIA 显卡。首次运行时还需要联网下载运行库。

### 去哪下载

- 项目主页：[vodka.build](https://vodka.build/)
- Git 源码仓（已搬迁）：[VODKA Git 仓库](/go/vodka-repo)
- 官方发布页：[skuza/vodka Releases](/go/vodka-releases)（强烈建议拉最新版；下文截图基于 `v0.9.1`）
- 国内网盘备用（版本可能慢半拍）：[vodka-win64.zip（迅雷网盘）](/go/vodka-portable) — 提取码：`kvu4`

> 建议优先从官方 Releases 下载。使用第三方网盘文件前，请核对来源和文件哈希；不要运行来源不明的整合包。

硬件门槛方面，官方标出的底线是 Windows 10/11 64 位、支持 AVX2 指令集的处理器（x86-64-v3），外加 8 GB 显存以上的 RTX 显卡或 RX 6000 系以上 A 卡。目前 A 卡适配还挂着实验性标签，N 卡用户体验会顺滑不少。

### 设置目录并安装运行库

| 关键项 | 怎么配 |
| --- | --- |
| 启动器放哪 | 把 `vodka-win64.zip` 解压到一个**不在游戏目录里**的独立可写文件夹（比如 `F:\GtaLauncher\voka`），确认 `vodka-launcher.exe` 和 `vodka.exe` 肩并肩躺在同一层 |
| 游戏指哪 | 打开启动器，进 `SETTINGS → Launcher → Folders → Game`，选定放了 `game_scarlett_master.exe` 的游戏根目录（如 `F:\GTA6v1.0.2.1-CYBERLEEK`） |
| 其余路径 | `VODKA core` 默认指着同目录的 `vodka.exe` 别动；存档（`Saves and settings`）和着色器缓存（`Shader cache`）让它留在系统用户目录就行，不必费劲搬家 |

- **安装运行库**：保持 `Install runtimes automatically` 开启。首次启动后打开 `SYSTEM → Runtimes`，等待所需组件下载完成。页面会显示组件状态；如果某项安装失败，可单独点击旁边的 `Install` 重试。
- **预留磁盘空间**：首次运行需要编译着色器。作者测试中，缓存占用接近 10 GB；`Health` 页面建议缓存盘至少预留 20 GB。运行库安装完成后，在 `Graphics` 选择 Series X 或 Series S 档位和性能预设，再到 `Display` 设置分辨率与帧率上限。

### 配置页面

**Launcher 设置**：在 `SETTINGS → Launcher` 中选择语言、字号和主题，并设置是否自动安装运行库、进入游戏后是否最小化。`Folders` 中可以设置游戏和启动器目录。

![VODKA 启动器设置：界面语言、主题、运行时自动安装与游戏时最小化](/images/gta-vi-pc-guide/voka-launcher-settings.png)

**Graphics 设置**：提供 Series X、Series S、PS5 Pro 档位，以及 Max FPS、Performance、Balanced、Quality 性能预设。修改预设中的细分参数后，预设名称会变为 Custom。

![VODKA Graphics 设置：Series X、Custom 预设、DLSS Quality 与显存估算](/images/gta-vi-pc-guide/voka-graphics-settings.png)

**Display 设置**：可设置窗口模式、宽高比、分辨率、垂直同步、帧率上限和帧间隔平滑，也可以开启 HDR 或修改 `F9`（性能监控）和 `F10`（游戏内调参菜单）快捷键。

![VODKA Display 设置：无边框、2560×1440、关闭 VSync、60 帧上限与平滑帧间隔](/images/gta-vi-pc-guide/voka-display-settings.png)

**Game 设置**：可设置字幕语言、跳过开场动画、第一人称视角和视野（FOV），并调整雨天反射及动态天气贴图修复选项。

![VODKA Game 设置：跳过片头、第一人称视角开关和修正项](/images/gta-vi-pc-guide/voka-game-settings.png)

**启动游戏**：设置完成后点击右下角的 `PLAY`。如果还有组件未安装，按钮会显示 `Installing… then starting`。游戏启动后，底栏显示 `Running` 和 `STOP GAME`。

![VODKA 启动器底栏显示 Running 和 STOP GAME，表示游戏已经启动](/images/gta-vi-pc-guide/voka-running.png)

**首次启动**：游戏会显示 `Compiling shaders` 并编译着色器。首次编译可能需要较长时间；后续启动会使用已生成的缓存。

![VODKA 首次启动时的 Compiling shaders 着色器编译画面](/images/gta-vi-pc-guide/voka-startup.webp)

## 使用 larp-neo

`larp-neo` 是使用 C++ 重写的核心，重点是渲染准确度。作者测试中，光影和材质表现较稳定；不同版本和硬件下的结果可能不同。

作者测试中，在 GPU 负载较低的场景（例如视角朝向地面）帧率超过 40 FPS。这个结果不代表所有场景。项目仍处于 Test 预发布阶段，目前没有官方图形启动器。

### 去哪下载

- 官方仓库：[larpcity/larpcity-neo](/go/larpneo-repo)
- 发布页（Releases）：[LarpNeo releases](/go/larpneo-releases)（照例挑最新一版下；我写这篇时实测的是 Test 15：`neo-t15`）
- N 卡完整包：[下载 Windows NVIDIA FULL 包](/go/larpneo-nvidia)
- A 卡完整包：[下载 Windows AMD FULL 包](/go/larpneo-amd)
- N 卡哈希校验：[sha256.txt](/go/larpneo-sha256-nvidia)
- A 卡哈希校验：[sha256-amd.txt](/go/larpneo-sha256-amd)
- 官方配置手册：[LarpCity Neo 指南 PDF](/go/larpneo-guide)

### 安装与更新

根据显卡选择对应的 FULL 压缩包，下载后核对 SHA-256。更新时将新版本解压到单独目录，不要覆盖旧版；保留旧目录和着色器缓存，便于回退。运行库和设置步骤见压缩包中的 `NEO-GUIDE.html` 或项目指南 PDF。游戏内可用 `F9` 查看帧率、`F10` 打开菜单。实验性选项建议逐项调整。

### 使用第三方图形启动器 LarpNeoLauncher

`larp-neo` 目前没有官方图形界面。作者使用 C# / WPF（.NET 8）制作了第三方中文图形启动器 **LarpNeoLauncher**，用于切换核心版本、设置分辨率和调整其他启动选项。

这是作者个人维护的第三方工具，与 larp-neo 官方无关。它提供游戏启动、画质和性能设置、启动参数、键鼠映射、显示工具和在线更新，并支持多个核心版本、共享存档和按需安装运行库。

![LarpNeoLauncher 开始游戏页：Series X / Series S、输入方式、常用画面设置与当前设备](/images/gta-vi-pc-guide/larpneo-play.png)

*LarpNeoLauncher v1.4.5 主界面：常用主机档位和画面开关直接铺在首页，左侧切其他功能页*

#### 获取地址（第三方开源）

- 项目仓库：[LarpNeoLauncher 发布仓库](/go/larpneo-launcher-repo)
- 官方 Releases：[LarpNeoLauncher Releases](/go/larpneo-launcher-releases)（上图版本为 `v1.4.5`）
- 国内网盘备用（更新可能略晚）：[LarpNeoLauncher 便携版（迅雷网盘）](/go/larpneo-launcher-portable) — 提取码：`p46w`

建议从 GitHub Releases 下载最新版。压缩包只包含启动器和说明文档，不包含核心、运行库或游戏文件。首次启动时按向导下载所需核心和运行库，再选择已准备好的游戏目录。

---

简单来说：需要图形界面和便携包，可选 VODKA；想尝试 C++ 重写核心，可选 larp-neo。larp-neo 也可以搭配第三方图形启动器 LarpNeoLauncher。实际性能和画面表现取决于硬件、版本与设置。
