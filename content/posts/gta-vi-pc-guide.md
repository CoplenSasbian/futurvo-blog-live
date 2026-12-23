---
title: "PC 怎么玩 GTA VI：官方版没影，我们先这么跑"
date: 2026-12-23T16:30:00+08:00
summary: "GTA VI 主机版已发，PC 玩家还要等多久？这篇整理了 Xbox 版资源准备流程，实测对比主打高帧省心的 VODKA 与 C++ 重写的 larp-neo，文末附上顺手的第三方中文启动器。"
tags: ["游戏", "教程", "GTA", "VODKA", "larp-neo"]
cover: "/images/gta-vi-pc-guide/cover.jpg"
draft: false
pinned: false
---

2026 年 11 月 19 日，《GTA VI》终于落地——但按 R 星的老规矩，首发依旧只给 PS5 和 Xbox Series X|S。官方 PC 版连个饼都没画，守着高配电脑的玩家难不成只能天天刷视频解馋？

谁也没想到社区的动作会快成这样。发售刚过四天（11 月 23 日），大葱哥 cyberleek 就甩出了约 208 GB 的 Xbox 版完整资源，紧接着又补上了主程序文件。随后一众野生大佬带着 Claude 连轴转，硬是在 Windows 上搓出了好几套转译启动器。短短一个多月卷下来，头部方案的画质与帧率非但能追平 Xbox Series X，在不少高配显卡上甚至已经反超主机。

这段时间我挨个踩了一遍坑，最后留在硬盘里当主力的是脾气截然不同的两套方案：**VODKA** 胜在帧数猛、打包齐全，点开就能玩；**larp-neo** 则是用 C++ 推倒重写的硬核路线，光影和渲染还原度极稳。下面先把两边通吃的游戏本体备好，再掰开聊聊这两套方案各自怎么装、跑起来什么样；要是你看上了 larp-neo 又烦手改配置文件，文末也顺带放了我自己写的中文图形启动器。

![GTA VI 上 PC 的两条路线：VODKA 与 larp-neo 方案对比](/images/gta-vi-pc-guide/overview-two-routes.png)

*左：VODKA v0.9.1 一体化界面；右：larp-neo Test 15 核心说明*

## 第一步：先把 208 GB 本体备齐

不管你待会儿挑哪家启动器，底层的游戏资源都是同一份。所有启动器都只是兼容壳子，不带半点游戏文件——你得自己先把那 208 GB 的 Xbox 资源包和 `game_scarlett_master.exe` 凑齐。

### 资源获取

**1. Xbox 版游戏本体（约 208 GB）**

- [迅雷网盘（游戏资源）](/go/gta-resource) — 提取码：`vtzf`
- 磁力链接：

```txt
magnet:?xt=urn:btih:465d6a0eac381e68ca77115f44f19f0c968b9590&dn=GTA6.Xbox.v1.0.2.1-CYBERLEEK
```

> 免责提醒：网盘与磁力均整理自公开社区，不对文件的完整性与安全性作担保，下载运行前请自行甄别。

当初大葱哥放资源时，数据包和主程序是分两拨发的。下完解压后先瞄一眼游戏根目录，要是里头已经躺着 `game_scarlett_master.exe`，下面这一小节直接跳过；要是没找着，单独补一下：

**2. 主程序 `game_scarlett_master.exe`（仅缺文件时补下）**

- [迅雷网盘（可执行文件）](/go/gta-executable) — 提取码：`i8ud`
- 解压后直接丢进游戏根目录，跟那堆资源包放一块儿就行。

![资源准备目录示意：游戏目录放完整 Xbox 资源和 game_scarlett_master.exe，启动器解压到独立目录](/images/gta-vi-pc-guide/resource-layout.png)

*目录摆法参考（以 VODKA 为例）：左边是干净的游戏本体目录，右边是单独建的启动器目录。以后换 larp-neo 玩，游戏路径直接指回左边同一处即可，不用拷两份。*

## 启动器百花齐放，怎么挑？

