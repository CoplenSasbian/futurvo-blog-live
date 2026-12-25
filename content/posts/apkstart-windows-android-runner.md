---
title: "用 ApkStart 在 Windows 上跑安卓应用，我用 F-Droid 试了一次"
date: 2026-12-26T01:20:00+08:00
summary: "轻量便携版不到 100 MiB，第一次运行却要再下约 1.34 GiB。实测遇到的麻烦是 C 盘空间不足，迁到 D 盘后才打开了 F-Droid。"
tags:
  - Windows
  - Android
  - APK
  - ApkStart
  - 工具
recommend: 84
cover: /images/apkstart-windows-android-runner/cover.svg
pinned: false
---

我想在 Windows 桌面上点一下图标，就能打开安卓应用，不用先启动模拟器、再到安卓桌面找它。拿 F-Droid 试了一次，[ApkStart](https://github.com/RoutineMiku/apkstart) 确实能做到。花时间的地方在第一次启动。

F-Droid 的 APK 只有约 12 MiB，ApkStart 的轻量便携版也不到 100 MiB。两样都下完，还要再下约 **1.34 GiB** 的 Android 运行时。ApkStart 把模拟器放在了后台，电脑上仍得装一套 Android 14。

## 启动时提示磁盘空间不足，应该搬哪个目录？

我用的是 [v0.6.7 发布页](https://github.com/RoutineMiku/apkstart/releases/tag/v0.6.7) 的 `ApkStart-v0.6.7-win64-portable.zip`，支持 Windows 10/11 x64。解压后运行 `ApkStart.exe`，选好语言，到「设置 → 运行时与环境」点「一键完成」。如果环境自检里 WHPX 和 AEHD 都不可用，模拟器会退回软件模拟，开机可能要几分钟。

这次下载和解压都顺利，启动虚拟设备时才报错：

```text
Your device does not have enough disk space to run avd
```

便携版默认也把系统镜像、安卓应用和快照放在 `%APPDATA%\apkstart`，跟程序解压到哪个盘没关系。当时我的 C 盘还剩约 9 GB，换到剩约 40 GB 的 D 盘（`D:\ApkStartData`）后，自检就通过了。这是两块盘当时的余量，不是最低空间要求。

要换盘，按[用户手册](https://github.com/RoutineMiku/apkstart/blob/v0.6.7/docs/ApkStart-用户手册.html)在「设置 → 文件与目录 → 应用数据总目录」选一个本地 NTFS 盘上的空目录，点「迁移到该目录」。这一步会复制数据。完全退出再打开，确认新目录可用后再清理旧文件。

## 从 Windows 桌面打开 F-Droid

从 [F-Droid 官网](https://f-droid.org/)下载 `F-Droid.apk`，在 ApkStart 里点「安装 APK」选中它。装好后，应用列表里出现了 F-Droid v2.0.3，桌面和开始菜单里也有了快捷方式。

![ApkStart 中已安装 F-Droid](/images/apkstart-windows-android-runner/fdroid-installed.webp)

点开快捷方式，F-Droid 出现在独立的竖屏窗口里。启动日志记录首帧约 **4.1 秒**，应用启动约 **7.3 秒**。`adb` 也确认它已在前台，运行环境是 Android 14、x86_64、720×1280。

![F-Droid 在 ApkStart 的 Android 14 模拟器中启动](/images/apkstart-windows-android-runner/fdroid-running.png)

截图时 F-Droid 还在获取应用仓库。**7.3 秒只算到应用启动，不是等到可以下载软件的时间。** 仓库能否加载完、能否继续下载，我没测。这也只是这台 Windows 11 电脑（i9-12900H、Iris Xe、16 GB 内存）上的一次记录。

如果只想在电脑上常用一两个安卓应用，值得拿自己的 APK 试一遍。只有 ARM 版本的应用还要试官方提供的「ARM 兼容模式」，这次没测。银行、支付或要校验真实设备的应用，还是留在手机上用。

试完不打算留，先从托盘退出。删掉解压目录只能移除程序；要把空间腾回来，还得备份存档和共享文件，再清理实际数据目录和 `%USERPROFILE%\ApkStartShared`。
