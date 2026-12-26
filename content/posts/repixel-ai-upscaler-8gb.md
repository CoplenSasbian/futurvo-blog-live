---
title: "用 RePixel 在本地修老照片：去划痕、放大和导出"
date: 2026-12-20T11:00:00+08:00
summary: "扫描照片可以按原尺寸去灰尘，也可以清理后再放大。用一张合影说明怎么检查误删的亮点、辨别模型补画的细节，以及哪些步骤在 Windows 上需要 4GB 显存。"
tags:
  - Rust
  - AI
  - 图片放大
  - RePixel
  - 开源
  - 本地推理
cover: /images/repixel-ai-upscaler-8gb/cover.svg
recommend: 18
---

假设你把一张老合影扫成了 2400 × 1600 的 TIFF，深色衣服上有灰点，照片边上还有一道划痕。要发给家人看，原尺寸已经够用，只需清理污点。要把其中两个人单独裁出来放大，才需要考虑怎么处理模糊的头发和衣纹。

RePixel 把这两件事分开做：修复模型在原图上找出受损区域并补画，放大模型根据周围的像素推测大图里的细节。它是用 Rust 写的免费开源桌面应用，照片留在本机，不需要账号、订阅或云服务，也不用另装 Python 或 JavaScript 运行时。

## 下载安装包和需要的模型

北京时间 2026 年 12 月 23 日发布的 [RePixel v0.5.0](https://github.com/juansebsol/re-pixel/releases/tag/v0.5.0) 新增了去灰尘和划痕功能。下文按这个版本更新。

- **Windows**：普通 PC 选 x64，Windows on ARM 选 ARM64。`.msi` 安装到当前用户，想先试用可解压 `-portable.zip`。
- **Apple silicon Mac**：打开 `.dmg`，把应用拖到“应用程序”。
- **Linux**：按发行版选 `.deb`、`.rpm` 或 `.tar.gz`，要求 glibc 2.35 及以上。这个版本仍在预览，项目没有把去灰尘和 Fine detail 列为 Linux 正式支持的功能。

安装包未签名。Windows 首次启动可能提示“已保护你的电脑”，需要手动确认；无法确认文件来自项目发布页时，先不要运行。

安装包里没有模型。打开模型列表，可以先看用途、作者、下载大小和各自的许可证。默认下载到系统盘用户设置目录下的 `ArtCraft/models`，空间不够可先到 **Preferences → Models** 选其他盘。下载失败时，也可以按提示用浏览器下载，再用 **Choose Files…** 选取文件。

## Windows 上的 4GB 和 8GB 显存分别指什么

按 [v0.5.0 的模型与系统要求](https://github.com/juansebsol/re-pixel/blob/v0.5.0/README.md#system-requirements)，去灰尘和生成细节（Fine detail）都要求 Apple silicon Mac 配 16GB 内存，或 Windows PC 配 **16GB 内存和 4GB 显存**。Fine detail 下载约 8.1GB，安装期间要留约 13GB 磁盘空间，装好后占约 4.2GB。

封面上的 **8GB** 是测试卡 RTX 3070 的显存容量。旧版模型列表也曾把 Fine detail 的要求写成 8GB，实际从 v0.4.0 就降到了 4GB。据[项目的硬件测试记录](https://github.com/juansebsol/re-pixel/blob/v0.5.0/docs/hardware-support.md)，作者在 Windows 上只测过这一张 RTX 3070，通过限制可用显存模拟 4GB，没拿真正的 4GB 卡验证。另有一位 RTX 3060 用户报告，运行 Fine detail 时同时用电脑会遇到显卡错误，让电脑单独处理照片时正常。

## 先按原尺寸去灰尘，检查哪些地方变了

RePixel 能打开 TIFF、PNG、JPEG 和 WebP。以合影的 TIFF 扫描件为例，在 **Dust and Scratches** 里开启 **Remove dust and scratches**，先保持原尺寸。这一步用的是 4-bit 量化的 `FLUX.2 [klein] 4B`，下载量 2.6GB，用来清理扫描胶片和纸质照片上的灰尘、毛发和划痕。

用 **Split** 拖动分界线，或用 **Side by Side** 并排看原图和修复图。放大深色衣服，检查白点和细长的划痕有没有漏掉；再看眼镜上的反光、纽扣和眼睛里的小亮点。模型也可能把这些细节当成灰尘。如果连眼睛里的反光都被抹掉了，可以关掉去灰尘再比较，决定要保留哪一版。

项目方用 M5 Pro 清理一张 24MP 扫描图，光是去灰尘和划痕就用了约 **22 分钟**。先试一张，再决定要不要把整批扫描件加进队列。

## 裁出两个人后，按成图尺寸选择放大模型

从合影里裁出一块 600 × 400 的照片，想得到宽 1200 像素的横图。保持比例，设宽度为 1200 或选 2 倍，输出就是 1200 × 800。需要同时清理和放大时，可以让 RePixel 在放大前去灰尘。

先试 **General**。它用 Real-ESRGAN 的紧凑通用模型，下载约 10MB，适合略微模糊的照片。Windows 上没有独立显卡也能运行。把结果放到准备展示的尺寸看，如果人脸和衣服已经看得清，就可以导出了。

还想让头发、衣纹看起来更清楚，可以对同一块裁图再试 **Fine detail**。这个模型会画出原片里看不清的发丝和纹理。拿它做纪念照，可以比较哪张更自然；要辨认胸牌上的字或留作证据，只能以原件为准。

## 导出修复副本

RePixel 可以读入 TIFF，导出选项是 **PNG 和 JPEG**。修完还要继续调色、裁剪，先导出 PNG，避免中途反复做 JPEG 有损压缩。只发给家人看，按需要的尺寸导出 JPEG，文件通常更小。原始 TIFF 单独保留，日后能对照哪些细节是模型补画的。

有批量处理需求的开发者还可以看[项目源码](https://github.com/juansebsol/re-pixel/tree/v0.5.0)。Windows 和 Linux 发布包附带 `repixel-cli`，可以在脚本里调用和桌面端相同的处理引擎。
