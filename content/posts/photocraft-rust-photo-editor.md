---
title: "修照片可以试试 PhotoCraft，交 PSD 我还会用 Photoshop"
date: 2026-12-26T02:10:00+08:00
summary: "在一张风景照上试了魔棒、蒙版和局部滤镜。PhotoCraft 用起来很熟悉，但一份分层稿能不能交出去，还得看接手的人能不能继续改。"
tags: ["PhotoCraft", "Rust", "图片编辑", "Windows", "开源"]
recommend: 76
cover: "/images/photocraft-rust-photo-editor/cover.svg"
---

给风景照的天空加点彩色铅笔的笔触，山和公路都别动。这件事，免费的 PhotoCraft 就能做。

可要是对方还要一份 PSD，明天接着改，我会继续用 Photoshop。

## 一张照片，试两种改法

PhotoCraft 是一款开源修图软件，能离线用，不需要注册。把这张 1200 × 1800 的照片拖进 Windows 便携版，工具在左边，图层在右边，和 Photoshop 的布局很像。

![PhotoCraft 打开风景照](/images/photocraft-rust-photo-editor/landscape-open.png)

选魔棒，容差用默认的 **32**。在天空点一下，选区就沿山脊铺开了。打开 **滤镜 › 滤镜库**，选 **Colored Pencil**，确认。

![PhotoCraft 滤镜库 Colored Pencil 应用到天空选区](/images/photocraft-rust-photo-editor/filter.png)

*笔触只落在天空，山体没变。放大看，山脊处的选区还有些锯齿。*

要是想换掉整片天空呢？在原图上选中天空，点“添加蒙版”。结果正好反过来：天空还在，山和路没了。

![PhotoCraft 魔棒选天空后添加蒙版](/images/photocraft-rust-photo-editor/mask.png)

这就是蒙版好用的地方。原图没被擦掉，只是选中的部分显示了出来。想留下山和路，可以先用 **Select › Inverse** 反选，再加蒙版，把新天空放到下一层。上图只做到了蒙版这一步。

我又试了多边形套索，沿山峰点了 7 下，按 `Enter` 闭合。

![PhotoCraft 多边形套索围住山峰](/images/photocraft-rust-photo-editor/lasso.png)

*套索用直线连接各点。要把这整片山和路留下来，选天空再反选，比沿山脊逐点描边更快。

只做这类局部修改，我愿意推荐 PhotoCraft。至于发丝、玻璃这类复杂边缘，这张照片试不出来。

## 307 份重存后没变，就能放心交稿吗？

[项目方重存了 309 份 PSD](https://github.com/storytold/photocraft/blob/v0.24.6/README.md#psd-without-compromise)，其中 307 份重新渲染后画面一致。听起来已经很接近了。可这里比的是 **PhotoCraft 自己保存前后的画面**。假如它第一次打开时就把阴影画浅了，保存后仍是那个浅色，这一项照样能过。

换个问法：同一份 PSD，PhotoCraft 和 Photoshop 画得一样吗？在另一组由 Photoshop 制作的 258 份样本上，[v0.24.6 的测试代码](https://github.com/storytold/photocraft/blob/v0.24.6/crates/io/tests/it/corpus.rs)给两项检查定了不同的最低要求：

| 检查什么 | 至少要通过 |
| --- | ---: |
| PhotoCraft 保存前后，画面是否一致 | 258 份 |
| PhotoCraft 画出的结果，是否与 Photoshop 存下的参考图相符 | 190 份 |

这是项目给自动化测试设的下限，不是说实测恰好有 68 份出错。更何况，哪怕画面完全一样，也看不出明天能不能点进文字层改一个错字。

**所以我会让接手的人试改一次。** 拿一份旧稿的副本，在 PhotoCraft 里改字、调蒙版，另存为 PSD。再用 Photoshop 打开，先看阴影和换行，再把字改回来、把蒙版关掉。能照常改，才考虑把这类稿子交给它。

这次只试了照片编辑，没有做 Photoshop 往返测试。PhotoCraft 还在早期测试阶段，依赖插件和复杂排版的工作，我会继续用 Photoshop。

## 能让 AI 操作，就能生成天空吗？

PhotoCraft 可以通过命令行或 MCP 让 AI 调用现有工具，比如给一批图片调色。但[这个版本没有生成式填充和生成式扩展](https://github.com/storytold/photocraft/blob/v0.24.6/docs/target-app-parity.md)。它能选中这片天空，却不能按一句描述画出一片新的。

## 用自己的照片试一次

Windows 10 及以上可以从[官网](https://getartcraft.com/apps/photocraft)或 [GitHub](https://github.com/storytold/photocraft/releases/latest) 下载。本文用的是 [v0.24.6](https://github.com/storytold/photocraft/releases/tag/v0.24.6) 的 `photocraft-0.24.6-windows-x64-portable.zip`，ARM 电脑选 `arm64`。解压到可写目录，保留 `portable.txt`，运行 `photocraft.exe`。

![PhotoCraft 主界面空状态](/images/photocraft-rust-photo-editor/main.png)

*这次从启动到出现窗口标题约 2.58 秒，磁盘已有缓存。空窗口工作集约 415 MB，不代表打开大图后的占用。*

如果只想让天空暗一点，按用户指南，选中天空后新建 **Curves（曲线）** 调整图层，选区就会成为蒙版。这样明天觉得调过头了，还能回来改曲线。

![PhotoCraft 日常修图流程：打开图片、选区与蒙版、调整与滤镜、保存分层文件、导出平面图](/images/photocraft-rust-photo-editor/flow.svg)

自己留底，用 **File › Save As…** 存 `.pcraft`；发给别人看，用 **File › Export › Export As…** 导出副本。要把刚才单独选出的天空发出去，选 PNG 并保留透明度。JPG 留不住透明背景。
