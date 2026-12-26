---
title: "用 ApkStart 在 Windows 上安装和运行安卓应用"
date: 2026-12-26T01:20:00+08:00
summary: "ApkStart 用后台模拟器运行 APK，在 Windows 桌面和开始菜单添加快捷方式。实测用便携版安装 F-Droid，记录首次配置、数据目录迁移和启动耗时。"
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

我想在 Windows 上直接打开常用的安卓应用，省得每次都得先启动模拟器，再去安卓桌面找图标。[ApkStart](https://github.com/RoutineMiku/apkstart) 会在桌面和开始菜单里给装好的安卓应用创建快捷方式。点开快捷方式，应用就显示在独立的窗口里。

这次我选了安卓应用商店 F-Droid 来试。它的安装包 `F-Droid.apk` 只有约 12 MiB，但 Windows 本身不能直接运行它。ApkStart 在后台启动 Android 14 模拟器，把 APK 装进这台虚拟设备。第一次用要先下载运行环境，还要给系统镜像、应用和快照留出空间。

## 下载便携版，配置 Android 14

我的测试机是 Windows 11，i9-12900H、Iris Xe、16 GB 内存。下面这份轻量便携版适用于 Windows 10/11 x64。

1. 从 [v0.6.7 发布页](https://github.com/RoutineMiku/apkstart/releases/tag/v0.6.7) 下载 `ApkStart-v0.6.7-win64-portable.zip`，解压后运行 `ApkStart.exe`。
2. 选好语言，打开「设置 → 运行时与环境」，点「一键完成」。压缩包不到 100 MiB，这一步还要下载约 **1.34 GiB** 的 Android 运行时。
3. 查看环境自检结果。WHPX 和 AEHD 是让模拟器利用硬件加速的两种方式。如果两项都不可用，模拟器会退回软件模拟，虚拟设备开机可能要几分钟。

## 虚拟设备提示空间不足时，迁移数据目录

我这次下载和解压都顺利，直到启动虚拟设备才看到这条报错：

```text
Your device does not have enough disk space to run avd
```

便携版默认把数据放在 `%APPDATA%\apkstart`。即使把程序解压到 D 盘，模拟器仍会用这个目录所在盘的空间。我的 C 盘当时还剩约 9 GB，改用剩约 40 GB 的 D 盘后，自检就通过了。这两个数字是当时的磁盘余量，不能据此推算最低空间要求。

按[用户手册](https://github.com/RoutineMiku/apkstart/blob/v0.6.7/docs/ApkStart-用户手册.html)，在「设置 → 文件与目录 → 应用数据总目录」选一个本地 NTFS 盘上的空目录，我用的是 `D:\ApkStartData`。点「迁移到该目录」会复制数据。完全退出 ApkStart 再打开，确认新目录可用、虚拟设备能启动后，再清理旧文件。

## 安装 F-Droid，从 Windows 桌面启动

从 [F-Droid 官网](https://f-droid.org/)下载 `F-Droid.apk`。在 ApkStart 里点「安装 APK」，选中刚下载的文件。安装完成后，我在应用列表里看到了 F-Droid v2.0.3，Windows 桌面和开始菜单里也有了它的快捷方式。

![ApkStart 中已安装 F-Droid](/images/apkstart-windows-android-runner/fdroid-installed.webp)

从桌面打开快捷方式，F-Droid 出现在独立的竖屏窗口里。启动日志记下了两个时间：首帧约 **4.1 秒**，应用启动约 **7.3 秒**。我用 `adb` 确认了前台应用是 F-Droid，运行环境为 Android 14、x86_64、720×1280。

![F-Droid 在 ApkStart 的 Android 14 模拟器中启动](/images/apkstart-windows-android-runner/fdroid-running.png)

截图时 F-Droid 还在获取应用仓库。**7.3 秒只算到应用启动**，是这台电脑上的一次记录。要拿 F-Droid 装软件，还得等仓库加载完，再试能否下载。我没有测到这一步。

## 换用自己的 APK 或清理运行环境

如果只想在电脑上用一两个安卓应用，建议拿自己的 APK 试一遍，把登录、打开文件等平时要做的操作也试完。上面这台虚拟设备用的是 x86_64，只有 ARM 版本的应用还要试官方提供的「ARM 兼容模式」，这次没测。银行、支付或需要校验真实设备的应用，建议留在手机上用。

不打算继续用，先从托盘退出 ApkStart。删除解压目录只能移除程序。要腾出模拟器占用的空间，先备份存档和共享文件，再清理当前的应用数据总目录和 `%USERPROFILE%\ApkStartShared`。
