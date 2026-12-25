---
title: "PhotoCraft 能替代 Photoshop 做日常修图吗：Windows x64 安装、编辑、导出与回退"
date: 2026-12-26T02:10:00+08:00
summary: "PhotoCraft 是纯 Rust 开源图片编辑器，仍在 early alpha。本文实测 Windows 便携版启动、内存、魔棒、蒙版、多边形套索和滤镜库，并说明日常修图与 Photoshop 的差距。"
tags: ["PhotoCraft", "Rust", "图片编辑", "Windows", "开源"]
cover: "/images/photocraft-rust-photo-editor/cover.svg"
---

PhotoCraft v0.24.6 是一款用纯 Rust 写的开源图片编辑器，界面和快捷键沿用 Photoshop 的习惯，可以离线使用，不需要账户。如果你想找一款免费、本地运行的修图软件来处理日常照片和分层合成，可以先从它试起。

但官方把它定在 **early alpha**：许多 Photoshop 功能已有对应实现，它**还不是能用于日常专业工作的 Photoshop 替代品**，生成式 AI、缺少的工具、文字排版与专业工作流深度、插件兼容都还在补。这篇说明 Windows x64 上怎么下载、能做什么、实测表现如何，以及哪些情况下应继续用 Photoshop。

## 下载：安装版与便携版

PhotoCraft 由 ArtCraft 团队和社区维护，与 Adobe 没有隶属、赞助或背书关系。版本以 **v0.24.6 稳定版**（2026 年 12 月 10 日发布）为准，只从官方入口下载：

