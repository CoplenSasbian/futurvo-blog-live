---
title: "GTA VI 非官方 PC 兼容层怎么工作？VODKA 与 larp-neo 的配置记录"
date: 2026-12-26T01:10:00+08:00
summary: "VODKA 已停止维护和分发。以旧版截图说明兼容核心、启动器和缓存各管什么，以及已有安装怎样备份、检查启动进度、对比画面和帧率。"
tags: ["游戏", "教程", "GTA", "VODKA", "larp-neo"]
recommend: 100
cover: "/images/gta-vi-pc-guide/cover.jpg"
pinned: false
---

**2026 年 12 月 24 日，VODKA 作者宣布停止开发、维护和分发，最后发布的版本是 0.9.2。** [停更经过与作者声明](/page/e144f0f51756.html)。这篇记录的是我用 VODKA v0.9.1 和 larp-neo Test 15 时的情况，供已有安装的人对照。原发布地址可能已经失效，不能靠同名压缩包或版本号认定文件来源。

这两套社区方案都针对 Xbox 版资源，并非 Rockstar 发布的原生 PC 版。要理解它们的区别，先分清游戏目录、兼容核心和启动器：

| 部分 | 做什么 | 换方案时怎么处理 |
| --- | --- | --- |
| 游戏目录 | 存放可执行文件和游戏资源 | 已有合法副本的用户可以让两套工具指向同一目录 |
| 兼容核心 | 处理游戏依赖的 Xbox 系统调用和着色器等平台差异 | 分开保留核心版本、运行库说明与缓存 |
| 启动器 | 选择目录、修改配置、启动核心 | 更换界面不等于更换了底层核心 |

VODKA 有图形界面，可以直接查看运行库状态、画质预设和预计显存占用。larp-neo 是用 C++ 重写的兼容核心，测试时部分场景的光影和材质显示更稳定。要确认差异来自核心，得在同一位置、同一视角比较。

![GTA VI 上 PC 的两条路线：VODKA 与 larp-neo 方案对比](/images/gta-vi-pc-guide/overview-two-routes.png)

## 先备份存档，检查机器和磁盘空间

先把存档复制到两个工具目录以外的位置，记下当前核心版本和画质设置。旧环境还能工作的话，给新版本单独建目录，不覆盖原来的可执行文件和缓存。

VODKA v0.9.1 需要 64 位 Windows 10/11、支持 x86-64-v3（含 AVX2）的处理器，以及至少 8 GB 显存的 RTX 或 RX 6000 系列以上显卡。AMD 适配仍在测试。内存和显存建议各有 12 GB，显存只有 8 GB 或 10 GB 就从 Series S 预设开始。

