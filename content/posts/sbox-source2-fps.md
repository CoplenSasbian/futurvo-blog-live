---
title: "s&box 换用 Borealis 渲染器，Steam Deck 上的 Construct 从 41 升到 72 FPS"
date: 2026-12-25T11:20:00+08:00
summary: "Facepunch 公布了三张地图的平均帧率。Construct 在桌面 PC 上从 170 升到 329 FPS，Steam Deck 上从 41 升到 72 FPS。演示中的 673 FPS 是瞬时读数。"
tags:
  - 游戏
  - s&box
  - Facepunch
  - Vulkan
  - 渲染
  - 新闻
cover: /images/sbox-source2-fps/cover.svg
recommend: 62
---

对 Steam Deck 玩家来说，s&box 这次更新最值得看的是 Construct：在 SteamOS 下，同样用 1280 × 800、低画质，平均帧率从 **41 FPS 升到 72 FPS**。平均值越过了 60，但 Facepunch 的表里没有列出最慢那 1% 的帧表现，还不能说它能稳定在 60 FPS。

## 为什么演示里有 673 FPS？

[Wccftech 12 月 10 日的报道](https://wccftech.com/garrys-mod-successor-sbox-ditches-valves-source-2-renderer-delivers-over-3x-higher-fps-without-sacrificing-visual-quality)提到了两组数：Construct 演示画面里，旧渲染器显示 169 FPS，新渲染器显示 673 FPS；报道另称平均帧率达到原来的 3.5 倍。前两个是瞬时读数，不能拿来算整段测试的平均增幅。

更适合比较的是 [Facepunch 12 月 15 日公布的三张地图平均帧率](https://sbox.game/news/free-to-play)。桌面机用 Ryzen 9 7950X 和 Radeon RX 7900 XTX，1080p、Ultra 画质。Construct 从 170 升到 329 FPS，约快 94%；同一台电脑换成 Big City，从 460 升到 610 FPS，增幅就只有约 33%。

![开发组测试：Construct、Big City、Flatgrass 三张地图的 PC 平均帧率分别增加 94%、33%、39%，Steam Deck 分别增加 76%、36%、69%](/images/sbox-source2-fps/borealis-average-fps.svg)

## Steam Deck 的 GPU 每帧怎么省下 9.6 毫秒？

s&box 允许玩家自己做游戏和地图。开发组很难提前知道一张地图会堆多少物件，更不可能逐张优化。[12 月 8 日的技术日志](https://sbox.game/news/aurora-borealis)介绍了他们的做法：把 Source 2 的渲染器换成自研的开源 Vulkan 渲染器 Borealis，游戏和编辑器都用它，换的并非整套引擎。

以前主要由 CPU 安排绘制工作。现在 GPU 自己判断哪些东西看得见，先跳过被楼房挡住的物件，再用可见性缓冲记录每个像素最前面的三角形，只为最终能看见的表面计算光照。

这份记录还能用来算移动物体的运动矢量。过去只有镜头运动的信息，现在物体自身的移动也能算进去。Facepunch 预计 DLSS 和 FSR 在运动画面中会更清晰。

开发组在 Construct 上单独对比了**关闭和开启可见性缓冲**的差别。前向渲染阶段处理的三角形从 650 万个减到 8 万个，Steam Deck 的 GPU 每帧耗时从 23 降到 13.4 毫秒，省下 9.6 毫秒，约 42%。

这测的是 GPU 忙了多久，不是整机多久交出一帧。CPU 处理游戏逻辑也可能让下一帧迟到，所以不能把 13.4 毫秒取倒数当成掌机实测帧率。上图采用的是开发组直接公布的平均 FPS，本文没有另跑基准。