- [getartcraft.com 的 PhotoCraft 页面](https://getartcraft.com/apps/photocraft)
- GitHub [最新正式发布页](https://github.com/storytold/photocraft/releases/latest)，或直接打开 [v0.24.6 发布页](https://github.com/storytold/photocraft/releases/tag/v0.24.6)

需要 Windows 10 或更高版本；Windows 7 和 8 上运行安装器会提示“PhotoCraft needs Windows 10 or later.”。64 位 Intel 或 AMD 电脑二选一：

| 形式 | 文件名 | 大小 |
| --- | --- | ---: |
| MSI 安装包 | `photocraft-0.24.6-windows-x64.msi` | 171,552,768 字节（约 163.61 MiB） |
| 便携压缩包 | `photocraft-0.24.6-windows-x64-portable.zip` | 216,408,913 字节（约 206.38 MiB） |

- **安装版（MSI）**：双击后按向导操作。默认装到当前账户目录下的 `Programs\ArtCraft\PhotoCraft`，第一页也可以选为所有用户安装；如果已经以当前用户装过，再改选所有用户会被拒绝，官方要求先卸载旧副本。
- **便携版（zip）**：完整解压到一个可写文件夹，压缩包根部直接有 `photocraft.exe` 和 `portable.txt`，运行 `photocraft.exe` 即可。只要 `portable.txt` 与它同层，偏好设置、画笔预设、崩溃恢复的自动保存和启动状态都写在旁边的 `PhotoCraftData` 文件夹，不写入 `%APPDATA%` 或 `%LOCALAPPDATA%`，整个文件夹可以带着设置搬走。删掉 `portable.txt` 会改用常规用户目录；`PhotoCraftData` 所在位置不可写（例如只读盘）时程序会提示并改用用户目录。

ARM 电脑选发布页里的 `photocraft-0.24.6-windows-arm64.msi` 或 `photocraft-0.24.6-windows-arm64-portable.zip`；`photocraft-0.24.6-windows-x64-symbols.zip` 是调试符号，不是要运行的程序。官方安装文档表格还列了 32 位 x86 的文件名，但 v0.24.6 发布页的实际资产只有 x64 和 arm64，32 位能否使用不能按文档推断。

## 首次启动

正常进入主界面后，先认识三个常用面板：**Layers**、**Properties**、**History**。如果启动后立即退出，官方故障页（以 Intel 核显为例，验证版本 0.8.2）说明再次启动时程序会记取上次没有跑完，依次尝试更保守的图形后端：Vulkan 之后试 DirectX 12，再试 CPU；成功后记住可用模式，可在 **Edit › Preferences › Performance…** 查看或重置；这一流程本次未实机验证。

## 实测：启动、内存与空状态界面

在 Windows 上使用官方便携包 `photocraft-0.24.6-windows-x64-portable.zip`（216,408,913 字节），解压后运行 `photocraft.exe`。以下为单次观察，不是基准：

- **冷启动**：从进程启动到主窗口标题出现约 **2.58 秒**，测量时磁盘缓存已热。
- **内存**：启动后主进程约 **415.0 MB** 工作集，私有内存 359.5 MB。
- **界面**：深色主窗口，菜单栏有文件、编辑、图像、图层、文字、选择、滤镜、视图、窗口、帮助；左侧是“新建 / 打开 / 主页 / 学习”，中间提示“将图像或 PSD 拖放到任意位置即可打开”。

![PhotoCraft 主界面空状态](/images/photocraft-rust-photo-editor/main.png)

*图：PhotoCraft 便携版首次启动后的空状态界面。*

本次还打开了一张 1200×1800 的风景照，实测魔棒、蒙版、多边形套索和滤镜库；调整图层、文字、PSD 保存/导出没有逐项测试。

## 实测：打开风景照后的功能体验

打开一张 1200×1800 的风景照后，PhotoCraft 以 66.7% 显示，状态栏显示 1200×1800、RGB/8。界面和 Photoshop 类似：左侧工具栏、中间画布、右侧颜色/属性/图层/历史面板。

![PhotoCraft 打开风景照](/images/photocraft-rust-photo-editor/landscape-open.png)

*图：打开风景照后的编辑界面。*

### 魔棒：点一下就能选天空

选择魔棒工具后，顶部选项有容差（默认 32）、抗锯齿、连续、对所有图层采样。在天空区域点一下，天空被连续选中，山脊边缘有锯齿状选区。对“把天空换掉”这类简单任务，魔棒够用；复杂发丝、半透明边缘还需要 Select and Mask 或手动修边，本次没有测试。

![PhotoCraft 魔棒选天空后添加蒙版](/images/photocraft-rust-photo-editor/mask.png)

*图：魔棒选中天空后点“添加蒙版”，天空保留，其余区域透明。*

### 蒙版：选区直接变图层蒙版

魔棒选中天空后，点图层面板的“添加蒙版”，PhotoCraft 直接生成图层蒙版：天空保留，山体和道路变透明，原像素没有被擦掉。蒙版可以继续用画笔修改，也可以随时停用或删除。这个流程和 Photoshop 的“选区 → 添加蒙版”一致，普通用户容易理解。

### 套索：有自由手绘、多边形和磁性三种

套索工具组里有自由手绘套索、多边形套索、磁性套索。本次用多边形套索在山峰周围点了 7 个点，按 Enter 闭合，选区按这些点围成多边形，边缘是直线段。围不规则物体时比魔棒更可控，但需要自己判断边界；自由手绘和磁性套索本次没有逐一画。

![PhotoCraft 多边形套索围住山峰](/images/photocraft-rust-photo-editor/lasso.png)

*图：多边形套索围住山峰，按 Enter 闭合选区。*

### 滤镜：滤镜库有 6 类 47 个

打开 Filter › Filter Gallery，左侧是实时预览，右侧按类别列出滤镜。本次数到 6 类共 47 个：艺术效果 15 个、画笔描边 8 个、扭曲 3 个、素描 14 个、风格化 1 个、纹理 6 个。滤镜菜单里还有模糊、锐化、杂色、像素化、渲染、视频、其他和插件等分类。

本次实际把 Colored Pencil 应用到天空选区，预览和确认都正常，山体没有被滤镜影响。滤镜库的预览速度在单张 1200×1800 图片上可以接受，但没有做批量或大图基准。

![PhotoCraft 滤镜库 Colored Pencil 应用到天空选区](/images/photocraft-rust-photo-editor/filter.png)

*图：Colored Pencil 滤镜只作用于天空选区。*

### 和 Photoshop 比，现在能做什么

对普通用户，PhotoCraft 已经能走通“打开照片 → 魔棒/套索选区 → 加蒙版 → 套滤镜 → 导出”的日常流程，界面布局也接近 Photoshop。它不适合直接替代专业工作流：调整图层、文字排版、智能对象、PSD 兼容、插件和批量处理本次没有逐项验证，官方也把当前版本定位为 early alpha。

## 日常修图

主流程是：打开原图，裁剪与调整画布，用调整图层改明暗色彩，再用选区、蒙版和滤镜做局部处理；每一步都记在历史面板里，可以逐步撤销，最后另存分层稿并导出成品。

![PhotoCraft 日常修图流程：打开图片、选区与蒙版、调整与滤镜、保存分层文件、导出平面图](/images/photocraft-rust-photo-editor/flow.svg)

*从打开到导出的操作顺序示意：编辑过程保留在图层里，导出只生成平面副本。*

### 打开、裁剪与调整明暗色彩

**File › Open…** 选图打开，**File › Open Recent** 重新打开最近文件，**File › New…** 新建空白文档后点 **Create**。官方工具清单包含 Crop、Perspective Crop、Image and Canvas Size、Crop and Trim 等裁剪和画布操作。

调色优先用调整图层：在 Layers 面板点选调整要作用的目标图层，选 **Layer › New Adjustment Layer**，例如 Curves…、Levels…、Vibrance… 或 Hue/Saturation…，然后在 **Properties** 面板调参数。官方指南在这一菜单下列出 16 种调整，还包括 Brightness/Contrast、Exposure、Color Balance、Black & White、Photo Filter、Channel Mixer、Color Lookup、Invert 等。改动放在独立图层上，原始像素不变，可以随时修改、重排顺序、隐藏或删掉。

其中 Curves 支持分通道编辑，Levels 带实时直方图，Color Lookup 支持 `.cube`、`.3dl`、`.look`。想把调整直接写进像素，改用 **Image › Adjustments**；在智能对象上，受支持的调整会显示为智能滤镜。

### 用选区和蒙版做局部处理

官方选区与蒙版指南列出的工具包括矩形和椭圆选框、套索、快速选择、魔棒，以及 **Select › Subject** 自动选主体。智能选择在本机运行，不需要账户或云端。得到选区后可用 **Select › Inverse** 反选，用 **Select › Modify** 里的 Border、Smooth、Expand、Contract、Feather 调整边缘，或用 **Select › Select and Mask…** 细化发丝等复杂边缘。

先做好选区再新建调整图层，PhotoCraft 会把选区直接当作新调整图层的蒙版，让调整只影响这一区域。也可以点选目标图层后，用 **Layer › Layer Mask › Reveal Selection** 只显示选中部分、**Hide Selection** 隐藏选中部分；要手涂蒙版就用 **Reveal All** 或 **Hide All**。蒙版只遮挡图层，不会擦掉原像素。

### 滤镜、图层、文字与历史

打开滤镜对话框后会直接在画布上实时预览，预览只作用于当前选区，满意后再确认。官方列出的滤镜有各类模糊（Gaussian、Motion、Radial、Lens 等）、锐化、Reduce Noise、扭曲（Twirl、Wave、Ripple 等）、Pixelate、风格化（Oil Paint、Wind 等）和渲染类（Clouds、Lens Flare 等）。在智能对象上运行的滤镜会保留为智能滤镜，可以再改参数、隐藏、重排或加蒙版。

**Layers** 面板支持图层组、剪贴蒙版、像素与矢量蒙版、纯色/渐变/图案填充图层、调整图层、带智能滤镜的智能对象、不透明度与填充，以及 27 种 Photoshop 混合模式和 6 种 Paint.NET 变体。官方 README 的工具清单共 71 个工具，涵盖画笔、修复、仿制图章、渐变、钢笔、形状等。加文字选 **Horizontal Type Tool**（快捷键 `T`），文字图层保持可编辑，还能在 **Layer › Layer Style** 里加投影、外发光、描边等效果。每一步操作都记进 **History** 面板，可逐步撤销或回退。

## 保存分层文件与导出成品

### 保存可继续编辑的文档

**File › Save As…** 里，类型选 **PSD Document** 可存为 `.psd` 或 `.psb` 并保留图层，方便交给 Photoshop 继续编辑；选 **PhotoCraft** 则保存为原生格式 `.pcraft`。PNG、JPEG 这类格式是平面文件，不携带图层。Save As 对话框还列有 OpenRaster、PNG、JPEG、WebP、TIFF、Targa、OpenEXR 和 FITS，程序按扩展名写出对应格式；打开过的 JPEG 直接保存会保留原质量，WebP 会保留原先是无损还是有损。

想回到 Photoshop，请把分层稿存成 PSD/PSB 并保留原始照片；官方没有说明其他软件能打开 `.pcraft`。另外，官方说明重存 PSD 不是逐字节复制：程序会重写图像资源、图层记录和合成图，尚未建模的原始块会原样带过去，但暂未建模的调整或效果可能被近似或省略并给出警告，重存后应自己打开核对。

### 导出平面成品图

走 **File › Export › Export As…**：

1. 在 **File Settings** 里选 **Format**：PNG、JPG、WebP、TIFF 或 TGA。
2. 按格式设参数：JPG 和有损 WebP 有 1 到 100 的 **Quality** 滑块，WebP 另有 **Lossless** 复选项，TGA 的 **Resolution** 可选 Auto、24 bits/pixel 或 32 bits/pixel。
3. 需要时勾选 **Transparency** 保留透明区域（JPG 没有这个选项，会压平图像）；**Metadata** 可选 None 或 All。
4. 在 **Image Size** 里按百分比设 **Scale**，下方显示缩放后的像素尺寸；右侧预览下方有格式和预计文件大小。
5. 点 **Export**，选文件名和保存位置。完成后状态栏会显示 “Exported”、路径和文件大小。

导出只生成平面副本，不会改动原来的分层文档。要一键导出 PNG，用 **File › Export › Quick Export as PNG**；只导出当前图层用 **Layer › Export As…** 或 **Layer › Quick Export as PNG**。

## 限制：现在还不能替代 Photoshop

- **能力边界**：early alpha 阶段，官方承认生成式 AI、缺失的工具、文字排版与专业工作流深度、插件兼容仍在补。菜单项接到命令，不等于行为已经和 Photoshop 一致。日常工作依赖这些的用户，现阶段继续用 Photoshop，把 PhotoCraft 放在副本上试更稳妥。
- **格式边界**：HEIC 照片只读（官方构建已包含，源码构建需可选 `heif` 特性）；AVIF 只能写不能解码，需要可选的 `avif` 构建特性；AVIF 解码与 JPEG XL 不可用；Affinity 文档（`.af`、`.afdesign`、`.afphoto`、`.afpub`）可读不可写，不支持的调整、效果会在警告里列出。JPEG、WebP 等 8 位格式会降低高位深样本并给出导出警告；PNG 保留 8/16 位，TIFF 保留 8/16 位与 32 位浮点，OpenEXR 保留半精度/浮点样本。
- **两份官方资料不一致**：Krita 的 `.kra`，README 说可读并保留绘制图层、组、混合模式和透明度蒙版，同一版本的用户指南却说会作为单一图像图层打开，实际行为需实测确认。
- **未验证**：编辑、导出、滤镜速度、PSD 还原度和文件兼容性本文都未实测；8/16/32 位与 RGB、灰度、CMYK、Lab 文档，ICC 色彩管理、软打样、矢量形状图层、文字样式、Actions 录制回放、`photocraft-cli` 与 MCP 自动化只在官方文档中列出，未验证与 Photoshop 结果是否一致。部分官方指南标注的验证版本早于 0.24.6，菜单路径可能有细微差别。
- **来源与安全**：只从官方 GitHub Release 或 getartcraft.com 获取 Windows 版本，不要运行来源不明的第三方整合包。官方安装说明提醒，PSD、PSB、`.pcraft`、栅格图像、配置文件、LUT、图案以及嵌入文档的内容都应视为可能带恶意内容的输入。本文只整理资料并做了上述启动实测，没有审计程序代码、签名或安装包行为。

## 结论

PhotoCraft v0.24.6 是一款纯 Rust 写的开源图片编辑器，已有图层、蒙版、调整图层、滤镜、文字和 PSD 读写等日常功能，实测便携版冷启动约 2.58 秒、主进程约 415.0 MB 工作集（单次观察，非基准）。但官方明确它仍在 early alpha，还不能替代 Photoshop 做日常专业工作。

想在 Windows x64 上试用一款离线、开源、操作接近 Photoshop 的修图工具，可以从官方发布页下载便携包或 MSI，先从副本开始。若工作依赖生成式 AI、插件生态或成熟排版，现阶段继续用 Photoshop。
