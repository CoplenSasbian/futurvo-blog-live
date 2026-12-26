---
title: "《超级马力欧银河 2》民间 PC 移植 FaceShip 怎么突破 60 FPS？"
date: 2026-12-26T11:20:00+08:00
summary: "FaceShip 把 Wii 版程序提前翻译成 Rust，再编译成 PC 程序。画面可以超过 60 FPS，游戏逻辑仍每秒更新 60 次。路径追踪和 RTX 光线重建另有硬件要求。"
tags:
  - 游戏
  - Super Mario Galaxy 2
  - Rust
  - PC
  - 新闻
cover: /images/mario-galaxy-2-pc-port/cover.svg
recommend: 22
---

把《超级马力欧银河 2》放到 120 Hz 屏幕上，能不能让镜头转得更顺，又不让一次跳跃只剩一半时间？民间移植项目 FaceShip 把这两件事分开了：**画面可以多画几帧，游戏仍按原来的速度跑。**

## 为什么还要自备 Wii 版光盘副本？

开发者 tangerineturtle1 在 [12 月 16 日（UTC）发布的 1.0.0 说明](https://github.com/tangerineturtle1/FaceShip/releases/tag/v1.0.0)里介绍了做法。安装程序从玩家自己的光盘副本中读取 PowerPC 可执行文件，提前把其中的函数翻译成 Rust，再在本机编译。这个过程叫静态重编译。

运行时，游戏直接执行编译好的本机代码，不需要模拟器边玩边翻译指令。原本由 Wii 提供的功能仍要有人实现，FaceShip 用 Rust 重写了这部分，画面交给自己的 Vulkan 渲染器。它只针对这一款游戏，不能替代通用 Wii 模拟器。

FaceShip 不是任天堂官方移植，开源许可只覆盖项目代码，发布包不含原作程序和素材。玩家需要自行准备合法取得的游戏副本。

## 120 FPS 不等于两倍游戏速度

[1.1.1 技术说明](https://github.com/tangerineturtle1/FaceShip/blob/v1.1.1/README.md)给出的逻辑更新频率是每秒 60 次，约 16.7 毫秒一次。以匀速横移的物体为例，如果显卡能画到 120 FPS，渲染器可以在两次更新之间多画一个中间位置。你看到的移动更连贯，物体每秒走过的距离没变。这里的 120 FPS 是举例，不是实测帧率。

![以 120 FPS 为例，每隔约 8.3 毫秒画一帧，每隔约 16.7 毫秒更新一次游戏逻辑。示意非实测](/images/mario-galaxy-2-pc-port/logic-and-rendering.svg)

## 路径追踪需要 RTX 吗？

不一定。按 1.1.1 的说明，实验性路径追踪需要显卡支持 Vulkan 光线追踪，用来计算间接光照、反射和阴影。Windows 上的 GeForce RTX 还能用 DLSS Ray Reconstruction 降噪，其他支持光追的显卡可用项目自带的降噪器。这个版本的 macOS 端不支持路径追踪。

只想在超宽屏上玩，可以直接把视野拓宽到 32:9，也能单独开 HDR，不必打开路径追踪。[12 月 20 日（UTC）的 1.1.1 更新](https://github.com/tangerineturtle1/FaceShip/releases/tag/v1.1.1)还加入了模组管理，以及 VR 的沉浸式和第一人称视角。Windows 是主要平台，Linux 和 macOS 仍属实验支持。
