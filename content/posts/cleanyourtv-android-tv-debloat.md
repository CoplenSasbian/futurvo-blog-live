---
title: 不 root 清理 Android TV / Google TV 广告与预装推荐并更换桌面：CleanYourTV 的 ADB 停用、安装与恢复流程
date: 2026-12-24T18:00:00+08:00
summary: CleanYourTV 通过 Wi-Fi ADB 停用 Android TV / Google TV 的广告、跟踪和预装推荐，并安装自带桌面。本文介绍适用设备、上手步骤与恢复方法。
tags:
  - Android TV
  - Google TV
  - 去广告
  - CleanYourTV
cover: /images/cleanyourtv-android-tv-debloat/cover.svg
pinned: false
---

CleanYourTV 是一套通过 Wi-Fi ADB 停用 Android TV / Google TV 主屏广告、跟踪、推荐流和预装冗余，并能安装自带桌面的工具。官方 README 的流程不 root、不接线、不卸载任何包，改坏了可以用脚本恢复。它适合想减少电视广告和预装推荐、并且能开启开发者选项与 ADB 调试的电视或盒子用户。本次未实机验证，以下流程和效果说明来自官方 [README](https://github.com/Gathin23/cleanyourtv)、[cleanyour.tv](https://cleanyour.tv) 与 [v3.8.0 Release](https://github.com/Gathin23/cleanyourtv/releases/tag/v3.8.0)（2026-12-21 发布）。

## 它如何工作
![CleanYourTV 通过 ADB 备份、停用、安装桌面并保留恢复路径的流程](/images/cleanyourtv-android-tv-debloat/adb-flow.svg)

*图：CleanYourTV 的主要路径是备份、逐项停用、更换桌面和验证恢复，而不是 root 后删除系统文件。*

工具使用 Android 的调试桥 ADB：电视开启 USB/网络调试并允许电脑连接一次后，电脑端通过标准调试接口操作，不必 root 或拆机。官方流程分三步：先备份已安装包和设置，`tools/disable.sh` 在改动前会把电视原状态记录到电脑的 `~/.cleanyourtv/`；再用 `pm disable-user` 停用包，不卸载，恢复脚本可撤销每一步；最后安装一个小型原生 launcher 并设为默认主屏，官方描述其布局类似 Apple TV 主屏。各品牌预装包不同，官方 Quick start 让编码助手先在电视上发现包名、逐项解释，并在改动前征求确认，不套用固定清单。

## 适用与不适用
- **Android TV / Google TV**：能开启开发者选项与 USB/网络调试的设备，可使用停用包与更换默认桌面的完整流程。
- **三星 Tizen、LG webOS、Roku、Vizio、Hisense VIDAA**：没有 ADB，官方不支持，CleanYourTV 无法运行；官方给这些平台的遥控器关闭跟踪说明见 [cleanyour.tv/not-android](https://cleanyour.tv/not-android)。
- **Fire OS / Fire TV**：不允许第三方 launcher 接管默认主屏，“停用 + 换桌面”完整流程不适用，不要照搬；停用命令在不同 Fire 型号上的支持程度也不同。

## 下载与文件
官方入口只有网站 [cleanyour.tv](https://cleanyour.tv) 和仓库 [Gathin23/cleanyourtv](https://github.com/Gathin23/cleanyourtv)。官方 README 提示项目不在任何应用商店发布 App，也有非本项目运营的同名域名，下载前核对域名、Release 版本号和日期，并查看仓库 LICENSE（GitHub 许可字段为 NOASSERTION）。官方 Quick start 推荐克隆仓库并在编码助手中打开该文件夹：

```bash
git clone https://github.com/Gathin23/cleanyourtv
```

不要只复制 `PROMPT.md`：备份、主屏保护与恢复记录由仓库里的 `tools/disable.sh`、`launcher/build-and-install.sh` 等脚本提供，而不是助手临时编写。也可在 [v3.8.0 Release](https://github.com/Gathin23/cleanyourtv/releases/tag/v3.8.0) 页面获取该版本文件。

## 准备电脑与连接电视
走编码助手路线时，先让电脑和电视连同一 Wi-Fi 并保持电视开机，电脑要有 shell 环境、Python 3、JDK 17–22（带 `jlink` 的完整 JDK；官方说明 JDK 23 及以上无法用于其 Gradle 8.9 构建）、Android SDK platform 34 与 build-tools 34.0.0 或更新的 34.x，然后把 `PROMPT.md` 交给编码助手并填入电视型号。不用编码助手时，按官方 README 的 “Doing it by hand” 手动执行，先建环境并填入电视 IP（`192.168.1.50` 是官方示例，换成你的）：

```bash
python3 -m venv tools/venv && tools/venv/bin/pip install -r tools/requirements.txt
export TV_HOST=192.168.1.50
```

电视端先在开发者选项打开调试：**设置 → 设备偏好设置 → 关于 → 在 Build（版本号）上按 OK 键七次 → 返回 → 开发者选项 → 打开 USB 调试**；有网络调试或 ADB 调试开关也一并打开。部分 Sony 电视在 **设置 → 系统 → 关于 → Android TV OS build**，开发者选项中只有 ADB 调试，打开即可。电脑端按 Quick start 或手动流程连接，电视出现 “Allow USB debugging?” 时允许这台电脑；手动路线可用 `tools/venv/bin/python -I tools/tv.py --probe` 确认连接、型号和系统版本。若电视只提供配对码式无线调试（如 Chromecast with Google TV、Google TV Streamer），官方说明需先用标准 `adb` 配对，再按 “Doing it by hand” 和 `tools/native-adb.md` 连接；不同品牌的调试入口、端口和配对方式不同，以电视屏幕和官方文档为准。（命令为官方 shell 形式，Windows 的路径与变量写法以官方文档为准。）

## 停用包与更换桌面
官方 Quick start 的顺序是：编码助手先备份，再发现并逐项确认要停用的包，执行停用，然后构建、安装 launcher 并设为默认主屏，每步从电视拉取截图检查。手动路线先用 `tools/venv/bin/python -I tools/tv.py 'pm list packages'` 列出电视上的包，再运行：

```bash
tools/disable.sh examples/xiaomi-mi-tv-4a/debloat.txt
launcher/build-and-install.sh
```

`examples/xiaomi-mi-tv-4a/debloat.txt` 是官方仓库的示例列表，底层通过 `pm disable-user` 停用，不卸载。`examples/` 下的列表是按型号的贡献者参考，包名因品牌、系统和固件而异，要逐项确认你电视上实际的应用。停用可能影响语音助手、Chromecast/投屏和系统更新，确认前想清楚是否保留这些功能，不要停用自己不理解的系统组件。

**不要在新 launcher 安装并正常运行前停用原厂桌面**，否则主屏可能落到工厂测试应用或进入无桌面状态；官方脚本按安全顺序处理，手动操作也要先确认新桌面可用，再处理原厂桌面。完成后重启电视。

## 检查与恢复
重启后按官方 Quick start 逐项确认：新 launcher 已是默认主屏，主屏、应用列表和输入切换正常；常用流媒体应用能启动和更新，再按实际使用检查 Chromecast/投屏、语音助手、系统更新、应用商店和厂商服务。记录停用前后的包列表和主屏截图，作为对比与恢复依据。

CleanYourTV 提供恢复脚本，重新启用被停用的包并恢复原厂主屏。下方 `examples/<your-tv>/debloat.txt` 换成你实际应用的列表：

```bash
# Android TV
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt

# Google TV：第二个参数指定原厂主屏组件
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt com.google.android.apps.tv.launcherx
```

恢复时按官方 “Restoring your TV” 说明重放 `~/.cleanyourtv/` 里的记录：你之前自行停用的包仍保持停用，主屏交还原来拥有它的组件。恢复后重启电视，确认原厂桌面、被停用的包和相关设置都回来，再检查语音、投屏和常用应用。恢复不会自动卸载 launcher，要移除可在电视的 设置 → 应用 中卸载；电脑不可用或连不上电视时，也可在电视 设置 → 应用 中重新启用被停用的包。若验证或恢复后发现语音、投屏、更新或桌面异常，先用恢复脚本回退。恢复记录的细节、原厂 launcher 参数和无记录时的行为见仓库 `docs/restore.md`。

## 注意事项
- **系统更新会还原改动**：官方说明，固件更新会在清理后的系统上重新安装被停用的包、把主屏恢复为原厂 launcher，并可能加入列表中没有的新预装。更新后需重新开启 ADB，用 `tools/check.py` 与已应用的列表对比，必要时加 `--fix` 重新应用；示例命令为 `TV_HOST=192.168.1.50 tools/venv/bin/python -I tools/check.py examples/xiaomi-mi-tv-4a/debloat.txt`。
- **主屏异常先恢复**：若主屏落到工厂测试应用或无桌面，优先运行恢复脚本，或在电视 设置 → 应用 中重新启用原厂桌面组件。
- **收尾关闭 ADB**：停用、验证和恢复全部完成后，在电视开发者选项中关闭 USB/网络（ADB）调试；不要让网络 ADB 端口长期开放，只允许信任的电脑连接。
- **内容边界**：这套工具只处理停用广告、遥测、预装冗余和更换桌面，不涉及破解付费内容。
