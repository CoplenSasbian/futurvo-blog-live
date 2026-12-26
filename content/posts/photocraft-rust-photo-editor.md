---
title: "用 PhotoCraft 局部修图：选天空、加蒙版和检查分层 PSD"
date: 2026-12-26T02:10:00+08:00
summary: "在 Windows 便携版里用一张风景照实测魔棒、局部滤镜和蒙版。自己留分层稿、发透明素材和交给 Photoshop 接着改，分别该存什么、验什么。"
tags: ["PhotoCraft", "Rust", "图片编辑", "Windows", "开源"]
recommend: 76
cover: "/images/photocraft-rust-photo-editor/cover.svg"
---

PhotoCraft 是一款免费开源的图片编辑器，不用注册，可以离线修图。它和 Photoshop 一样，可以把照片、素材和调整分放在不同图层上。想单独改天空的颜色，先把天空选出来；要留到明天继续调，可以把这个范围存成图层蒙版。

这次我在 Windows 便携版里打开了一张 1200 × 1800 的风景照。山脊上方的天空颜色相近，正好用来试魔棒。我用魔棒选出天空，分别试了两种改法：加上彩色铅笔笔触，或是藏起山和公路，单独留下天空。

## 运行 Windows 便携版

Windows 10 及以上可从[官网](https://getartcraft.com/apps/photocraft)或 [GitHub](https://github.com/storytold/photocraft/releases/latest) 下载。本文用的是 [v0.24.6](https://github.com/storytold/photocraft/releases/tag/v0.24.6) 的 `photocraft-0.24.6-windows-x64-portable.zip`，ARM 电脑选 `arm64`。解压到可写目录，保留 `portable.txt`，运行 `photocraft.exe`。

![PhotoCraft 主界面空状态](/images/photocraft-rust-photo-editor/main.png)

*这次从启动到出现窗口标题约 2.58 秒，磁盘已有缓存。空窗口工作集约 415 MB，不代表打开大图后的占用。*

## 用魔棒选中天空，给选区加滤镜

把照片拖进窗口。左边是工具栏，右边是图层面板。先在图层面板里选中照片所在的那一层，再从左边选魔棒。

![PhotoCraft 打开风景照](/images/photocraft-rust-photo-editor/landscape-open.png)

魔棒以点击位置的颜色为准选取相近的像素，容差越大，能选进来的颜色范围越宽。这张照片用默认容差 **32**，在天空点一下，选区就沿着山脊铺开了。换到自己的照片，先看轮廓有没有跨过山脊；如果把浅色的山头也选进来了，调低容差再选。

保持选区，打开 **滤镜 › 滤镜库**，选 **Colored Pencil**，确认。

![PhotoCraft 滤镜库 Colored Pencil 应用到天空选区](/images/photocraft-rust-photo-editor/filter.png)

*笔触只落在天空，山体没变。放大看，山脊处的选区还有些锯齿。*

山峰轮廓比较直的地方，还可以用多边形套索手动圈。我沿山峰点了 7 下，按 `Enter` 闭合，各点之间连成直线。

![PhotoCraft 多边形套索围住山峰](/images/photocraft-rust-photo-editor/lasso.png)

只圈一个山峰，套索容易控制。要沿着整条山脊把山和公路留下来，选天空再反选更快。至于发丝、玻璃这类复杂边缘，这张照片试不出来。

## 用蒙版决定显示天空还是山路

回到原图，重新用魔棒选天空，这次点击“添加蒙版”。刚才加滤镜时，选区外的山和路保持原样；现在，山和路都看不见了。

![PhotoCraft 魔棒选天空后添加蒙版](/images/photocraft-rust-photo-editor/mask.png)

这是用选区创建蒙版的结果：选中的天空显示出来，其余部分被隐藏，原图像素还在。截图里的操作到此为止。接下来可以按用途决定蒙版加在哪一层：

- **想把天空单独做成素材**，保留刚才的蒙版。导出前隐藏下方的其他背景层，这样山和路的位置才会透明。
- **想换一片天空**，从原图重新选中天空，执行 **Select › Inverse** 反选，再给照片加蒙版。这次留下的是山和路。把另一张天空照片放到下一层，它就会从上层空出的地方显示出来。
- **只想把天空压暗一点**，按用户指南，选中天空后新建 **Curves（曲线）** 调整图层。选区会成为调整层的蒙版，曲线只影响天空。以后想调亮，改曲线即可。

换天空要自己准备图片。PhotoCraft 能通过命令行或 MCP 让 AI 调用已有工具，比如给一批照片调色，但 [v0.24.6 没有生成式填充和生成式扩展](https://github.com/storytold/photocraft/blob/v0.24.6/docs/target-app-parity.md)，不能根据一句描述生成新天空。

## 保存分层稿，导出透明素材或成片

![PhotoCraft 日常修图流程：打开图片、选区与蒙版、调整与滤镜、保存分层文件、导出平面图](/images/photocraft-rust-photo-editor/flow.svg)

先用 **File › Save As…** 存一份 `.pcraft`，保留图层和蒙版。再从 **File › Export › Export As…** 导出给别人看的平面图。单独发天空素材，选 **PNG** 并保留透明度；发合成好的整张风景照，可以用 **JPG**。JPG 留不住透明背景，两种平面图都不能让人接着调原来的曲线层。

## 交付 PSD 前，用 Photoshop 试改一次

如果接手的人还要改标题、调蒙版，我会先拿一份带文字和阴影的旧稿做副本。在 PhotoCraft 里改一个字、调一下蒙版，另存为 PSD。再请对方用 Photoshop 打开，对照原稿看换行和阴影，试着把字改回来、关掉蒙版，看被遮住的画面能不能重新显示。

之所以要试改，是因为项目公布的数字衡量的是画面。[项目方重存了 309 份 PSD](https://github.com/storytold/photocraft/blob/v0.24.6/README.md#psd-without-compromise)，其中 307 份在 PhotoCraft 里重新渲染后与保存前一致。假如它第一次打开时就把阴影画浅了，保存后仍是那个浅色，这项检查照样能过。

另有 258 份由 Photoshop 制作的样本。[v0.24.6 的测试代码](https://github.com/storytold/photocraft/blob/v0.24.6/crates/io/tests/it/corpus.rs)分别检查重存结果和 Photoshop 参考图：

| 检查什么 | 至少要通过 |
| --- | ---: |
| PhotoCraft 保存前后，画面是否一致 | 258 份 |
| PhotoCraft 画出的结果，是否与 Photoshop 存下的参考图相符 | 190 份 |

表里是自动化测试的通过下限，不能据此算出有 68 份画错了。即使画面完全一致，也还得验证文字层能否编辑。

这次我只实测了照片编辑，没有做 Photoshop 往返测试。选天空、加局部滤镜、导出素材，我会用 PhotoCraft。它还在早期测试阶段，碰到依赖插件、复杂排版或要交可编辑 PSD 的工作，我仍会用 Photoshop。