游戏资源约 208 GB。第一次运行还要联网装运行库、编译着色器。测试时缓存就占了接近 10 GB，按 `Health` 页的建议，给缓存盘留出至少 20 GB。更多硬件组合可以参考 [Portwatch VI](https://portwatch-vi.xyz/)，别把估算帧率当成实测。

![资源准备目录示意：游戏目录放完整 Xbox 资源和 game_scarlett_master.exe，启动器解压到独立目录](/images/gta-vi-pc-guide/resource-layout.png)

*目录摆放示例：游戏文件和 VODKA 启动器分别放在独立目录。使用 larp-neo 时，可以继续指定同一个游戏目录。*

### 检查游戏目录

根目录里除了资源包，还应该有 `game_scarlett_master.exe`。它不是普通的 Windows 程序，需要靠兼容核心处理 Xbox 系统调用和着色器。

下面保留旧文使用的资源和版本标识，供核对已有目录。**只使用自己有权使用的游戏副本。** 社区分享不代表官方授权，链接和独立可执行文件的来源、完整性都没有保证。遇到缺少主程序或来源不明的包，先停下来核对自己的原始副本。

**1. Xbox 版游戏本体（约 208 GB）**

- [迅雷网盘（游戏资源）](/go/gta-resource) — 提取码：`vtzf`
- 磁力链接：

```txt
magnet:?xt=urn:btih:465d6a0eac381e68ca77115f44f19f0c968b9590&dn=GTA6.Xbox.v1.0.2.1-CYBERLEEK
```

**2. 主程序 `game_scarlett_master.exe`（已有则跳过）**

- [迅雷网盘（可执行文件）](/go/gta-executable) — 提取码：`i8ud`

## 在旧版 VODKA 里检查启动条件

以下是当时使用的项目入口和版本记录，不代表目前仍在发布。

- 项目主页：[vodka.build](https://vodka.build/)
- 原 Git 源码入口：[VODKA Git 仓库](/go/vodka-repo)
- 原项目发布页：[skuza/vodka Releases](/go/vodka-releases)（截图基于 `v0.9.1`）
- 旧文网盘记录（来源和版本未核实）：[vodka-win64.zip（迅雷网盘）](/go/vodka-portable) — 提取码：`kvu4`

现有安装可以先检查目录结构。当时我把 `vodka-win64.zip` 解压到游戏目录以外的可写文件夹，例如 `F:\GtaLauncher\voka`。`vodka-launcher.exe` 和 `vodka.exe` 应在同一层。前者是启动器，后者才是 `VODKA core` 要指向的程序。

在 `SETTINGS → Launcher → Folders → Game` 选游戏根目录。`VODKA core` 保持指向同目录的 `vodka.exe`。打开 `Install runtimes automatically`，到 `SYSTEM → Runtimes` 检查进度，失败的组件可以点 `Install` 重试。停止维护后自动下载不一定可用，别用来源不明的 DLL 补齐。

![VODKA 启动器设置：界面语言、主题、运行时自动安装与游戏时最小化](/images/gta-vi-pc-guide/voka-launcher-settings.png)

### 第一次只调画质预设和分辨率

在 Graphics 选 Series X 或 Series S 和性能预设，先看预计显存占用。手动改过细项，预设会显示为 Custom。

![VODKA Graphics 设置：Series X、Custom 预设、DLSS Quality 与显存估算](/images/gta-vi-pc-guide/voka-graphics-settings.png)

在 Display 设分辨率和帧率上限。图中是 2560×1440、上限 60 FPS，不代表实际跑到了 60 帧。

![VODKA Display 设置：无边框、2560×1440、关闭 VSync、60 帧上限与平滑帧间隔](/images/gta-vi-pc-guide/voka-display-settings.png)

字幕语言、第一人称视角和雨天反射修正都在 Game 页。要对比两个核心，先别一次改太多选项。

![VODKA Game 设置：跳过片头、第一人称视角开关和修正项](/images/gta-vi-pc-guide/voka-game-settings.png)

### 区分运行库安装、启动进程和编译着色器

看到 `Installing… then starting`，说明还有组件没装完，回 Runtimes 查。底栏变成 `Running` 并出现 `STOP GAME`，说明进程已经启动。

![VODKA 启动器底栏显示 Running 和 STOP GAME，表示游戏已经启动](/images/gta-vi-pc-guide/voka-running.png)

出现 `Compiling shaders` 就是在编译着色器，第一次会久些。等编译结束，再用 `F9` 看帧率，`F10` 调参数。

![VODKA 首次启动时的 Compiling shaders 着色器编译画面](/images/gta-vi-pc-guide/voka-startup.webp)

## 用 larp-neo 比较同一个场景

我的对照版本是预发布版 Test 15（`neo-t15`）。NVIDIA 和 AMD 对应不同的 FULL 包，清单也要用同一版本、同一厂商的那份。SHA-256 可以检查拿到的文件是否和清单一致，清单本身的来源还需要另行确认。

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

## 怎样记录一次有意义的帧率对比

我用 VODKA 在日常场景里通常能跑到 25 FPS 以上。切到 larp-neo 有一次超过了 40 FPS，当时镜头正对地面，画面里没多少东西，GPU 负载很低。拿这两个读数计算提升比例，会把视角变化也算进核心的差距。

如果要排查一面墙的贴图异常，先截一张能看出问题的画面，记下分辨率、画质、时间、天气和位置。换核心后加载同一存档，等着色器编译结束，再对准同一面墙。先看材质和光照有没有恢复，然后沿相同路线移动，观察帧率和停顿。

只在静止视角下变快，或者画面修好了却一路卡顿，都不足以让我删掉原来的安装。保留原配置和独立存档，才有条件退回去复查。
