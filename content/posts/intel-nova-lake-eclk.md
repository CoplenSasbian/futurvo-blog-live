---
title: "传闻 Nova Lake 只让主计算芯片调外频，核显的 100 MHz 指什么？"
date: 2026-12-21T10:00:00+08:00
summary: "据爆料，即使用上带独立时钟发生器的 Z990 主板，调高外频也可能只影响主计算芯片。100 MHz 指核显等部分沿用的参考时钟，实际运行频率还取决于倍频。"
tags:
  - Intel
  - Nova Lake
  - 超频
  - 硬件
  - 传闻
cover: /images/intel-nova-lake-eclk/cover.svg
recommend: 18
---

如果你想给核显超频，先别急着为 Z990 主板上的独立时钟发生器加钱。按 [Jaykihn 的爆料](https://x.com/jaykihn0/status/2134431143080681653)及 [Wccftech 的报道](https://wccftech.com/intel-nova-lake-expected-to-have-eclk-exclusive-to-the-main-compute-tile/)，Nova Lake 桌面平台可能只允许主计算芯片（Compute Tile）使用可调的外部参考时钟，也就是 eCLK。英特尔尚未确认这一限制。

如果消息属实，调高 eCLK 时，主计算芯片上的性能核、能效核和环形总线可以跟着提频。SoC 内部互连、核显和低功耗能效核则继续用 **100 MHz 的参考时钟**。

![Nova Lake 外频传闻示意：主计算芯片可跟随外部时钟，核显等部件的参考时钟仍为 100 MHz](/images/intel-nova-lake-eclk/reference-clock.svg)

## 核显频率怎么算

[英特尔 Core Ultra 200S 的时钟文档](https://edc.intel.com/content/www/us/en/design/products/platforms/details/arrow-lake-s/core-ultra-200s-series-processors-datasheet-volume-1-of-2/001/clock-topology/)也列出了 100 MHz 的基准时钟，图形核心是使用它的部件之一。算实际频率还得乘上倍频。假设倍频是 20，100 MHz 乘以 20 就是 2,000 MHz。这个算例不代表 Nova Lake 的出厂频率。

挑主板时，想调 SoC 外频就查 BIOS 里有没有单独的 SoC BCLK 选项；想超核显则要看图形核心倍频（GT Ratio）能不能改。即便第一项取消了，也不能据此断定第二项一起被锁。
