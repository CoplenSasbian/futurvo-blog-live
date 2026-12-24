---
title: CleanYourTV 上手指南：不 root 给 Android TV / Google TV 去广告、换桌面
date: 2026-12-24T00:00:00+08:00
summary: CleanYourTV 通过 Wi-Fi ADB 停用 Android TV / Google TV 上的广告、跟踪和预装冗余，并安装类 Apple TV 风格的桌面，支持恢复。本文介绍适用设备、原理、准备步骤、使用与恢复流程；真机实测待有电视或盒子后补充。
tags:
  - Android TV
  - Google TV
  - 去广告
  - CleanYourTV
draft: true
cover: /images/cleanyourtv-android-tv-debloat/cover.svg
---

Android TV 和 Google TV 的广告、推荐流与预装应用，很多并不是系统必需组件。CleanYourTV 的思路是不 root、不接线，通过同一 Wi-Fi 下的 ADB 停用这些包，再安装一个更简洁的桌面；如果效果不合适，可以恢复原来的设置。

本文核对日期：2026 年 12 月 24 日。GitHub 最新 Release 为 **v3.8.0**（2026 年 12 月 21 日发布），仓库为 [Gathin23/cleanyourtv](https://github.com/Gathin23/cleanyourtv)。仓库许可证字段为 NOASSERTION，使用或再分发前应查看仓库中的 LICENSE。本文是公开资料整理的草稿，尚未在真实电视上验证。

## 先看适不适合

| 你的设备 | 建议 |
| --- | --- |
| Android TV 或 Google TV，能开启开发者选项和 ADB 调试 | 可以继续了解 |
| 三星 Tizen、LG webOS、Roku、Vizio、Hisense VIDAA、Fire OS | 不在官方支持范围，不要尝试 |
| 依赖语音助手、Cast、系统更新或某些预装服务 | 逐项确认后再停用，避免影响日常功能 |
| 没有电视或电视盒子 | 可以先读原理和步骤，但无法完成真机前后对比 |

## 它如何工作

CleanYourTV 使用 Android 的调试桥 ADB。开启电视的 USB/网络调试并允许电脑连接后，流程分为三步：

1. **备份**：记录已安装包和设置。
2. **停用**：使用 `pm disable-user` 停用厂商遥测、广告服务、内容推荐和预装冗余；不是卸载，因此可以通过恢复脚本还原。
3. **安装桌面**：安装一个小型原生 launcher，并设为默认主屏。

官方 README 强调“不 root、不接线、不卸载、可一行恢复”。不同品牌的预装包不同，因此官方 Quickstart 让编码助手先发现电视上的包，再逐项询问确认，而不是套用一份固定清单。

## 动手前准备

- 电视与电脑连接同一 Wi-Fi。
- 在电视上开启开发者选项：设置 → 设备偏好设置 → 关于 → 连续按版本号 7 次 → 返回 → 开发者选项 → 打开 USB 调试；如果看到网络/ADB 调试开关，也一并打开。部分 Sony 电视路径为设置 → 系统 → 关于 → Android TV OS build。
- 电脑端准备 shell、Python 3、JDK 17–22、Android SDK platform 34 与 build-tools 34；如果使用编码助手，官方 Quickstart 会指导构建 launcher。
- 也可以不使用编码助手，按官方 README 的 “Doing it by hand” 手动执行命令。

## 使用流程

1. 按官方 Quickstart 在电视上允许电脑的 ADB 连接。
2. 将仓库中的 `PROMPT.md` 交给编码助手，或按手动步骤操作。
3. 让工具列出候选包并解释用途，逐项确认要停用的包；不要停用自己不理解的系统组件。
4. 安装并设置新的 launcher，重启电视后检查主屏、常用流媒体应用、Cast、语音助手和系统更新是否正常。
5. 记录停用前后的包列表、主屏截图和功能检查结果。

## 恢复

CleanYourTV 提供恢复流程，用于重新启用被停用的包并恢复原厂主屏。执行恢复后应重启电视，确认原厂桌面、被停用包和设置都回来。恢复验证是这类工具的重要部分，不能只检查“变干净了”。

## 风险与注意事项

- 停用包可能影响语音助手、Cast、系统更新、应用商店或厂商服务；逐项确认并保留恢复路径。
- ADB 调试用完应关闭，避免同一网络中的其他设备连接。
- 不鼓励破解付费内容；本文只讨论去广告、停用遥测和更换桌面。
- 不同品牌、系统版本和固件的包名不同，官方清单不能替代真机检查。
- 没有真机时，模拟器只能演示流程，不能代表真实去广告效果。

## 待真机补充

> TODO(实测)：准备 Android TV / Google TV 真机或盒子，记录品牌、型号、系统版本、launcher；完成 ADB 连接、包清单、停用前后对比、主屏 before/after、常用流媒体与 Cast/语音检查、恢复验证和失败案例。

本文依据 [Gathin23/cleanyourtv README](https://github.com/Gathin23/cleanyourtv)、[v3.8.0 Release](https://github.com/Gathin23/cleanyourtv/releases/tag/v3.8.0) 与选题资料整理，未进行真机验证。
