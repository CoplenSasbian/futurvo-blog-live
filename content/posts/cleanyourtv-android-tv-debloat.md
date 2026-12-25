---
title: 不 root 清理 Android TV / Google TV 广告与预装推荐并更换桌面：CleanYourTV 的 ADB 停用、安装与恢复流程
date: 2026-12-24T00:00:00+08:00
summary: CleanYourTV 通过 Wi-Fi ADB 停用 Android TV / Google TV 上的广告、跟踪和预装冗余，并安装类 Apple TV 风格的桌面，支持恢复。本文介绍适用设备、原理、准备步骤、使用与恢复流程；真机实测待有电视或盒子后补充。
tags:
  - Android TV
  - Google TV
  - 去广告
  - CleanYourTV
cover: /images/cleanyourtv-android-tv-debloat/cover.svg
pinned: false
---

Android TV / Google TV 主屏上的广告行、推荐流和预装应用，是 CleanYourTV 要处理的对象。读完本文，你可以在不 root、不拆机接线的情况下，通过同一 Wi-Fi 下的 ADB 停用厂商遥测、广告服务、内容推荐和预装包，安装工具自带的桌面，并在效果不合适时恢复被停用的包和原厂桌面。工具通过 `pm disable-user` 停用包而不是卸载，官方 README 给出了备份、逐项确认、停用、安装桌面和恢复的流程。停用可能影响语音助手、Chromecast/投屏和系统更新，需要逐项确认并保留恢复路径。

