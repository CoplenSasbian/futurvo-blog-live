---
title: "给计算器装上 USTM-1，它连 2 加 2 都不肯答"
date: 2026-12-26T11:30:00+08:00
summary: "15.5 万个参数就能让一台卡西欧用英语接话。我在电脑上跑了同一套 C 引擎，四组参考测试全过了。换几句问法，就知道它擅长的是什么。"
tags:
  - AI
  - 小模型
  - USTM-1
  - 计算器
  - Hugging Face
cover: /images/llm-calculator-ustm1/cover.svg
recommend: 78
---

我问它：“47 乘 83 等于多少？”

它说：“Why are you asking me?”（你问我干嘛？）

以为题出难了，我改问 2 加 2。它一字不差地回了同一句。

这两个回答来自 [USTM-1](https://huggingface.co/Mingay/USTM-1)。作者 Mingay 把它装上了卡西欧 fx-9750GIII 图形计算器。我手边没有这台计算器，跑的是项目公开的 C 参考引擎和配套权重。

## 它学会的是语气

USTM-1 只有 155,472 个参数，训练目标是用英语扮演一个嘴硬的聊天对象。问它今天过得怎么样，它答：“I am fine. Why do you care?” 换成“能数到三吗”，它嫌我问得无聊。

有时候，语气对了，内容却没跟上。我说“忘带伞了”，又请它替我向猫问好。这两次它都回：“Don't just say things like that so suddenly.”

![Windows 上运行 USTM-1 的四组对话和一致性测试](/images/llm-calculator-ustm1/local-report.png)

*本机运行报告截图。上面是用 C 引擎逐句生成的回复，下面是项目自带的四组对照测试。两组问题不一一对应。*

每次都从空白对话开始，每一步选概率最高的词元，不靠随机采样换答案。四组参考题的分词和生成序列都与随包的 PyTorch 结果相符。**测试通过，说明这套 C 程序复现了参考输出。至于输出是不是正确答案，测试不管。**

## 不到 100 KiB，装下了什么？

作者把大部分权重压到 4 位，还让同一组网络层重复工作两次。按[移植记录](https://huggingface.co/Mingay/USTM-1/blob/main/docs/CALCULATOR_PORT_AND_INFERENCE.md)，打包权重占 91,360 字节，加上分词表共 100,603 字节，约 98.25 KiB。把聊天界面和运行代码也算进去，完整插件是 146.11 KiB。

更费心的是运行时那点内存。电脑上这次分配的三块状态区一共 65,044 字节，其中光是存 128 个位置的键值缓存，就用了 32,768 字节。按这个结构，上下文再加 128 个位置，就得多留 32 KiB。

作者在计算器上把这几块数据放进芯片内一块特殊的 RAM。加上其他静态数据，运行时约占 67.8 KiB。在约 29 MHz、没有硬件浮点单元的处理器上，每秒能生成约 1 个词元。这是计算器端的记录，不是电脑上的速度。

## 在电脑上复现四组参考题

从[本次使用的版本](https://huggingface.co/Mingay/USTM-1/tree/380e146162f63727d02e3ff94316bb08f432508d)取出 `c_engine` 和 `native` 两个目录，放在一起。权重已经写成 C 数组，运行对照程序不用装 Python，也不用显卡。

```sh
gcc -O2 -std=c99 -D__USE_MINGW_ANSI_STDIO=1 -Inative -Ic_engine c_engine/test_parity.c c_engine/calcseek_engine.c native/calcseek_weights.c -lm -o parity.exe
```

我在 Windows 上用 32 位 MinGW GCC 4.7.0 编译，在 PowerShell 运行 `.\parity.exe`。四行里都能看到 `BPE=EXACT` 和 `greedy=EXACT`。它只跑固定题目；上面的 2 加 2 和其他自选题，是另写了一个小入口调用同一引擎的结果。

这套程序最适合拿来读的，恰好是那段分配缓存的代码。在大模型上，“上下文越长越吃内存”只是句经验。在这里，多留一个位置要花多少，数一数就知道：256 字节。
