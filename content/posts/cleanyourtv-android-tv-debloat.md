---
title: "用 CleanYourTV 清理 Android TV 预装应用，哪些改动能撤销？"
date: 2026-12-24T18:00:00+08:00
summary: "保留电视地址、原清单和脚本生成的恢复记录。换过 IP 或挪过清单，恢复脚本可能把原先就停用的应用也打开。"
tags:
  - Android TV
  - Google TV
  - 去广告
  - CleanYourTV
recommend: 32
cover: /images/cleanyourtv-android-tv-debloat/cover.svg
pinned: false
---

如果清理电视首页推荐后，遥控器的语音搜索失灵了，你可能想把刚停用的应用重新打开。可要是清单里还有几个你很早就关掉的厂商应用，怎么才能不动它们？

[CleanYourTV](https://github.com/Gathin23/cleanyourtv) 会记下清理前每个应用的状态。**能不能只撤销这次改动，取决于恢复时能不能找到那份记录。** 下面按官方 [v3.8.0](https://github.com/Gathin23/cleanyourtv/releases/tag/v3.8.0) 的脚本说明整理，未在电视上实测。

## 先确认电视能用 ADB

[CleanYourTV](https://cleanyour.tv) 通过 Wi-Fi 连接 Android TV 或 Google TV，用 Android 调试桥（ADB）停用和主屏广告、推荐有关的预装包，不用 root，也不卸载系统应用。Fire TV 不能照搬换桌面的步骤。三星 Tizen、LG webOS 等没有 ADB，可参考[用遥控器关闭跟踪的办法](https://cleanyour.tv/not-android)。

![CleanYourTV 通过 ADB 备份、停用、安装桌面并保留恢复路径的流程](/images/cleanyourtv-android-tv-debloat/adb-flow.svg)

电脑和电视连同一 Wi-Fi。在电视「设置 → 设备偏好设置 → 关于」里对着版本号连按七次 OK，返回开发者选项，打开 USB 调试和机型提供的网络调试。只授权你信任的电脑。

下载发布页的完整源码并解压。在电脑上准备 Python 3，进入仓库目录，用 Bash 执行下面几行。把 `192.168.1.50` 换成电视地址。用 PowerShell 请看 [Windows 命令](https://github.com/Gathin23/cleanyourtv/blob/v3.8.0/README.md#doing-it-by-hand)；电视只提供无线配对码时，先按[配对说明](https://github.com/Gathin23/cleanyourtv/blob/v3.8.0/tools/native-adb.md)连接。

```bash
python3 -m venv tools/venv && tools/venv/bin/pip install -r tools/requirements.txt
export TV_HOST=192.168.1.50
tools/venv/bin/python -I tools/tv.py --probe
tools/venv/bin/python -I tools/tv.py 'pm list packages'
```

## 先停用，再决定要不要换桌面

先试一次语音搜索、投屏和输入切换，保存主屏截图与包列表。再按查到的型号、固件和包名核对 `examples/` 里的清单。同型号也可能预装不同的应用，保留常用功能和系统更新所需的包，拿不准的先不动。

如果清单要求用 `pm hide` 隐藏应用，先停下来。常规恢复命令 `pm enable` 无法取消隐藏，要按对应机型的说明确认能否用 `pm unhide` 恢复。

下面只适用于常规的 `pm disable-user` 停用方式。把小米电视 4A 的示例路径换成自己核对过的清单：

```bash
tools/disable.sh examples/xiaomi-mi-tv-4a/debloat.txt
```

脚本会先在电脑的 `~/.cleanyourtv/` 记下各包状态、原来的主屏组件和三项动画缩放值。**保留这个目录、电视地址和原路径上的清单。** 另存一份内容相同的清单，脚本也可能认不出来。

再试一遍语音和投屏。原来的主屏已经够用，就不用换桌面。确实要换，再按项目说明准备完整 JDK 17–22、Android SDK platform 34 和 build-tools 34.x，运行 `launcher/build-and-install.sh`。新桌面能用前，别手动停用原厂桌面，否则按主页键可能没反应，甚至进入工厂测试应用。

## 恢复前先看会启用哪些应用

按[恢复文档](https://github.com/Gathin23/cleanyourtv/blob/v3.8.0/docs/restore.md)，把下面的地址和 `examples/<your-tv>/debloat.txt` 换成当时用的地址和清单路径。先预览，不会向电视发送命令：

```bash
TV_HOST=192.168.1.50 tools/venv/bin/python -I tools/recovery.py --commands examples/<your-tv>/debloat.txt
```

如果看到 `no recovery record for this TV and list`，**不要继续执行恢复命令**。先查电视是否换过 IP，仓库或清单是否挪过位置。没有记录时脚本会启用清单中的所有包，连原先手动停用的也会打开，三项动画缩放则统一设为 `1.0`。

确认预览里的包名和主屏组件都对，再按系统选一条：

```bash
# Android TV
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt

# Google TV：第二个参数为备用的原厂桌面包名
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt com.google.android.apps.tv.launcherx
```

重启电视，按主页键看看原桌面是否回来，再试语音、投屏和常用应用。恢复不会卸载新桌面，也不撤销手动改过的屏保。要移除新桌面，先换掉它提供的屏保，再进「设置 → 应用」卸载。电脑连不上电视时，也可以在这里手动启用原桌面。

固件更新可能重新启用预装包。需要时先用 `tools/check.py` 比对差异，不要直接加 `--fix` 重做。每次操作结束都记得关闭 USB 和网络调试。
