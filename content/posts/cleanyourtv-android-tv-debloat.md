---
title: "用 CleanYourTV 停用 Android TV 预装应用并恢复原桌面"
date: 2026-12-24T18:00:00+08:00
summary: "在自家的 Android TV 或 Google TV 上，通过 Wi-Fi 核对预装包，停用与主屏推荐有关的应用。换桌面前先测试语音和投屏，恢复时用原清单预览改动。"
tags:
  - Android TV
  - Google TV
  - 去广告
  - CleanYourTV
recommend: 32
cover: /images/cleanyourtv-android-tv-debloat/cover.svg
pinned: false
---

[CleanYourTV](https://cleanyour.tv) 是一组在电脑上运行的脚本，用来减少 Android TV 和 Google TV 主屏上的广告和推荐。它通过 Wi-Fi 连接你自己的电视，借助 Android 调试桥（ADB）停用清单里指定的预装应用，不需要 root，也不卸载系统包。

如果只想少看几排推荐，可以保留原厂桌面，先看停用相关应用后的效果。想改变按下遥控器主页键后看到的整个界面，才需要考虑安装新桌面。这里处理的是主屏内容，范围不包括视频应用里的片中广告。

![CleanYourTV 通过 ADB 备份、停用、安装桌面并保留恢复路径的流程](/images/cleanyourtv-android-tv-debloat/adb-flow.svg)

以下按 [CleanYourTV 项目](https://github.com/Gathin23/cleanyourtv)的 [v3.8.0 发布版](https://github.com/Gathin23/cleanyourtv/releases/tag/v3.8.0)整理，未在电视上实测。Fire TV 不能照搬换桌面的步骤。三星 Tizen、LG webOS 等没有 ADB，可参考[用遥控器关闭跟踪的办法](https://cleanyour.tv/not-android)。

## 在电脑上读取电视的应用列表

动手前，给主屏截一张图，试一次语音搜索、手机投屏和输入源切换。比如平时能把手机里的视频投到电视上，停用后也要用同一部手机试到画面播出来，不能只看主屏上的图标还在不在。

让电脑和自家的电视连上同一个可信 Wi-Fi，记下电视的 IP 地址。在电视「设置 → 设备偏好设置 → 关于」里选中版本号，连按七次 OK，回到开发者选项，打开 USB 调试和机型提供的网络调试。只批准自己这台电脑发起的连接。电视只提供无线配对码时，先按[配对说明](https://github.com/Gathin23/cleanyourtv/blob/v3.8.0/tools/native-adb.md)连接。

从发布页下载完整源码并解压，在电脑上准备好 Python 3。下面用 Bash，PowerShell 用户请对照 [Windows 命令](https://github.com/Gathin23/cleanyourtv/blob/v3.8.0/README.md#doing-it-by-hand)。进入仓库目录，把 `192.168.1.50` 换成刚记下的电视地址。

```bash
python3 -m venv tools/venv && tools/venv/bin/pip install -r tools/requirements.txt
export TV_HOST=192.168.1.50
tools/venv/bin/python -I tools/tv.py --probe
tools/venv/bin/python -I tools/tv.py 'pm list packages'
```

第一行在 `tools/venv` 里安装脚本依赖。`TV_HOST` 指定本次要连接的电视，后面的命令还要用到它，继续用同一个终端。`--probe` 用来检查连接，最后一行列出电视上的应用包名。确认连对了电视，保存这份列表。

## 按机型核对清单，再停用预装包

在 `examples/` 里找对应机型的清单。系统用包名识别应用，电视菜单里的应用名称不能直接拿来填清单。即便型号相同，固件和预装包也可能不同。逐项对照刚才的列表，只把确认不需要的包留在停用清单里。语音、投屏、系统更新所需的包以及用途不清楚的包都不要停用。

接下来只用 `pm disable-user` 方式停用应用，对应的恢复操作是 `pm enable`。如果清单要求用 `pm hide` 隐藏应用，先停下来。`pm enable` 不能取消隐藏，要按该机型的说明确认能否用 `pm unhide` 恢复。

下面用小米电视 4A 的清单路径举例，执行前换成自己核对过的那一份：

```bash
tools/disable.sh examples/xiaomi-mi-tv-4a/debloat.txt
```

脚本会在改动前把每个包的状态、原来的主屏组件和三项动画缩放值记录到电脑的 `~/.cleanyourtv/`。**保留这个目录、当时的电视地址和原路径上的清单。** 恢复时脚本要按地址和清单查记录，另存到别处的同内容清单也可能匹配不上。

现在对照截图看推荐有没有减少，再试语音搜索、投屏和输入源切换。少了推荐却用不了语音，就先按下文恢复。常用功能都正常，主屏也合用，到这里就可以关闭调试了。

## 安装新桌面并测试主页键（可选）

在电脑上准备完整的 JDK 17–22、Android SDK platform 34 和 build-tools 34.x，按项目说明运行 `launcher/build-and-install.sh`。用遥控器按主页键，检查能否进入新桌面、打开常用应用并返回。

在确认新桌面可用前，别手动停用原厂桌面。否则按主页键可能没反应，甚至进入工厂测试应用。

## 恢复原桌面和应用状态

假设清单里有两个包，一个早就被你手动停用，另一个这次才停用。恢复时只该重新启用第二个。先按[恢复文档](https://github.com/Gathin23/cleanyourtv/blob/v3.8.0/docs/restore.md)在电脑上预览命令，这一步不会向电视发送命令。把下文中的示例地址和整个 `examples/<your-tv>/debloat.txt` 换成当时用的地址和清单路径。

```bash
TV_HOST=192.168.1.50 tools/venv/bin/python -I tools/recovery.py --commands examples/<your-tv>/debloat.txt
```

如果看到 `no recovery record for this TV and list`，**不要继续执行恢复命令**。检查电视是否换过 IP，仓库或清单是否挪过位置。缺少记录时，恢复脚本会启用清单里的所有包，上例中两个包都会打开，三项动画缩放也会统一设成 `1.0`。

确认预览中要启用的包和原主屏组件都对，再核实当前连接的仍是自己的那台电视，按系统选一条执行：

```bash
# Android TV
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt

# Google TV：第二个参数为备用的原厂桌面包名
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt com.google.android.apps.tv.launcherx
```

重启电视，按主页键检查原桌面，复试语音、投屏、输入源切换和常用应用。电脑连不上电视时，也可以用遥控器进「设置 → 应用」手动启用原桌面。

恢复脚本会留下新桌面，也不会撤销手动改过的屏保。如果选过新桌面提供的屏保，先换成其他屏保，再到「设置 → 应用」卸载新桌面。

每次操作结束都要关闭 USB 和网络调试。以后固件更新若让推荐重新出现，可以用 `tools/check.py` 查看哪些预装包又启用了，按新固件重新核对，不要直接加 `--fix` 重做。