Xbox 抽出来的 `game_scarlett_master.exe` 毕竟不是标准 Win32 程序，双击肯定报错。市面上这些启动器干的活儿，本质上是一套精密的「空中接力」：先用自定义加载器抹平 PE 头差异，靠高层模拟（HLE）接管 Xbox 独有系统调用，再把主机 RDNA2 着色器实时转译成 PC 显卡认得的 DXIL，顺手修补内存布局、重定向 TLS。

底层账虽然复杂，落到玩家头上其实就一句话：**挑个跟自己显卡合拍的启动器。**

要是拿不准自家机器该翻谁的牌子，强烈建议先去 [Portwatch VI](https://portwatch-vi.xyz/) 转一圈。这网站把各路移植项目的平均帧率、画面特效支持度、内存/显存胃口和常见闪退点全列成了表，甚至还有个「估算我的帧率」小工具，填上你的 CPU 和显卡就能估个八九不离十。看对眼了，顺着链接去对应 GitHub 仓库的 Releases 拉最新包、照着 README 点开就行。

举个轻巧的例子，像社区里也挺火的 `larp-more-better`：下好 `LarpMoreBetter-0.8.1.zip` 解压到空文件夹，双击 `larp-launcher.exe`，选一下游戏目录（认准有 `MicrosoftGame.config` 或 `.exe` 的那层）和硬件预设，点 Play 就进去了；游戏里随时按 `F10` 调参数，内外共用同一份 `lmb.toml`，非常直白。

## 路线一：VODKA（帧率生猛，懒人首选）

如果你就图个「下完赶紧进罪恶城兜风」，**VODKA** 是我目前最推荐的一站式方案。我实测下来它的帧率表现相当抢眼，日常跑在 25 FPS 以上很轻松。硬件上建议内存和显存都按 12 GB 起步准备；手头要是 8 GB 或 10 GB 显存的卡，起步先挂 Xbox Series S 预设会稳当很多。

它最讨喜的地方是把兼容核心、着色器转译和各种黑科技提速补丁全揉进了一个便携包里，点几下鼠标就能开跑；要说槽点，一是高阶开关密密麻麻容易看花眼，二是不少画质补强强绑定 N 卡生态，头一回打开还得联网拉一堆运行库。

### 去哪下载

- 项目主页：[vodka.build](https://vodka.build/)
- Git 源码仓（已搬迁）：[VODKA Git 仓库](/go/vodka-repo)
- 官方发布页：[skuza/vodka Releases](/go/vodka-releases)（强烈建议拉最新版；下文截图基于 `v0.9.1`）
- 国内网盘备用（版本可能慢半拍）：[vodka-win64.zip（迅雷网盘）](/go/vodka-portable) — 提取码：`kvu4`

> 小提醒：能连上官方 Releases 就尽量走官方，毕竟这玩意儿几天一更；实在拉不动再用网盘包救急。外头来路不明的所谓「一键整合包」千万别碰。

硬件门槛方面，官方标出的底线是 Windows 10/11 64 位、支持 AVX2 指令集的处理器（x86-64-v3），外加 8 GB 显存以上的 RTX 显卡或 RX 6000 系以上 A 卡。目前 A 卡适配还挂着实验性标签，N 卡用户体验会顺滑不少。

### 摆好目录与补齐运行库

| 关键项 | 怎么配 |
| --- | --- |
| 启动器放哪 | 把 `vodka-win64.zip` 解压到一个**不在游戏目录里**的独立可写文件夹（比如 `F:\GtaLauncher\voka`），确认 `vodka-launcher.exe` 和 `vodka.exe` 肩并肩躺在同一层 |
| 游戏指哪 | 打开启动器，进 `SETTINGS → Launcher → Folders → Game`，选定放了 `game_scarlett_master.exe` 的游戏根目录（如 `F:\GTA6v1.0.2.1-CYBERLEEK`） |
| 其余路径 | `VODKA core` 默认指着同目录的 `vodka.exe` 别动；存档（`Saves and settings`）和着色器缓存（`Shader cache`）让它留在系统用户目录就行，不必费劲搬家 |

- **自动拉运行库**：设置页里的 `Install runtimes automatically` 保持勾选。头一次打开切到 `SYSTEM → Runtimes` 页面等着它自己下完就行——打底必装的是 Direct3D 12 Agility SDK、SDL3 和 NVIDIA DLSS；剩下像 DLSS Ray Reconstruction、DLSS INT8 Accelerator、NVIDIA Streamline、Reflex 2 Frame Warp、AMD FSR、Intel XeSS、MFG Unlocker 乃至 DLSS 5 Neural Rendering，它会看你显卡胃口按需拉取。状态变绿标出 `Verified` 就是妥了；万一哪项因为网络抽风超时了，单点一下旁边的 `Install` 补上即可。
- **硬盘留足余量**：第一次跑游戏要编译海量着色器缓存，我本机光缓存就吃掉了快 10 GB，启动器的 `Health` 体检面板也明说了建议缓存盘至少留出 20 GB 空位。等运行库全绿了，去 `Graphics` 挑好 Series X / Series S 档位与性能预设，再去 `Display` 定好分辨率和锁帧上限，别的不用乱动就能直接发车。

### 关键页面扫盲

**Launcher 常规设置**：在 `SETTINGS → Launcher` 里切语言、字号和深浅皮肤，顺手管着「自动补齐运行库」「进游戏后最小化到托盘」几个开关；前面说的 `Folders` 路径指派也收在这一页底下。

![VODKA 启动器设置：界面语言、主题、运行时自动安装与游戏时最小化](/images/gta-vi-pc-guide/voka-launcher-settings.png)

**Graphics 画面档位**：给了 Series X、Series S、PS5 Pro 三套主机底子，再叠加上 Max FPS / Performance / Balanced / Quality 四档性能预设。右边有条很贴心的显存预估尺，你但凡手痒改了底下的细分参数，预设名就会自动跳成 Custom。

![VODKA Graphics 设置：Series X、Custom 预设、DLSS Quality 与显存估算](/images/gta-vi-pc-guide/voka-graphics-settings.png)

**Display 显示与热键**：窗口/无边框模式、比例、分辨率、垂直同步、帧率封顶以及帧间隔平滑全在一屏里搞定；往下滚还能开 HDR，或者改 `F9`（性能监控浮层）和 `F10`（游戏内调参菜单）的呼出热键。

![VODKA Display 设置：无边框、2560×1440、关闭 VSync、60 帧上限与平滑帧间隔](/images/gta-vi-pc-guide/voka-display-settings.png)

**Game 游玩微调**：管着游戏内字幕语言、跳过冗长开场动画、强开第一人称与视野（FOV）拉条，外加针对雨天反射、动态天气贴图错误的专门修复开关。

![VODKA Game 设置：跳过片头、第一人称视角开关和修正项](/images/gta-vi-pc-guide/voka-game-settings.png)

**点火开跑**：一切妥当后戳右下角醒目的 `PLAY`。要是后台刚好还有组件没拉完，按钮会变成 `Installing… then starting` 替你排好队；等游戏进程拉起来，底栏切成 `Running` 和红色的 `STOP GAME`，启动器便会自动缩回后台不碍事。

![VODKA 启动器底栏显示 Running 和 STOP GAME，表示游戏已经启动](/images/gta-vi-pc-guide/voka-running.png)

**头一回进游戏的必经修行**：首次点火必定会卡在 `Compiling shaders` 界面好一阵子——十万条量级的管线得一条条现编，泡杯茶耐心等它走完进度条。只要熬过这第一遭，落盘生成缓存之后，往后再开游戏就是秒进了。

![VODKA 首次启动时的 Compiling shaders 着色器编译画面](/images/gta-vi-pc-guide/voka-startup.webp)

## 路线二：larp-neo（C++ 重写，画面还原度标杆）

如果说 VODKA 是追求爽快帧数的整合派，那 `larp-neo` 就是死磕渲染准确度的学院派。作者把原先用 Rust 写的老核心用 C++ 彻底重写了一遍，画面光影和材质的正确性稳居目前第一梯队，跟上游 Larp 一脉相承，几乎很少见到莫名其妙的贴图破面。

更惊喜的是换用 C++ 后的底层调度效率：以前老 Rust 核心哪怕在低负载场景也像撞了空气墙一样卡死帧数上限，而现在用 `larp-neo` 把视角往下压、看地面这类 GPU 压力小的角度时，帧率能直接冲破 40 帧大关。唯一的遗憾是它眼下还处在紧锣密鼓的 Test 预发布期，没发正式版，官方也没配图形启动器，纯靠手搓多少有点劝退新人。

### 去哪下载

- 官方仓库：[larpcity/larpcity-neo](/go/larpneo-repo)
- 发布页（Releases）：[LarpNeo releases](/go/larpneo-releases)（照例挑最新一版下；我写这篇时实测的是 Test 15：`neo-t15`）
- N 卡完整包：[下载 Windows NVIDIA FULL 包](/go/larpneo-nvidia)
- A 卡完整包：[下载 Windows AMD FULL 包](/go/larpneo-amd)
- N 卡哈希校验：[sha256.txt](/go/larpneo-sha256-nvidia)
- A 卡哈希校验：[sha256-amd.txt](/go/larpneo-sha256-amd)
- 官方配置手册：[LarpCity Neo 指南 PDF](/go/larpneo-guide)

### 折腾避坑要点

认准自己显卡阵营拉对应的 FULL 压缩包，下完先对一眼 SHA-256 哈希防坏包。每次更版**切记新建一个干净文件夹整包解压**，别直接往旧版目录里覆盖——老版本目录和以前编好的着色器缓存先留着兜底。包里自带的运行库是最匹配的，照着里头的 `NEO-GUIDE.html` 或上面那份 PDF 走一遍就能跑起来。进游戏后同样是 `F9` 盯帧数、`F10` 调菜单；拿不准的冷门参数千万别一口气全勾上，实验性开关每次只动一个，崩了才好往回找。

### 嫌没界面麻烦？试试我写的 LarpNeoLauncher（第三方）

正是因为 `larp-neo` 官方一直没空做 GUI，每次切核心版本、改分辨率都得翻文件太折腾，我干脆自己用 C# / WPF（.NET 8）撸了个纯中文的第三方图形前端——**LarpNeoLauncher**。

丑话说在前头：这是我个人业余维护的野生辅助工具，跟 larp-neo 官方没半毛钱关系，打磨精细度肯定还比不上 VODKA 那套豪华全家桶。但日常痛点基本都替你兜住了：开始游戏、画质性能、启动参数、键鼠映射、显示小工具和在线更版全收在一个窗口里，支持多版本核心并存切换、存档共享，缺什么运行库也能按需一键补齐，拿来当 `larp-neo` 的方向盘还是挺省心的。

![LarpNeoLauncher 开始游戏页：Series X / Series S、输入方式、常用画面设置与当前设备](/images/gta-vi-pc-guide/larpneo-play.png)

*LarpNeoLauncher v1.4.5 主界面：常用主机档位和画面开关直接铺在首页，左侧切其他功能页*

#### 获取地址（第三方开源）

- 项目仓库：[LarpNeoLauncher 发布仓库](/go/larpneo-launcher-repo)
- 官方 Releases：[LarpNeoLauncher Releases](/go/larpneo-launcher-releases)（上图版本为 `v1.4.5`）
- 国内网盘备用（更新可能略晚）：[LarpNeoLauncher 便携版（迅雷网盘）](/go/larpneo-launcher-portable) — 提取码：`p46w`

老规矩，网通就走 GitHub Releases 拿热乎的最新版。压缩包很纯粹，只装了启动器本体和说明文档，不夹带核心、运行库或任何游戏文件。头一回双击打开会弹设置向导，跟着提示按自家显卡把核心与运行库拉下来，再指一下前面备好的 208 GB 游戏目录，就能直接点火进城了。

---

最后给选择困难症划个重点：**图省事、想多抢几帧流畅度，闭眼上 VODKA；看重光影渲染不出错、愿意尝鲜 C++ 新核心，就走 larp-neo**——嫌没界面再顺手配个 LarpNeoLauncher，两头都不耽误。