版本与核对口径：本文核对日期为 2026 年 12 月 24 日；官方最新 Release 为 v3.8.0（2026 年 12 月 21 日发布），代码仓库为 [Gathin23/cleanyourtv](https://github.com/Gathin23/cleanyourtv)，官方网站为 [cleanyour.tv](https://cleanyour.tv)。仓库许可证字段为 NOASSERTION，使用或再分发前应查看仓库中的 LICENSE。本文依据官方公开资料整理，目前缺少 Android TV / Google TV 真机或电视盒子：官方 README 对功能、流程和桌面效果的描述属于官方口径，本文未做真机基准、启动速度或资源占用测试，也没有前后对比截图；真机去广告效果与恢复验证见文末“待真机验证”，在有真机和截图前不代表实测结果。

## 适用设备与支持范围

CleanYourTV 面向运行 **Android TV** 或 **Google TV**、并能开启开发者选项和 ADB 调试的电视或电视盒子。完整的停用包与更换桌面流程只适用于这类设备。

| 设备或系统 | 官方支持情况 |
| --- | --- |
| Android TV / Google TV，可开启开发者选项与 USB/网络调试 | 支持停用包与更换默认桌面的完整流程 |
| 三星 Tizen、LG webOS、Roku、Vizio、Hisense VIDAA | 没有 ADB，官方明确不支持，CleanYourTV 无法在这些平台运行；官方为这些平台提供用遥控器关闭跟踪的说明：[cleanyour.tv/not-android](https://cleanyour.tv/not-android) |
| Fire OS / Fire TV | Fire OS 不允许第三方 launcher 接管默认主屏，本文“停用 + 换桌面”的完整流程不适用，不要按 Android TV / Google TV 的方式更换默认桌面；停用命令在不同 Fire 型号上的支持程度不同 |

开始前还需要：电视或盒子与电脑连接到同一 Wi-Fi，电视保持开机；电脑具备 shell 环境。使用编码助手和官方 Quick start 构建 launcher 时，官方要求安装 Python 3、JDK 17–22（含 `jlink` 的完整 JDK；官方说明 JDK 23 及更新版本无法用于其 Gradle 8.9 构建）、Android SDK platform 34 与 build-tools 34.0.0 或更新的 34.x。不使用编码助手时，可以按官方 README 的 “Doing it by hand” 手动执行，对应命令见下文。

## 它如何工作

![CleanYourTV 通过 ADB 备份、停用、安装桌面并保留恢复路径的流程](/images/cleanyourtv-android-tv-debloat/adb-flow.svg)

*图：CleanYourTV 的主要路径是备份、逐项停用、更换桌面和验证恢复，而不是 root 后删除系统文件。*

CleanYourTV 使用 Android 的调试桥 ADB。在电视开发者选项中打开 USB/网络调试、并允许电脑连接一次后，电脑端工具通过标准 Android 调试接口执行操作。官方 README 把流程分为三步：

| 步骤 | 工具做什么 |
| --- | --- |
| 备份 | 记录已安装包列表和设置；`tools/disable.sh` 在改动前会把电视原来的状态写入电脑上的 `~/.cleanyourtv/` 目录 |
| 停用 | 用 `pm disable-user` 停用厂商遥测、广告服务、内容推荐行和预装冗余；不卸载任何包，恢复脚本可以撤销每一步 |
| 安装桌面 | 安装一个小型原生 launcher，并设为默认主屏；官方描述其布局类似 Apple TV 主屏 |

官方 README 的口径是“不 root、不接线、不卸载、可一行恢复”。不同品牌的预装包和包名不同，因此官方 Quick start 让编码助手先在电视上发现这些包，逐项解释并在改动前征求确认，而不是套用一份固定清单。

## 获取与核对文件

官方入口只有两个：网站 [cleanyour.tv](https://cleanyour.tv) 和代码仓库 [Gathin23/cleanyourtv](https://github.com/Gathin23/cleanyourtv)。官方 README 提示，项目不在任何应用商店发布 App，也有非本项目运营的同名域名；下载前核对域名、Release 版本号和发布日期，并查看仓库 LICENSE（GitHub 许可证字段为 NOASSERTION）。

官方 Quick start 推荐克隆仓库并在编码助手中打开该文件夹：

```bash
git clone https://github.com/Gathin23/cleanyourtv
```

也可以在 [v3.8.0 Release](https://github.com/Gathin23/cleanyourtv/releases/tag/v3.8.0) 页面获取该版本的文件。官方说明需要克隆仓库而不是只复制 `PROMPT.md`，因为编码助手会复用仓库中的 `tools/disable.sh` 和 `launcher/build-and-install.sh`；备份、主屏保护与恢复记录都由这些仓库脚本提供，而不是由助手临时编写。

## 准备电脑环境

使用编码助手时，按官方 Quick start 准备好同一 Wi-Fi、shell、Python 3、JDK 17–22 和 Android SDK platform 34 / build-tools 34，然后把仓库中的 `PROMPT.md` 交给编码助手并填入电视型号。

不使用编码助手时，官方 README 的 “Doing it by hand” 给出了手动命令。先建立虚拟环境、安装依赖并指定电视的 IP：

```bash
python3 -m venv tools/venv && tools/venv/bin/pip install -r tools/requirements.txt
export TV_HOST=192.168.1.50
```

> 本文中的手动命令均来自官方 README 的 “Doing it by hand” 与 “Restoring your TV”，未在真机或电脑上实跑；`192.168.1.50`、`xiaomi-mi-tv-4a`、`<your-tv>` 等都是官方示例或占位符，使用时替换为你的电视 IP、型号和实际应用的列表。命令为官方 shell（macOS/Linux）形式，Windows 的路径与环境变量写法以官方文档为准。

## 首次连接电视

先在电视上打开调试。官方 Quick start 给出的路径是：

**设置 → 设备偏好设置 → 关于 → 在 Build（版本号）上按 OK 键七次 → 返回 → 开发者选项 → 打开 USB 调试**；如果看到网络调试或 ADB 调试开关，也一并打开。部分 Sony 电视为 **设置 → 系统 → 关于 → Android TV OS build**，其开发者选项中只有 ADB 调试，打开即可。过程中保持电视开机。

然后在电脑端按 Quick start 或手动流程连接；电视上出现 “Allow USB debugging?”（允许 USB 调试）提示时，确认允许这台电脑连接。手动方式可用官方探测命令确认连接、型号和系统版本：

```bash
tools/venv/bin/python -I tools/tv.py --probe
```

如果电视只提供配对码式的无线调试（如 Chromecast with Google TV、Google TV Streamer），官方文档说明需先用标准 `adb` 完成配对，再按 “Doing it by hand” 和 `tools/native-adb.md` 的方式连接；不同品牌的调试入口、端口和配对方式不同，以电视屏幕显示和官方文档为准。

## 备份、逐项停用与更换桌面

官方 Quick start 的流程是：编码助手先备份，再发现并逐项确认要停用的包、执行停用，然后构建并安装 launcher、设为默认主屏，并用从电视拉取的截图检查每一步。手动操作对应以下官方命令（示例列表为 `examples/xiaomi-mi-tv-4a/debloat.txt`）：

- 列出电视上的包：

  ```bash
  tools/venv/bin/python -I tools/tv.py 'pm list packages'
  ```

- 应用一份停用列表（底层通过 `pm disable-user` 停用，不卸载）：

  ```bash
  tools/disable.sh examples/xiaomi-mi-tv-4a/debloat.txt
  ```

- 构建 launcher、安装并设为默认主屏：

  ```bash
  launcher/build-and-install.sh
  ```

官方在 `examples/` 下按型号提供贡献者整理的列表作为参考，但包名因品牌和固件而异，不能把一份固定清单套用到所有电视。逐项确认你实际使用的应用，以及是否保留语音助手、Chromecast/投屏和系统更新；不要停用自己不理解的系统组件。

关于桌面顺序，官方明确提醒：不要在新 launcher 安装并正常运行之前停用原厂桌面，否则主屏可能落到工厂测试应用或进入无桌面状态；`launcher/build-and-install.sh` 等脚本会按这个安全顺序处理，手动操作时也应先确认新桌面可用，再处理原厂桌面。完成后重启电视。

## 验证结果

重启电视后，按官方 Quick start 的检查项逐项确认：

- 新 launcher 已成为默认主屏，主屏、应用列表和输入切换正常。
- 常用流媒体应用可以正常启动和更新；Chromecast/投屏、语音助手、系统更新、应用商店和厂商服务按实际使用情况检查。
- 记录停用前后的包列表、主屏截图和功能检查结果，作为对比和恢复依据。

在缺少真机的情况下，这些是待执行的检查清单，而不是已经完成的实测结论；去广告效果、启动速度和资源占用均未做基准。

## 恢复与回退

CleanYourTV 提供恢复脚本，用于重新启用被停用的包并恢复原厂主屏。官方恢复文档要求保留你应用的那份列表。恢复命令如下（`examples/<your-tv>/debloat.txt` 换成你实际应用的列表）：

```bash
# Android TV
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt

# Google TV：第二个参数指定原厂主屏组件
TV_HOST=192.168.1.50 tools/restore.sh examples/<your-tv>/debloat.txt com.google.android.apps.tv.launcherx
```

恢复行为以官方 README 的 “Restoring your TV” 为准：

- `tools/disable.sh` 改动前会把电视原来的状态记录在电脑的 `~/.cleanyourtv/` 目录，恢复时重放这份记录；你之前自行停用的包仍保持停用，主屏会交还给原来拥有它的组件。
- 恢复后重启电视，确认原厂桌面、被停用的包和相关设置都已回来，再检查语音、投屏和常用应用。
- 恢复不会自动卸载 launcher；如果要把它从电视移除，在电视的 设置 → 应用 中卸载。
- 如果电脑不可用或连不上电视，也可以在电视自带的 设置 → 应用 中重新启用被停用的包。

恢复记录包含的内容、原厂 launcher 参数以及无记录时的行为，见仓库 `docs/restore.md`。

## 风险、故障与关闭 ADB

如果验证或恢复后发现语音、投屏、更新或桌面异常，可先用上一节的恢复脚本回退；其余限制、故障处理和收尾如下。

- **固件与系统更新**：官方说明，固件更新会在清理后的系统上重新安装被停用的包、把主屏恢复为原厂 launcher，并可能加入列表中没有的新预装。更新后需重新开启 ADB，用 `tools/check.py` 与已应用的列表对比，必要时用 `--fix` 重新应用：

  ```bash
  TV_HOST=192.168.1.50 tools/venv/bin/python -I tools/check.py examples/xiaomi-mi-tv-4a/debloat.txt
  ```

- **设备与包名差异**：不同品牌、系统版本和固件的包名不同，`examples/` 列表是按型号的贡献样本，不能替代在实际电视上的检查；不要停用自己不理解的系统组件。
- **桌面顺序故障**：不要在新 launcher 安装并运行前停用原厂桌面，否则可能进入工厂测试应用或无主屏；官方脚本按安全顺序处理。若主屏异常，优先运行恢复脚本，或在电视 设置 → 应用 中重新启用原厂桌面组件。
- **关闭 ADB 调试**：停用、验证和恢复全部完成后，在电视开发者选项中关闭 USB/网络（ADB）调试；不要让网络 ADB 端口长期开放，只允许信任的电脑连接。
- **内容边界**：本文只讨论停用广告、遥测、预装冗余和更换桌面，不涉及破解付费内容。

## 待真机验证

目前缺少 Android TV / Google TV 真机或电视盒子，以下项目无法实测，待有目标设备后补充：

- 电视/盒子的品牌、型号、Android TV OS 版本和当前桌面 launcher。
- 无线 ADB 的配对、连接与电视端授权过程，以及不同品牌的调试入口。
- 停用前后的包清单、主屏与推荐流截图、开机广告和推荐流的实际变化。
- 常用流媒体应用的启动与更新、Chromecast/投屏、语音助手和系统更新检查。
- 恢复脚本执行、原厂桌面与被停用包回退后的重启验证，以及失败案例。

模拟器只能演示 ADB 连接和停用流程，没有厂商预装广告和真实 OEM 主屏，不能代表真机去广告效果。

资料来源：[Gathin23/cleanyourtv README](https://github.com/Gathin23/cleanyourtv) · [v3.8.0 Release](https://github.com/Gathin23/cleanyourtv/releases/tag/v3.8.0) · [cleanyour.tv](https://cleanyour.tv)
