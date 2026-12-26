---
title: "本地运行 Qwen4-35B-A3B：按内存和显存选量化，用 llama.cpp 验证"
date: 2026-12-26T11:50:00+08:00
summary: "Qwen4 每次只激活约 3B 参数，下载时仍要准备完整的 35B 模型。对照 Unsloth 各档 GGUF 的内存需求，再看 RTX 3080 Ti 12GB 搭配 32GB 内存运行 UD-IQ2_XXS 的命令、占用和冷启动表现。"
tags:
  - AI
  - Qwen4
  - 本地推理
  - Unsloth
  - 量化
  - Hugging Face
cover: /images/qwen4-35b-a3b-local/cover.svg
recommend: 88
---

Qwen4-35B-A3B 可以读代码、解释函数，也支持看图和配合编程工具完成多步任务。在本地运行时，同一个模型有 2-bit、3-bit、4-bit 等不同的量化版本可选。要选出合适的一份，先看机器能装下哪几档，再拿自己的任务比较回答质量。

## 35B 和 A3B 分别影响什么

Qwen4-35B-A3B 采用混合专家架构（MoE）。模型里有多组称为「专家」的神经网络。处理一个 token（模型切分文本后的一个单位）时，路由器只选其中一部分参与计算。模型总共有约 350 亿个参数（35B），每个 token 实际激活约 30 亿个（A3B）。

比如让它解释一个函数，读到变量名、条件判断和注释时，选中的专家可能不同。这样每步计算用到的参数比同规模的稠密模型少，但下一步可能要用另一组专家，下载时仍要准备完整模型。**按 3B 小模型估算存储和内存，会漏掉暂时没参与计算的权重。**

**量化**用更少的位数表示模型权重，让文件更小、加载时占用的空间更少。位数降得太低，权重的精度损失可能影响回答，表现为漏掉条件、答错或反复生成同一句话。

## 按可用空间选 GGUF

GGUF 是 llama.cpp 能读取的模型文件格式。Unsloth 在 2026 年 12 月 8 日更新的本地运行指南中，给出了 Dynamic v3.1 GGUF 各量化档的大致需求：

| 量化 | 内存/显存需求 |
| --- | ---: |
| 1-bit | 10–11 GB |
| 2-bit | 12–16 GB |
| 3-bit | 17–19 GB |
| 4-bit | 21–25 GB |
| 5-bit | 26–28 GB |
| 6-bit | 29–31 GB |
| 8-bit | 41 GB |

先看机器运行日常软件后还剩多少空间。Mac 的统一内存要和系统、应用共享；独显电脑可以把一部分模型层放进显存，其他层留在系统内存，由 CPU 参与计算。即使两台机器的总容量相同，能放进显卡的层数也可能不同。

按 Unsloth 的建议，可以这样挑第一份文件：

- **32GB 以上**可以试 `UD-Q4_K_XL`。
- **24GB 统一内存 Mac 或 24GB 显卡**（RTX 4090 / RX 7900 XTX）先试 4-bit `UD-IQ4_XS`。
- **18GB 总内存**先用 3-bit `UD-IQ3_XXS`，缩短上下文，给对话缓存留空间。
- **16GB 显卡**（RTX 5080 / RX 9070 XT）可以试 2-bit，或者配合系统内存试 3-bit `UD-Q3_K_XL`。表里 3-bit 的估算已经超过 16GB，不能指望全放进显存。
- **内存和显存合计只有 12GB**，指南给出的候选是 `UD-IQ2_XXS`，处在 2-bit 估算范围的下限。下文实测另有 32GB 系统内存，不能据此确认总共 12GB 的机器能跑。

### 为什么下载文件可能比表里写的大

Qwen4 还带有一张 n-gram embedding 表（Engram），按连续的几个 token 查找对应的向量。Unsloth 的方案会自动把这张表放在 SSD 上，按需读取。Unsloth 称这样能节省 30% 以上的 RAM/VRAM。表仍然占磁盘空间，SSD 较慢或需要频繁读盘时也会拖慢推理。

下面这份 2-bit 模型就占了 21.79 GB 磁盘空间。`IQ2_XXS` 的 2.0625 bpw 指这种量化格式平均每个权重所用的位数，不能直接拿它乘以总参数量，推算包含查找表在内的整份下载大小。

## 在 RTX 3080 Ti 上用 llama.cpp 试跑

我用 12GB 独显和 32GB 内存搭配 `UD-IQ2_XXS` 做短文本问答，比较首次加载和系统缓存已有模型数据时的表现。

