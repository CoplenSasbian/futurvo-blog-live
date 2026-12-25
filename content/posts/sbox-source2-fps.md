---
title: "s&box 换掉 Source 2：Borealis 渲染后端，帧率最高提升 3.5 倍"
date: 2026-12-26T09:20:00+08:00
summary: "Facepunch 给 s&box 换了全新的 GPU 驱动 Vulkan 渲染后端 Borealis，替换 Valve 的 Source 2 渲染器。官方演示里，Ryzen 9 7950X + RX 7900 XTX 在 Construct 地图上从 169 FPS 提到 673 FPS，Steam Deck 帧时间从 23ms 降到 13.4ms。"
tags:
  - 游戏
  - s&box
  - Facepunch
  - Vulkan
  - 渲染
  - 新闻
cover: /images/sbox-source2-fps/cover.svg
recommend: 54
---

Facepunch 在 2026 年 12 月的 Aurora Borealis 开发更新里宣布：s&box 换掉了 Valve 的 Source 2 渲染器，改用自研的 **Borealis**——一个开源、GPU 驱动的 Vulkan 渲染后端。

Facepunch 的原话很直接：“We finally fixed our shitty performance.”

## 为什么换

s&box 是 Garry's Mod 的精神续作，2026 年 4 月 28 日在 Steam 上线。它要承载社区做的各种游戏，Source 2 的 CPU 驱动渲染架构成了瓶颈。Facepunch 说他们优化了多年，最后决定从零写一个 GPU 驱动的渲染器。

Borealis 把“哪些物体需要渲染”的判断大量交给 GPU，减少 CPU 开销和无效渲染。

## 官方 benchmark

- **Ryzen 9 7950X + Radeon RX 7900 XTX，Construct 地图**：Source 2 下 169 FPS（CPU 瓶颈），Borealis 下 673 FPS（GPU 瓶颈），平均提升 3.5 倍。
- **Steam Deck**：GPU 帧时间从 23 ms 降到 13.4 ms，降约 42%；前向渲染处理的几何从 650 万三角形降到 8 万。
- **三张地图、高端桌面和 Steam Deck**：平均 FPS 提升 33%–94%。
- Borealis 还为移动物体生成更准确的运动矢量，对 DLSS/FSR/XeSS 超分画质有帮助。

## 要注意什么

- 这些是 Facepunch 自己的 benchmark，不是第三方评测。
- 3.5 倍是特定地图、特定硬件的结果，不代表所有场景都 3.5 倍。
- s&box 还在开发/预览阶段，渲染器换了不代表游戏内容、兼容性、稳定性都好了。
- Facepunch 想逐步摆脱对 Valve 代码的依赖，Borealis 是其中一步。

## 意义

s&box 换渲染器这件事说明：**当引擎要承载社区各种负载时，CPU 驱动的老渲染架构会越来越吃力。** GPU 驱动渲染不只是“帧率更高”，还能降低 CPU 开销、改善超分运动矢量。对玩家来说，Steam Deck 这种掌机也能受益。

一句话：**Borealis 是 s&box 的一次大手术，3.5 倍帧率很亮眼，但还要看长期稳定性和社区内容兼容性。**
