---
title: "2026 年 54 个 Rust GUI 项目里，哪些能处理输入法和读屏？"
date: 2026-12-26T07:30:00+08:00
summary: "38 个项目同时有输入法和无障碍记录，16 个两项都拿到绿标。egui 的输入法一栏标了黄，作者却愿意用它，因为问题出在字体。"
tags:
  - Rust
  - GUI
  - egui
  - GPUI
  - Slint
  - 年度盘点
cover: /images/rust-gui-2026-wrap/cover.svg
recommend: 82
---

在客户搜索框里打出「田中」，按回车选定候选词。字是对的，应用却顺便打开了第一条客户记录。光看输入框里的两个字，你看不出哪里出了错。

这是 [Fission 年度回顾](https://fission.rs/blog/rust-gui-wrap-2026/) 提出的一个假设。给中文用户选 Rust GUI 库，我也会把这个动作放进测试。至于先试哪些库，得看原始调查测了什么。

## 哪些项目测了输入法和无障碍

[2025 年，boringcactus](https://www.boringcactus.com/2025/04/13/2025-survey-of-rust-gui-libraries.html) 在 Windows 上做了一个输入框，要求旁边的标签同步显示输入内容，再用日语输入法打出「東京」，让讲述人读出标签。

[2026 年，Jiayi Zhuang](https://blog.wybxc.cc/blog/rust-gui-survey-2026/) 把任务换成了二维码生成器：输入文字，交给 Rust 库编码，再把图片显示出来。测试主要在 macOS 上做，部分 Windows 专用库才用虚拟机。去年的 43 个项目都在，今年新列入 11 个，包括 GPUI Component、WxDragon 和 Yew。两年用的系统和任务都不同，不能直接比较通过率。

按[原表](https://blog.wybxc.cc/blog/rust-gui-survey-2026/#the-table)逐行数，有 38 个项目同时记了输入法和无障碍结果。把需要额外设置才拿到的绿标也算上，输入法一栏有 24 个绿标，无障碍一栏有 19 个，**两项都绿的有 16 个**。另外 16 个项目缺少可比结果，有些只支持网页，有些根本不是完整的 GUI 框架。

![38 项中，输入法和无障碍两项都绿的有 16 项，仅输入法绿的有 8 项，仅无障碍绿的有 3 项，两项都未获绿标的有 11 项。](/images/rust-gui-2026-wrap/ime-accessibility.svg)

再要求开发易用性也得绿标，就只剩 **12 个**：cacao、Crux、Dioxus、FLTK、Flutter Rust Bridge、GemGui、GPUI Component、Rinf、Slint、Tauri、WinSafe 和 WxDragon。易用性是作者对搭项目、写样式、管理状态等工作的主观评价，和用户能不能顺利用键盘操作是两回事。

## 为什么作者还会选 egui

作者自己愿意用的是 Slint、egui 和 GPUI Component。其中只有 [egui](https://blog.wybxc.cc/blog/rust-gui-survey-2026/#loc-11) 没进上面那份名单。它的输入法一栏标了黄，原因是默认字体不含中日韩文字。作者手动加载字体后，输入法和读屏都正常。如果应用本来就要随包带一套中文字体，这个黄标未必影响选型。

反过来，绿标也有条件。作者用 [GPUI](https://blog.wybxc.cc/blog/rust-gui-survey-2026/#loc-18) 时，得从约 780 行的文本输入示例改起，组合输入时删掉一个字母再输入，还碰到了崩溃。后来他加测 [GPUI Component](https://blog.wybxc.cc/blog/rust-gui-survey-2026/#loc-19)，输入和读屏都能用，但提示文字要用 `text!` 宏，直接放字符串或用 `Label`，读屏软件就读不到。这是 8 月那版示例的表现，不代表今天每个版本都如此。

## 先在目标系统上试一个搜索框

做普通表单，我会先试 [Slint](https://blog.wybxc.cc/blog/rust-gui-survey-2026/#loc-42)，它在这次测试里用自带的输入框就能完成任务。要复用网页前端，可以试基于 WebView 的 [Tauri](https://blog.wybxc.cc/blog/rust-gui-survey-2026/#loc-43)。

如果还要上手机，Fission 找到至少 7 个项目，由项目方自己维护 Android 和 iPhone 打包方案：Slint、Makepad、Blinc、Ply、Tessera、Dioxus 和 Tauri。这里也算上了用 WebView 的应用。能装到手机上，不代表软键盘和读屏已经测过。

实际比较时，可以在搜索框下方显示当前姓名的二维码，分别做三件事：

1. **选词后按回车。** 用真实输入法确认候选字，检查候选窗是否跟着光标，确认键有没有同时打开搜索结果。
2. **删掉再输入。** 先在组词时退格，重新选词，再取消下一次输入。扫码确认二维码只保留最后一次确认的内容。
3. **不用鼠标。** 用 Tab 移到搜索框，听 Windows 讲述人或 macOS 旁白能否读出字段名称和当前值，再用键盘打开指定记录。

如果一个库只是缺字体，另一个库会在选词时误开记录，我会选前者。字体补上就能复测；误开记录得先查回车被谁处理了，才知道该改应用代码还是等框架修复。
