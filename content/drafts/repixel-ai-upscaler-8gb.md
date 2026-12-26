---
title: "RePixel：Rust 写的本地 AI 放大工具，4B 模型，8GB 显存，不订阅"
date: 2026-12-26T09:10:00+08:00
summary: "RePixel 是一个 Rust 写的开源桌面应用，做 AI 图片放大、增强和修复，本地运行，不需要账号、订阅或云。v0.5.0 加了去灰尘/划痕，模型 2.6GB；细节点模型在 Windows 上需要 8GB 显存，但作者只在 RTX 3070 上测过。"
tags:
  - Rust
  - AI
  - 图片放大
  - RePixel
  - 开源
  - 本地推理
cover: /images/repixel-ai-upscaler-8gb/cover.svg
recommend: 58
---

RePixel 是一个 Rust 写的开源桌面应用，做 AI 图片放大、增强和修复。它的卖点是：**本地运行，不需要账号、订阅或云，也不依赖 Python/JavaScript 运行时。**

## 能做什么

- AI 放大：用 Real-ESRGAN 的紧凑通用模型。
- 图片增强和修复。
- v0.5.0 新增“去灰尘和划痕”：清理扫描胶片/照片上的灰尘、毛发、划痕，可以单独用，也可以在放大前用。
- 模型列表会显示每个模型的作用、作者、大小和许可证，下载前能看到。

## 硬件要求

- 去灰尘/划痕模型 2.6 GB，需要 Apple silicon Mac + 16GB 内存，或 Windows PC + 16GB 内存 + 4GB 显存。
- “Fine detail”生成细节模型在 Windows 上需要 **8GB 显存**，作者只在 **RTX 3070** 上测过。
- 安装包目前未签名，Windows 首次运行会提示“已保护你的电脑”，需要手动允许。
- 支持 macOS（Apple silicon）、Windows（x64/ARM64）、Linux（deb/rpm/tar.gz）。

## 已知限制

- 去灰尘/划痕很慢：24MP 扫描图在 M5 Pro 上约 22 分钟。
- 可能漏掉灰尘，或把小的亮细节误判成灰尘，保存前要对比。
- Windows 上只在 RTX 3070 测过；有 RTX 3060 用户在使用电脑时遇到显卡错误，不使用时正常。
- 生成式“Fine detail”会画出新细节，不是单纯放大，适合修复老照片，不适合需要严格还原的证据图。

## 适合谁

- 想本地放大老照片、扫描图，不想订阅在线服务的人。
- 有 8GB 显存显卡、愿意接受未签名安装包的 Windows 用户。
- 想研究 Rust + 本地 AI 桌面应用怎么做的开发者。

一句话：**RePixel 是“本地、免费、无订阅”的 AI 放大工具，但模型、显存和未签名安装包都要看清楚。**
