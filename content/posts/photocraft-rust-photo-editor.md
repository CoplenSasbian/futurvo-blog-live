---
title: "PhotoCraft v0.24.6 能替代 Photoshop 做日常修图吗：Windows x64 安装、编辑、导出与回退"
date: 2026-12-26T02:10:00+08:00
summary: "PhotoCraft v0.24.6 是纯 Rust 开源图片编辑器，采用 MIT 或 Apache-2.0 双许可。本文按日常修图流程说明 Windows x64 的 MSI 与便携包下载、校验和安装，打开图片后如何调整、滤镜、图层与导出，并实测便携版启动、内存和空状态界面。"
tags: ["PhotoCraft", "Rust", "图片编辑", "Windows", "开源"]
cover: "/images/photocraft-rust-photo-editor/cover.svg"
---

读完这篇，你可以在 Windows x64 上完成一条完整的日常修图流程：找到并校验 PhotoCraft v0.24.6 的 MSI 或便携包，启动后打开一张照片，用选区、调整图层、滤镜和图层做基础编辑，保存分层文档，再导出一张平面成品图；同时也能判断它现在是否适合替代 Photoshop，以及不合适时怎样退回原有工作方式。

版本口径：本文以 **v0.24.6 稳定版**为准，该版本于 2026 年 12 月 10 日发布，资料整理截至 2026 年 12 月 26 日；官方之后推送的 nightly 构建不在此列。**本文基于官方资料整理，并实测了便携版启动、内存和空状态界面。** 编辑、导出、滤镜速度和文件兼容性未实测，文中会分开标注官方目标、官方数字和待验证项。

## PhotoCraft 的目标与适用场景

