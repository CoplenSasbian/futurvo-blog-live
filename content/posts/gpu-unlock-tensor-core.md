---
title: "想让本地大模型回话更快，值得装 gpu-unlock 吗？"
date: 2026-12-24T16:00:00+08:00
summary: "等很久才出第一个字，和回答时一个字一个字往外蹦，慢在不同的地方。先分清是哪一种，再决定要不要动 Linux 启动项。"
tags:
  - AI
  - 本地部署
  - gpu-unlock
  - NVIDIA
  - Linux
recommend: 28
cover: /images/gpu-unlock-tensor-core/cover.svg
pinned: false
---

看本地大模型慢在哪儿，贴一篇长文让它写摘要就知道了。

**第一个字很快就出来，后面却慢吞吞的？** 如果你用 Ollama 跑量化 GGUF，我不建议为了这件事装 gpu-unlock。单人对话逐个生成 token 时，常常要等显存把数据读出来。矩阵算得再快，也省不下这段时间。

**要等很久才开始回答？** 如果模型已经加载好，换成短问题就能马上开口，那才值得测测长文的处理速度。这一步叫预填充（prefill），能并行处理许多位置，更有机会用上额外的算力。

## 算力翻倍，能省几秒？

gpu-unlock 是一个 Linux 内核模块，针对部分 GeForce 的 FP16、BF16、TF32 矩阵运算限制。它在 NVIDIA 驱动加载前生效，不刷 VBIOS，也不替换原驱动。

假设读完长文要 6 秒，生成摘要要 54 秒。即使预填充快了 50%，读长文只要 4 秒，整次对话也只是从 60 秒变成了 58 秒。

这是算例。下表是 [gpu-unlock 2.0.0 项目汇总的用户报告](https://github.com/Zagitta/gpu-unlock#what-you-get)，不是本文实测。

| 任务 | 报告中的变化 |
| --- | --- |
| 长提示词预填充 | 吞吐约 +25%–55% |
| 量化 GGUF | 约 0–15%，主要在长上下文 |
| 受显存带宽限制的逐字生成 | 基本不变 |
| BF16 微调 | 约 +25%–50% |
| FP16/BF16 出图 | 约 +30%–55% |

所以我更愿意把它推荐给每天批量出图、做微调的人。至于游戏、普通 FP32 CUDA 任务，不值得为此改启动项。

## 打算试，先保留原来的启动项

项目只支持 Linux。RTX 30 系的支持相对成熟，20 和 40 系仍属实验性，50 系不支持。笔记本只列了 RTX 3070、3080、4050、4060 Laptop GPU，独显断电后设置还可能失效。先核对[具体型号](https://github.com/Zagitta/gpu-unlock#supported-gpus)。

记录一轮原始耗时，确认能从引导菜单退回原配置，并检查 Secure Boot 对第三方模块的要求。如果这台机器不能冒重启失败的风险，就停在这里。

![gpu-unlock 在 Linux 上的安装、验证与回退流程](/images/gpu-unlock-tensor-core/install-flow.svg)

```sh
git clone https://github.com/Zagitta/gpu-unlock
cd gpu-unlock
make install
```

`make install` 会下载依赖并请求安装权限。安装后，在原有内核参数后追加 `gpu_unlock.targets=all`，它会处理所有受支持且尚未绑定驱动的显卡。多卡机只试一张，可用 `lspci -D` 查地址，把 `all` 换成实际地址，例如 `0000:21:00.0`。

- **GRUB（Debian/Ubuntu/Mint）**：编辑 `/etc/default/grub` 的 `GRUB_CMDLINE_LINUX_DEFAULT`，再执行 `sudo update-grub`。
- **GRUB（Arch/CachyOS）**：编辑后执行 `sudo grub-mkconfig -o /boot/grub/grub.cfg`。
- **Fedora/RHEL**：执行 `sudo grubby --update-kernel=ALL --args="gpu_unlock.targets=all"`。
- **systemd-boot**：在启动项的 `options` 行追加参数，可用 `bootctl status` 查看启动项位置。
- **UKI / 自动生成启动项**：把参数写入 `/etc/kernel/cmdline`，然后重新生成启动镜像或启动项。

## 跑同一个任务，再决定留不留

重启后查看本次启动的内核日志：

```sh
journalctl -k -b | grep gpu_unlock
```

确认目标卡没有被跳过，再用 `lspci -nnk -s 0000:21:00.0` 检查驱动是否为 `nvidia`，地址换成你自己的。

用同一个模型、同样长度的输入和输出再跑几次，两轮都不要复用提示词缓存。分别记下等第一个字的时间、生成速度和总耗时，也看看温度。

如果只是跑分变了，手头的活儿没快多少，就在引导菜单里临时删掉 `gpu_unlock.targets=…` 启动一次。确定不用了，再从配置里移除它、更新启动项，或卸载模块包。
