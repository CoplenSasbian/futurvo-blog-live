---
title: "Super Mario Galaxy 2 原生 PC 移植：静态重编译到 Rust，路径追踪 + DLSS Ray Reconstruction"
date: 2026-12-26T11:20:00+08:00
summary: "FaceShip 把 Super Mario Galaxy 2 的 PowerPC 可执行文件静态重编译成 Rust，让游戏原生跑在 PC 上，不靠模拟器。它支持路径追踪、DLSS Ray Reconstruction、HDR、超宽屏和 1.1.1 的 VR 模式。但这是粉丝项目，版权风险一直都在。"
tags:
  - 游戏
  - Super Mario Galaxy 2
  - Rust
  - PC
  - 新闻
cover: /images/mario-galaxy-2-pc-port/cover.svg
recommend: 22
---

Wccftech 和 CDRomance 报道，一个叫 **FaceShip** 的项目把 Super Mario Galaxy 2 带到了 PC，而且不是模拟器。

## 怎么做到的

- 用静态重编译，把 Wii 游戏的 PowerPC 可执行文件提前翻译成 **Rust** 代码。
- 游戏原生跑在 PC 上，不靠传统模拟器。
- 项目由 tangerineturtle1 发布，版本 1.0.0 在 12 月 16 日上线。

## 功能

- 实验性硬件加速路径追踪：间接光照、反射、光线追踪阴影、自发光。
- NVIDIA RTX 显卡支持 DLSS Ray Reconstruction。
- HDR、超宽屏（32:9）、无帧率上限。
- 1.1.1 更新加了原生 mod 支持、VR 模式、更好的路径追踪和性能。

## 风险

- 这是粉丝项目，不是任天堂官方移植。
- 任天堂对版权/模拟器/重编译项目一向强硬，随时可能下架。
- 需要自备游戏文件，来源合法性自己负责。
- 路径追踪是实验性的，不同显卡性能差异大。

一句话：**FaceShip 展示了静态重编译 + Rust + 路径追踪能做到什么，但它是粉丝项目，别当成官方 PC 版。**