PhotoCraft 的 [README](https://github.com/storytold/photocraft/blob/v0.24.6/README.md) 把它定义为一次开源、净室（clean-room）重写的 Adobe Photoshop 图片编辑器：用纯 Rust 从零实现，原生应用，界面之上有图层、蒙版、调整图层、图层样式、文字、矢量、画笔和 PSD 文件读写。项目由 ArtCraft 团队和社区维护，官方明确说明它与 Adobe 没有隶属、赞助或背书关系。仓库的 [MIT](https://github.com/storytold/photocraft/blob/v0.24.6/LICENSE-MIT) 和 [Apache-2.0](https://github.com/storytold/photocraft/blob/v0.24.6/LICENSE-APACHE) 许可证文件写明双许可，可按 MIT 或 Apache-2.0 二选一；GitHub API 的许可证字段识别为 Apache-2.0。字体、图标、图片等随包资产另有各自的开放许可。

它面向谁，官方也说得很直接。README 的 Status 段落写明：PhotoCraft 处于 **early alpha**，Photoshop 的许多功能表面已有对应实现，但**它还不是能用于日常专业工作的 Photoshop 替代品**。官方列出的主要差距是 AI 与生成式功能、缺少的工具、文字排版与专业工作流的深度，以及插件兼容性；菜单项都接到了命令，只说明已经接线，不等于行为达标。

按这个定位，PhotoCraft 适合拿来试日常修图、分层合成和 PSD 兼容性：想用免费开源、可离线、菜单和快捷键沿袭 Photoshop 习惯的原生编辑器改照片，可以先从它入手。如果日常工作依赖生成式 AI 填充、现成插件、成熟的排版和专业工作流，官方本身就不建议把它当成唯一工具。官方称它可以离线使用，智能选择功能在本机运行，不需要账户，也不经过云端。

## 下载 Windows x64 安装包与便携包

官方给出两个入口：[getartcraft.com 的 PhotoCraft 页面](https://getartcraft.com/apps/photocraft) 和 GitHub 的 [最新正式发布页](https://github.com/storytold/photocraft/releases/latest)。要核对具体版本，可直接打开 [v0.24.6 发布页](https://github.com/storytold/photocraft/releases/tag/v0.24.6)。GitHub API 显示该版本 `tag_name` 为 `v0.24.6`，`draft` 与 `prerelease` 均为 false，发布时间为 `2026-12-10T22:33:27Z`。

64 位 Intel 或 AMD 电脑对应以下两个文件，二选一：

| 形式 | 文件名 | 大小（字节） | 约合 |
|---|---|---:|---:|
| MSI 安装包 | `photocraft-0.24.6-windows-x64.msi` | 171,552,768 | 163.61 MiB |
| 便携压缩包 | `photocraft-0.24.6-windows-x64-portable.zip` | 216,408,913 | 206.38 MiB |

大小取自 GitHub Release API 的 `assets[].size`。文件名规则和系统要求来自 [README 的 Downloads 一节](https://github.com/storytold/photocraft/blob/v0.24.6/README.md#downloads) 与 [官方安装文档](https://github.com/storytold/photocraft/blob/v0.24.6/docs/user/getting-started/install.md)：PhotoCraft 需要 Windows 10 或更高版本，在 Windows 7 和 8 上运行安装器会停下并提示“PhotoCraft needs Windows 10 or later.”

- **MSI**：下载后运行安装器。官方安装文档写的是“run the file and follow the installer”。
- **便携包**：解压后直接使用，不经过安装器。按官方 Windows 打包脚本，压缩包根部直接放着 `photocraft.exe`、`photocraft-cli.exe`、`portable.txt`，另有 README、各类许可和字体许可文件；不需要再往下一层目录找可执行文件。

同一发布页还列有 Snapdragon 等 ARM 电脑使用的 `photocraft-0.24.6-windows-arm64.msi` 和 `photocraft-0.24.6-windows-arm64-portable.zip`，以及网页版、各平台版本和 `symbols.zip`。其中 `photocraft-0.24.6-windows-x64-symbols.zip` 是调试符号，不是要运行的安装包或便携版。

> 名称口径提醒：官方安装文档的表格里同时列出了 32 位 x86 的文件名，但 v0.24.6 发布页的实际资产只有 x64 与 arm64，没有 x86 文件。32 位 Windows 能否使用这一版，不能按文档表格推断。

## 校验下载文件

官方把每个发布文件的 SHA-256 汇总在 `SHA256SUMS.txt` 里，该文件随 v0.24.6 发布，大小 5,548 字节。v0.24.6 的两个 Windows x64 文件对应如下：

```text
9a0b652b1088ef3a6f1b3fcea9db8c91bb4d6c5fa9e8a688c9e87dcbd150653d  photocraft-0.24.6-windows-x64.msi
1ea07afe59fc0e750f3d6bc529fce1834fe36f7985e214e160e84cbe6300b5eb  photocraft-0.24.6-windows-x64-portable.zip
```

这两条与发布资产 `SHA256SUMS.txt` 中的记录一致，也与 GitHub Release API 给这两个资产返回的 `digest`（`sha256:` 开头）一致。本文做的是清单与 API 的比对，没有下载这两个二进制包本身来计算哈希；你需要在自己下载后执行这一步。

下载完成后，在保存这两个文件的文件夹中打开 PowerShell，运行：

```powershell
Get-FileHash -Algorithm SHA256 .\photocraft-0.24.6-windows-x64.msi
Get-FileHash -Algorithm SHA256 .\photocraft-0.24.6-windows-x64-portable.zip
```

命令输出的哈希与上面（或 `SHA256SUMS.txt` 中对应行）一致，再继续安装。PowerShell 输出的十六进制字母大小写与清单可能不同，比对时按数值看即可。发布页还附带 `SHA256SUMS.txt.asc` 与 `release-signing-key.asc`，但官方用户文档没有给出面向普通读者的逐条签名验证步骤，本文也没有验证签名内容。

## 安装与首次运行

### MSI 安装

双击 `photocraft-0.24.6-windows-x64.msi`，按安装向导操作。按官方 Windows 打包文档的说明，新安装默认装到当前账户目录下的 `Programs\ArtCraft\PhotoCraft`，向导第一页同时提供为所有用户安装的选项；安装范围按当前上下文走，若已经以当前用户装过一份，再改选为所有用户安装会被拒绝，官方要求先卸载旧副本再换范围。

安装器和可执行文件的代码签名：README 写明它们是代码签名的；官方发布安全文档同时说明，签名依赖发布流程的凭据是否配置齐全，缺少时会给出警告。本文没有检查你下载文件上的实际签名。

### 便携包运行

把 `photocraft-0.24.6-windows-x64-portable.zip` 完整解压到一个可写文件夹，确认 `photocraft.exe` 与 `portable.txt` 在同一层，然后运行 `photocraft.exe`。按官方随包 `portable.txt` 的说明：只要它和 `photocraft.exe` 放在一起，偏好设置、画笔预设、崩溃恢复的自动保存和启动状态都写在旁边的 `PhotoCraftData` 文件夹里，不写入 `%APPDATA%` 或 `%LOCALAPPDATA%`；整个文件夹可以连同设置一起搬到别处。

如果删掉 `portable.txt`，就会改用常规的每用户目录：设置放在 `%APPDATA%\Photocraft`，崩溃恢复自动保存放在 `%LOCALAPPDATA%\Photocraft\Recovery`。如果 `PhotoCraftData` 所在位置不能写入（例如只读盘），官方说明程序会提示，并改用上述用户目录。

### 首次启动遇到问题

正常进入后，官方入门指南建议先认识三个常用面板：**Layers**、**Properties**、**History**。若在 Windows 上启动后立即退出，官方故障页以 Intel 核显为例说明：再次启动时程序会记取上次没有跑完，并依次尝试更保守的图形后端，Vulkan 之后试 DirectX 12，再之后试 CPU；成功启动后会记住可用模式，可在 **Edit › Preferences › Performance…** 查看或重置。该故障页标注的验证版本是 0.8.2，本文没有在 v0.24.6 上复现这一启动流程。

## 实测：启动、内存和界面

测试环境同上。使用 `photocraft-0.24.6-windows-x64-portable.zip`，文件 216,408,913 字节，SHA-256 与 Release 一致；解压后运行 `photocraft.exe`。

- **冷启动**：从进程启动到主窗口标题出现约 **2.58 秒**。单次测量，磁盘缓存已热。
- **内存**：启动后主进程约 **415.0 MB** 工作集，359.5 MB 私有内存。
- **界面**：深色主窗口，菜单栏（文件、编辑、图像、图层、文字、选择、滤镜、视图、窗口、帮助），左侧“新建/打开/主页/学习”，中间提示“将图像或 PSD 拖放到任意位置即可打开”。
- **本次未测**：没有打开图片、编辑、导出或测试滤镜速度；只验证了启动、内存和空状态界面。

![PhotoCraft 主界面](/images/photocraft-rust-photo-editor/main.png)

*图：PhotoCraft 便携版首次启动后的空状态界面。*

## 打开图片并完成日常编辑

以下步骤按官方[入门指南](https://github.com/storytold/photocraft/blob/v0.24.6/docs/user/getting-started/index.md)和各项功能文档整理。主流程是：打开原图 → 裁剪与画布调整 → 用调整图层或直接调整明暗色彩 → 用选区、蒙版、滤镜做局部处理 → 在历史面板里回退每一步 → 另存分层稿并导出。

![PhotoCraft 日常修图流程：打开图片、选区与蒙版、调整与滤镜、保存分层文件、导出平面图](/images/photocraft-rust-photo-editor/flow.svg)

*从打开到导出的操作顺序示意：编辑过程保留在图层里，导出只生成平面副本。*

### 打开一张图片

选择 **File › Open…**，在文件对话框里选中图片并确认；最近用过的文件可从 **File › Open Recent** 重新打开。想从空白开始，用 **File › New…** 新建，再点 **Create**。打开后，图层面板、属性面板和历史面板是最常查看的三个位置。

### 裁剪与调整画布

README 的工具清单包含 **Crop** 与 **Perspective Crop**，并单独列出 **Image and Canvas Size** 与 **Crop and Trim** 这类日常操作。本文没有在 v0.24.6 中实际操作编辑流程，因此不写具体快捷键和各对话框里的数值选项。

### 调整明暗与颜色

日常修图优先用调整图层。根据官方[调整图层指南](https://github.com/storytold/photocraft/blob/v0.24.6/docs/user/guides/adjust-colors-with-adjustment-layers.md)：

1. 在 **Layers** 面板里点选调整要作用在其上方的那张图层。
2. 选择 **Layer › New Adjustment Layer**，再选一项，例如 **Curves…**、**Levels…**、**Vibrance…** 或 **Hue/Saturation…**。官方指南在这一菜单下列出 16 种：Brightness/Contrast、Levels、Curves、Exposure、Vibrance、Hue/Saturation、Color Balance、Black & White、Photo Filter、Channel Mixer、Color Lookup、Invert、Posterize、Threshold、Gradient Map、Selective Color。
3. 在 **Properties** 面板里调参数。改动放在独立的调整图层上，原始像素不变，可以随时修改、重排顺序、隐藏或删掉。

README 还列出各调整项的能力：Curves 支持分通道编辑，Levels 带实时直方图，Color Lookup 支持 `.cube`、`.3dl`、`.look`；另列有 Shadows/Highlights、Replace Color、Match Color、HDR Toning、Desaturate、Equalize，以及 Auto Tone、Contrast、Color 等快捷操作。想把调整直接写进像素，用 **Image › Adjustments**（例如 **Image › Adjustments › Curves…**）；在智能对象上，受支持的调整会显示为智能滤镜。

### 选区、蒙版与局部处理

官方[选区与蒙版指南](https://github.com/storytold/photocraft/blob/v0.24.6/docs/user/guides/select-and-mask.md)列出的工具包括矩形和椭圆选框、套索、快速选择、魔棒，以及 **Select › Subject** 自动选主体；智能选择在本机运行，不需要账户或云端。得到选区后，可用 **Select › Inverse** 反选，用 **Select › Modify** 里的 Border、Smooth、Expand、Contract、Feather 调整边缘，或用 **Select › Select and Mask…** 细化发丝等复杂边缘。

把选区变成蒙版有两条常用路径：先做好选区再新建调整图层，PhotoCraft 会把该选区直接当作新调整图层的蒙版，让调整只影响这一区域；或者点选目标图层后，用 **Layer › Layer Mask › Reveal Selection** 只显示选中的部分、**Hide Selection** 隐藏选中的部分。想亲手涂蒙版，可用 **Layer › Layer Mask › Reveal All** 或 **Hide All** 起头；之后还能删除、应用、临时停用或重新启用蒙版。蒙版只遮蔽图层，不会擦掉原像素。

### 滤镜与智能滤镜

按 README，打开滤镜对话框后会直接在画布上实时预览，并且预览尊重当前选区，满意后再确认。官方列出的类别包括多种模糊（Gaussian、Box、Motion、Radial、Surface、Smart、Lens、Shape，以及 Blur Gallery 的 Tilt-Shift、Iris、Field、Spin、Path）、锐化、Reduce Noise、扭曲（Twirl、Wave、Ripple、Displace、Shear、Zig Zag 等）、Pixelate、风格化（Oil Paint、Wind、Extrude 等）和渲染类（Clouds、Fibers、Lens Flare、Lighting Effects）。在智能对象上运行滤镜，效果会保留为智能滤镜，可再修改、隐藏、重排或加蒙版；官方 README 同时把这类滤镜算作可编辑的高级工作流，本文没有实测其效果和速度。

### 图层、文字与历史

PhotoCraft 的 **Layers** 面板支持图层组、剪贴蒙版、像素蒙版与矢量蒙版、纯色/渐变/图案填充图层、调整图层、带智能滤镜的智能对象、不透明度与填充，以及 27 种 Photoshop 混合模式和 6 种 Paint.NET 变体。README 给出的工具数量是 71 个，涵盖画笔、修复、仿制图章、渐变、钢笔、形状等。需要加字时，选 **Horizontal Type Tool**（快捷键 `T`），在画布上单击建点文字或拖出段落文字框，直接在画布上编辑，文字图层保持可编辑，还能套用 **Layer › Layer Style** 里的投影、外发光、描边等效果。

每一步操作都会记进 **History** 面板，可逐步撤销。README 还列出 Free Transform、Transform Again、History Brush、Toggle Last State 等回退或变换能力。就日常修图而言，调整图层和智能滤镜已经能承担大部分非破坏性编辑；选区转蒙版的流程适合把天空、肤色或主体局部单独处理。

## 保存分层文件与导出成品

### 保存可继续编辑的文档

按官方[打开与保存指南](https://github.com/storytold/photocraft/blob/v0.24.6/docs/user/guides/open-and-save-files.md)：选择 **File › Save As…**，类型选 **PSD Document**（`.psd` 或 `.psb`）可保留图层并交给 Photoshop 继续编辑，选 **PhotoCraft**（`.pcraft`）则保存为原生格式。保存之后，**File › Save** 会写回同一个文件，**File › Save a Copy…** 可另存副本。PNG、JPEG 这类格式是平面文件，不携带图层，想要保留图层就要用 PSD/PSB 或 `.pcraft`。

Save As 对话框还列有 OpenRaster、PNG、JPEG、WebP、TIFF、Targa、OpenEXR 和 FITS；程序按文件名扩展名写出对应格式。官方指南说明，对打开过的 JPEG 直接保存会保留原质量，对 WebP 会保留原先是无损还是有损。

重新保存 PSD 时要注意：官方说明它不是逐字节复制，PhotoCraft 会重写图像资源、图层记录和合成图；尚未建模的原始块、描述符等会原样带过去，而不是丢弃。按 README 的项目自测，重新保存后的渲染与 Photoshop 合成图对比，在 psd-tools 测试集的 309 个文件中有 307 个一致，在混合的 ag-psd/psd-tools 集的 170 个文件中有 169 个一致。官方也提醒，重新保存的 PSD 与原文件并非逐字节相同。

### 导出平面成品图

按官方[导出指南](https://github.com/storytold/photocraft/blob/v0.24.6/docs/user/guides/export-an-image.md)，成品图走 **File › Export › Export As…**：

1. 在 **File Settings** 里选 **Format**：PNG、JPG、WebP、TIFF 或 TGA。
2. 按格式设参数：JPG 和有损 WebP 有 1 到 100 的 **Quality** 滑块；WebP 另有 **Lossless** 复选项；TGA 的 **Resolution** 可选 Auto、24 bits/pixel 或 32 bits/pixel。
3. 需要时勾选 **Transparency** 保留透明区域（JPG 没有这个选项，并会压平图像）；**Metadata** 可选 None 或 All。
4. 在 **Image Size** 里按百分比设 **Scale**，下方会显示缩放后的像素尺寸。
5. 看右侧预览和预览下方的格式、预计文件大小，然后点 **Export**，选文件名和保存位置。完成后状态栏会显示 “Exported”、路径和文件大小。

导出只生成平面副本，不会改动原来的分层文档。要一键导出 PNG，用 **File › Export › Quick Export as PNG**，它采用 **File › Export › Export Preferences…** 中预设的格式、质量、元数据和位置。只想导出当前图层时，用 **Layer › Export As…** 或 **Layer › Quick Export as PNG**；在 Layers 面板里同时选中多个图层或画板时，这两条命令会各存成一个文件，第一份用你填的名字，其余在第一份的名称后加上编号和对应图层名。

## 验证方法：怎样在自机上核对

本文只测了启动、内存和空状态界面，没有跑上述编辑流程，所以不提供导出速度或成功率的实测结论。你可以在自己的 Windows x64 机器上按下面的顺序逐项确认：

1. **安装包身份和版本**：`Get-FileHash` 结果与 `SHA256SUMS.txt` 一致；启动后打开 **Help › System Info…**，官方帮助文档说它会列出 PhotoCraft 版本、操作系统、处理器和显卡，确认版本是 0.24.6。
2. **启动与显卡路径**：程序进入主界面，能显示图层、属性、历史三个面板；若是核显机器，记录是否出现启动退出和自动切换图形后端的情况。
3. **调整与蒙版是否非破坏性**：先复制一份测试图片再打开，建立选区并加入调整图层，确认调整只影响选区；在 Properties 里改数值、隐藏再显示该调整图层，确认可恢复；查看 History 是否记录了每一步。
4. **保存与再打开**：用 Save As 存成 PSD/PSB 和 `.pcraft`，重新打开检查图层、蒙版、文字是否存在；若手头有 Photoshop，再把 PSD 复制到 Photoshop 里对照渲染效果。
5. **导出结果**：选 Export As 导出 JPG、WebP 或 PNG，比较预览下方的预计大小与实际文件大小，检查像素尺寸；在另一个看图程序里打开成品，检查透明区域、颜色与元数据是否符合你在对话框中选的选项。

下面把文章引用的官方数字和未验证项集中列出：

| 项目 | 官方资料的说法或数字 | 本文状态 |
|---|---|---|
| 项目定位 | early alpha，尚不能替代 Photoshop 做日常专业工作 | 官方定位，本文未做体验评价 |
| 工具规模 | v0.24.6 README 工具清单列 71 个；状态段落列出 15 个缺失工具（相对 Photoshop 对照） | 官方 README 自述 |
| PSD 重新保存渲染一致率 | psd-tools 测试集 307/309；ag-psd/psd-tools 混合集 169/170 | 项目自测数据，本文未复跑 |
| 形状图层与 Photoshop 像素一致 | PSD 语料库中 116/116 | 项目自测数据，本文未复跑 |
| 大半径模糊 | radius-180 Gaussian 在 3.6 MP 图像上耗时不到一秒，使用多核 running-sum box passes | 官方 README 说法，未注明测试硬件，本文未测 |
| 启动耗时、内存与显存占用、导出速度 | README 没有给出统一可核对数字 | 待你在自机上补测 |
| 导出预估大小与实际的误差、位深转换提示是否准确 | 仅说明有预览与预计大小、8 位格式会降位深并提示 | 本文未实测 |

## 限制、风险与未验证项

**官方承认的能力边界。** README 的 early-alpha 声明就是最重要的限制：生成式 AI、缺失的工具、文字排版与专业工作流深度、插件兼容性都还在补；菜单已接到命令不等于行为已经和 Photoshop 一致。官方建议遇到问题时到 [GitHub issue 跟踪器](https://github.com/storytold/photocraft/issues)反馈，并附操作系统、文档尺寸、图层数和截图；也可以使用 **Help › Report an Issue…** 或 **Help › System Info…** 里的系统信息。本文没有验证具体 PSD 的功能还原度，尤其是复杂文字、图层样式、调整图层或插件类文件。

**性能说法不等于实测。** README 把原生与速度作为项目方向，并介绍 wgpu GPU 合成器（Metal、Vulkan、DX12、WebGPU）、写时复制的分块、多线程滤镜；这些是官方设计与宣称，本文没有在 Windows 上测启动时间、内存或滤镜速度。上表中只有 blur 一项给出了官方的具体数字，且未注明硬件。缺少 GPU 或驱动异常时能否稳定回落到可用模式，也需要在你的显卡上验证。

**格式边界。** README 的格式段落给出的限制包括：HEIC 照片只读（iPhone、Mac 来源；官方构建已包含，源码构建需要可选的 `heif` 特性）；AVIF 需要可选的 `avif` 构建特性，且只能写不能解码；AVIF 解码与 JPEG XL 均不可用；Affinity 文档（`.af`、`.afdesign`、`.afphoto`、`.afpub`）可读不可写，不支持的调整、效果等会在警告里列出。平面格式保留的位深不同：PNG 保留 8/16 位样本，TIFF 保留 8/16 位与 32 位浮点样本，OpenEXR 保留半精度/浮点样本；JPEG、WebP 及其他 8 位格式会降低高位深样本并给出导出警告。打开不支持的文档或颜色模型时，本文没有实测哪些效果会被近似或省略。

**高级功能未验证。** README 列出 8/16/32 位、RGB、灰度、CMYK 与 Lab 文档，ICC 色彩管理、软打样、矢量形状图层、文字样式、智能对象与智能滤镜、Actions 录制回放、命令行 `photocraft-cli` 与 MCP 自动化等能力；这些在官方版本中存在文档说明，但不在本文的桌面日常修图流程实测范围内，也没有验证其与 Photoshop 的结果是否一致。

**官方资料之间的小出入。** 第一，部分官方用户指南页面的 frontmatter 标注 `verified: 0.8.2`，调整图层指南标注 `0.23.1`，个别 FAQ 标注 `0.9.0`；它们位于 v0.24.6 代码树中，但未必逐条按 0.24.6 重新验证，菜单路径和表述可能与最新版有细微差别。第二，Krita `.kra` 打开后是否保留图层：v0.24.6 README 写的是可读，并带有绘制图层、组、混合模式和透明度蒙版；同一版本的用户指南却写 `.kra` 会作为单一图像图层打开，不含 Krita 的图层。两份官方资料在这里不一致，实际以哪种行为为准需要实测确认。第三，上文提到的 32 位 x86 文件名只出现在安装文档表格里，发布资产没有对应文件。

**来源与安全。** 官方 README 把社区维护的打包（例如 Gentoo overlay）与 ArtCraft 团队自己的发布分开，并说明那些包由社区成员维护。应只从官方 GitHub Release 或 getartcraft.com 获取 Windows 二进制，不要运行第三方重新打包的来源不明整合包。官方本身的[安装说明](https://github.com/storytold/photocraft/blob/v0.24.6/book/src/getting-started/installation.md)也提醒，要把 PSD、PSB、`.pcraft`、栅格图像、配置文件、LUT、图案以及嵌入在文档里的内容都当成可能带有恶意内容的输入；在敏感或高权限环境打开陌生文件前，应先考虑风险。本文只核对文件校验和与摘要，没有审计程序代码、签名证书或安装包行为。

## 卸载与回退

### MSI 安装版

通过 Windows 的已安装应用列表或控制面板的卸载入口移除 PhotoCraft。官方 Windows 打包说明提到，切换安装范围前需要先卸载旧副本；MSI 源文件也对降级设置了提示 “A newer version of PhotoCraft is already installed.”，所以从新版回退旧版时，先卸载当前版本，再运行你保留的旧版 MSI，而不是直接覆盖安装。此流程是根据官方打包文档和安装源文件整理的，本文没有实机执行卸载。

卸载程序是否同时删除每用户目录里的数据，官方打包文档没有说明。常规每用户位置是设置 `%APPDATA%\Photocraft`、崩溃恢复自动保存 `%LOCALAPPDATA%\Photocraft\Recovery`；若想彻底清除或保留配置，请先备份这两个目录，再按需要手动处理。

### 便携包

便携版没有安装器。稳妥的更新与回退方式是：每个版本解压到各自的独立目录，保留能正常工作的旧目录。回退时直接运行旧目录里的 `photocraft.exe`。只要旧目录旁仍有 `portable.txt` 和 `PhotoCraftData`，其设置、画笔预设和恢复自动保存就跟随该目录；整个文件夹一起复制或移走，设置也会跟着走。若删除 `portable.txt`，程序会改用 `%APPDATA%` 与 `%LOCALAPPDATA%` 下的常规目录。要移除便携版，关闭程序后删除你解压出来的文件夹即可；如果你删过 `portable.txt`，再检查上述两个用户目录。

### 文件层面的回退

退出的成本主要在文档格式。`.pcraft` 是 PhotoCraft 原生格式，官方没有说明其他软件能打开它；若将来可能回到 Photoshop，分层稿请同时保存为 PSD/PSB，或至少保留原始照片和导出的平面成品。按官方说明，重存 PSD 会保留图层并渲染出相同结果，但文件不是逐字节相同；对来源重要的 PSD，操作前留一份原始副本。官方也提醒，效果、调整等暂未建模的部分可能被近似或省略并给出警告，所以重新保存后应自行打开核对。

## 结论

回到开头的问题：PhotoCraft v0.24.6 目前还不能作为替代 Photoshop 的主力生产工具，这一点是官方自己的判断。它是一个处在 early alpha、但已覆盖图层、蒙版、调整图层、图层样式、文字、矢量、画笔、实时预览滤镜和 PSD 读写等大量日常功能面的纯 Rust 开源编辑器，并明确以 MIT 或 Apache-2.0 双许可发布。

如果你要在 Windows x64 上试用一款离线、开源、操作习惯接近 Photoshop 的修图软件，可以从官方发布页下载 MSI 或便携包，对照 `SHA256SUMS.txt` 校验后按本文流程编辑、另存并导出；优先考虑便携包，更方便把新旧版本分目录保留。若你的日常专业工作依赖生成式 AI、插件生态、成熟排版或严格的生产稳定性，现阶段继续用 Photoshop，把 PhotoCraft 放在副本上试用更稳妥。**本文基于官方资料整理，并实测了便携版启动、内存和空状态界面**；编辑、导出与文件兼容性请以你在自己机器上的测试结果为准。
