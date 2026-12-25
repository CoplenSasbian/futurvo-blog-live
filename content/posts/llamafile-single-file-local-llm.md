---
title: "在 Windows 上用 llamafile 离线聊天，模型超过 4GB 怎么办？"
date: 2026-12-25T13:00:00+08:00
summary: "试用小模型，下载一个文件就能聊。已有 GGUF 或预打包文件超过 4GB，改用独立运行时。两种方式都不用安装。"
tags:
  - LLM
  - 本地推理
  - llamafile
  - Windows
  - 工具
recommend: 44
cover: "/images/llamafile-single-file-local-llm/cover.svg"
---

想把模型拷到另一台 Windows 电脑上做离线演示，我会选 llamafile 的预打包版。它把 [llama.cpp](https://github.com/ggml-org/llama.cpp)、模型权重和默认参数放进同一个文件，拷过去就能运行。

有个限制会直接影响你该下载哪个文件：**Windows 只能直接运行小于 4GB 的可执行文件。** 模型大了，把运行时和权重分开放就行。

以下按 Mozilla.ai 于 2026-12-04 发布的 v0.10.7 说明整理，未做本机测试。需要 Windows 10 或更新版本、AMD64 处理器和 AVX 指令集。

![llamafile 从选择文件到本地运行的流程示意图](/images/llamafile-single-file-local-llm/flow.svg)

## 只想试一下，下载带模型的文件

从 [Mozilla.ai 预打包目录](https://huggingface.co/mozilla-ai/llamafile_0.10) 下载 [Qwen3.5-0.8B-Q8_0.llamafile](https://huggingface.co/mozilla-ai/llamafile_0.10/resolve/main/Qwen3.5-0.8B-Q8_0.llamafile)。这是官方最小示例，约 1.23GB。文件本身是程序，Windows 上没有 llamafile 的内置沙箱保护，别直接运行来历不明的副本。

在文件名末尾加上 `.exe`，然后在所在目录打开 PowerShell：

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe
```

等终端出现聊天提示，输入一个问题。默认模式还会同时启动网页，打开 <http://localhost:8080/> 就能聊。输入 `/help` 查看命令，`/upload` 后接图片路径可让模型看图。用完在终端按 `Ctrl+C`。

想换个大一点的模型，预打包目录里还有 [Qwen3.5 2B](https://huggingface.co/Qwen/Qwen3.5-2B) Q8_0（约 2.90GB）和 [Ministral 3 3B Instruct 2512](https://huggingface.co/mistralai/Ministral-3-3B-Instruct-2512) Q4_K_M（约 3.20GB）。Qwen3.5 4B Q5_K_S 的说明表标了 4.1GB，文件元数据约 3.91GB，接近上限。要带去别的电脑演示，先在目标机器上断网试一次。

## 已有 GGUF，或预打包文件超过 4GB

比如 Qwen3.5 9B Q5_K_S 的预打包文件约 7.49GB，改后缀也不能在原生 Windows 里直接运行。可以用 WSL，或者下载独立运行时，再配一份兼容的 GGUF。以后换模型，只需换 `-m` 后面的文件名。

在 [Releases](https://github.com/mozilla-ai/llamafile/releases) 里，想用显卡就选附带 CUDA 和 Vulkan 库的 [llamafile-0.10.7](https://github.com/mozilla-ai/llamafile/releases/download/0.10.7/llamafile-0.10.7)。只用 CPU 或已备好 GPU 库，可以选更小的 `llamafile-0.10.7-thin`。把运行时改名为 `llamafile.exe`，与 GGUF 放在一起：

```powershell
.\llamafile.exe -m .\模型文件名.gguf
```

多模态模型可能还需要用 `--mmproj` 指定配套的投影权重。分开下载能解决可执行文件的大小限制，省不了运行内存。比如官方示例里的 gpt-oss-20b Q5_K_S 单是权重就超过 12GB，16GB 电脑还要给系统、上下文缓存和推理留空间。内存紧张时可用 `-c` 或 `--ctx-size` 缩短上下文，默认 `0` 沿用模型设置。

## 只在终端聊天，还是接入其他客户端？

只在终端聊，启动命令末尾加 `--chat`，就不会开 HTTP 服务。只生成一次，用 `--cli -p "提示词"`。要给其他客户端用，先停止之前的进程，换成下面的命令：

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe --server --host 127.0.0.1 --port 8080
```

OpenAI 兼容客户端的基础地址填 `http://127.0.0.1:8080/v1`，Anthropic Messages 接口用 `/v1/messages`。建议只监听本机。需要其他设备访问时，先用 `--api-key` 或 `--api-key-file` 配置认证。

普通聊天不需要 `--server --tools all`。内置工具默认关闭，开启后有些工具能以当前进程的权限读写文件或执行命令。确有需要就按名称单独开启，不要向不可信网络开放。

## 程序闪退或回答太慢怎么办

CPU 不支持 AVX 时，程序会报错退出。如果刚启动就被终止，[官方排障说明](https://docs.mozilla.ai/llamafile/reference/troubleshooting) 建议检查 CrowdStrike 拦截记录，请管理员核实后再决定是否放行。

GPU 不可用时，llamafile 会自动改用 CPU。Intel Iris Xe 没有专用后端，可以用完整版加 `--gpu vulkan -ngl 999` 试跑，再用 `--gpu disable` 问同一个问题，比较耗时。看到 Vulkan 加载成功，还不能判断哪种更快。

[官方支持说明](https://docs.mozilla.ai/llamafile/reference/support) 提醒，0.10.* 在 Windows 和 AMD 显卡上的测试有限。项目方给出的约 8 tokens/sec 是 Raspberry Pi 5 只用 CPU 跑 Qwen3.5 0.8B Q8 的结果，不能用来估算 Iris Xe 的速度。