测试环境：Windows 11 专业版 Insider Preview 26H2（Build 26340）、AMD Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存、NVIDIA GeForce RTX 3080 Ti 12 GB（Vulkan0 报告 12084 MiB，开始时 11316 MiB 可用）。

运行时是 llama.cpp build `b1-525dba5`，用 Vulkan 后端。构建环境为 MSVC 19.44.35230、CMake 3.29.3、Ninja 1.12.0、Vulkan SDK 1.4.341.1。

从 Hugging Face 上的 [`unsloth/Qwen4-35B-A3B-GGUF`](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF) 下载 `UD-IQ2_XXS` 的两个分片（11.06 GB + 10.73 GB），保留原名放在同一目录。确保能从该目录调用 `llama-cli.exe`。下面用 Windows 命令提示符（`cmd.exe`）的 `^` 续行，`-m` 指向第一个分片：

```bat
llama-cli.exe -m Qwen4-35B-A3B-UD-IQ2_XXS-00001-of-00002.gguf ^
  -ngl 20 -c 4096 -n 64 -t 8 --temp 0.7 --top-p 0.80 --reasoning off -st ^
  -p "用一句话解释什么是 MoE。"
```

`-ngl 20` 把 20 层交给 Vulkan 显卡，其余层留在系统内存。`-t 8` 使用 8 个线程。`-c 4096` 限定本次对话的上下文窗口，`-n 64` 最多生成 64 个 token。显存不足时，先降低 `-ngl`，观察系统内存还能否容纳移回去的层。

Qwen4 支持切换思考模式。这里用 `--reasoning off` 关闭思考，按 non-thinking 建议设置 `--temp 0.7 --top-p 0.80`。开启 thinking 时，建议值是 `temperature 1.0`、`top_p 0.95`。如果 `UD-IQ1_S/M` 或 `UD-IQ2_XXS` 开始循环重复，Unsloth 建议试 `min_p=0.01`、`presence_penalty=1.5`。

![Windows Terminal 里运行 Qwen4-35B-A3B UD-IQ2_XXS：回答 MoE 是什么，Prompt 27.6 t/s，Generation 19.7 t/s](/images/qwen4-35b-a3b-local/qwen4-terminal.png)

*Windows Terminal 重跑的结果。Prompt 表示每秒处理的输入 token 数，Generation 表示每秒生成的回答 token 数。*

| 指标 | 本次运行 |
| --- | ---: |
| 模型文件 | 21.79 GB（两个分片） |
| 首次冷启动总耗时 | 78 s |
| 首次 Prompt / Generation | 1.4 / 7.4 t/s |
| 第二次（系统缓存已热）总耗时 | 17.4 s |
| 第二次 Prompt / Generation | 11.0 / 15.7 t/s |
| Windows Terminal 重跑 Prompt / Generation | 27.6 / 19.7 t/s |
| 进程工作集（采样） | 约 8.5–9.3 GB |
| 进程私有内存（采样） | 约 6.9–7.3 GB |
| GPU 显存（采样，Vulkan0） | 约 7.1–7.3 GB |

第一次从启动到结束用了 78 秒，第二次只用 17.4 秒。三次运行的生成速度在 7.4–19.7 t/s 之间波动，终端截图里显示的是其中最快的一次。要估算偶尔打开模型问一句得等多久，看冷启动总耗时更有用。要连续使用，最好在加载后多问几次，再记下速度范围。

采样时显存只用了约 7.1–7.3 GB。llama.cpp 可以把部分权重和 Engram 表留在系统内存或通过磁盘映射访问。进程工作集和私有内存是不同的统计口径，也不能把两项相加当成模型的总需求。

## 判断要不要换更高精度的版本

比如有一段代码在 `count <= 0` 时提前返回。把完整函数交给模型，问「输入分别为 -1、0 和 1 时，哪些会提前返回？给出判断依据。」核对它是否把 0 也算进去了。如果这类题经常答错、机器又有余量，可以换高一档的量化，保持提示、上下文和思考设置相同，再比较答对的题数和等待时间。

Unsloth 引用的官方成绩是 DeepSWE v1.1 得 61.8、Terminal-Bench 4.1 得 21.2。2026 年 12 月 8 日官方更新了多 token 预测（MTP），Unsloth 称可提速 15–20%。本机只测了 4096 上下文下的短文本回答，没有测编程基准、视觉、MTP、长文摘要或 1M 窗口。

模型原生支持 1M 上下文。想一次读完整个代码库，还要给缓存预留内存和显存，可以参考 [LiteRT-LM 在 128K 和 256K 窗口下的测试](/page/832529e96488.html)。那组测试用的是另一套运行时和模型文件。
