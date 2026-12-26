---
title: "在 Windows 上用 llamafile 离线聊天：运行预打包模型或加载 GGUF"
date: 2026-12-25T13:00:00+08:00
summary: "用自带 Qwen3.5 的单文件程序在终端和浏览器里聊天。已有 GGUF 或打包后超过 4GB 时，单独下载运行时，用 -m 指定模型。"
tags:
  - LLM
  - 本地推理
  - llamafile
  - Windows
  - 工具
recommend: 44
cover: "/images/llamafile-single-file-local-llm/cover.svg"
---

用 llamafile 可以在 Windows 电脑上离线问答。比如要去一间没有网络的教室演示，把带模型的 `.llamafile` 文件拷过去，就能在终端或浏览器里提问，目标电脑不用安装推理软件。

本地生成回答需要两样东西。**模型权重**保存训练得到的参数；**运行时**读取这些参数，用电脑的 CPU 或显卡算出回答。llamafile 可以把基于 [llama.cpp](https://github.com/ggml-org/llama.cpp) 的运行时、权重和默认参数打包成一个可执行文件，也可以单独运行，加载你指定的 GGUF 模型文件。

选择下载方式时，先看**可执行文件**的大小。在原生 Windows 里直接运行 llamafile，程序文件要小于 4GB。预打包版要把模型一起算进去；分开放时，旁边的 `.gguf` 可以超过 4GB。

以下按 Mozilla.ai 于 2026-12-04 发布的 v0.10.7 说明整理，未做本机测试。需要 Windows 10 或更新版本、AMD64 处理器和 AVX 指令集。

![llamafile 从选择文件到本地运行的流程示意图](/images/llamafile-single-file-local-llm/flow.svg)

## 用自带 Qwen3.5 的文件完成第一次对话

从 [Mozilla.ai 预打包目录](https://huggingface.co/mozilla-ai/llamafile_0.10) 下载 [Qwen3.5-0.8B-Q8_0.llamafile](https://huggingface.co/mozilla-ai/llamafile_0.10/resolve/main/Qwen3.5-0.8B-Q8_0.llamafile)。这是官方最小的示例，约 1.23GB，已经包含模型。Windows 上没有 llamafile 的内置沙箱保护，只运行可信来源的程序。

在资源管理器里打开「文件扩展名」显示选项，给原文件名末尾加上 `.exe`。在这个文件所在的目录打开 PowerShell，运行：

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe
```

等终端出现聊天提示，试着输入「把这条通知改成一句话：周三下午两点开会，地点由三楼改到五楼，时间不变。」看看回答有没有保留星期、时间和新地点。默认模式还会启动本地网页服务。保持终端开着，在同一台电脑上打开 <http://localhost:8080/> 就能用浏览器聊天。

终端里输入 `/help` 查看命令，输入 `/upload` 后接图片路径可以让模型看图。按 `Ctrl+C` 停止程序，网页服务也会随之停止。准备离线演示时，在目标机器上断网重启程序，再问一次，确认能得到新回答。

想换模型，可以在预打包目录里选 [Qwen3.5 2B](https://huggingface.co/Qwen/Qwen3.5-2B) Q8_0（约 2.90GB）或 [Ministral 3 3B Instruct 2512](https://huggingface.co/mistralai/Ministral-3-3B-Instruct-2512) Q4_K_M（约 3.20GB）。Qwen3.5 4B Q5_K_S 的说明表标了 4.1GB，文件元数据约 3.91GB，接近上限。如果无法启动，可以用下面的独立运行时。

## 用一个运行时加载不同的 GGUF

如果手里已经有 GGUF，直接下载独立运行时即可。像 Qwen3.5 9B Q5_K_S 这样预打包后约 7.49GB 的模型，给整包加 `.exe` 也无法在原生 Windows 里启动。可以改用 WSL，或者按下面的方式分别下载程序和兼容的 GGUF。

在 [Releases](https://github.com/mozilla-ai/llamafile/releases) 里选运行时。要用显卡，完整版 [llamafile-0.10.7](https://github.com/mozilla-ai/llamafile/releases/download/0.10.7/llamafile-0.10.7) 附带 CUDA 和 Vulkan 库。只用 CPU 或已经备好 GPU 库，可以选更小的 `llamafile-0.10.7-thin`。

把下载的程序改名为 `llamafile.exe`，与 GGUF 放在同一目录。打开 PowerShell，把 `-m` 后面的示例文件名换成实际文件名，保留 `.gguf` 扩展名：

```powershell
.\llamafile.exe -m .\模型文件名.gguf
```

以后换文本模型，只需改 `-m` 后面的路径。要让多模态模型看图，可能还要下载配套的投影权重，用 `--mmproj` 指定。

分开存放并不会减少推理用的内存。比如官方示例里的 gpt-oss-20b Q5_K_S，单是权重就超过 12GB。16GB 电脑还要运行系统、保存对话缓存并留出计算空间。内存紧张时，可以用 `-c` 或 `--ctx-size` 缩短一次能处理的对话长度；默认值 `0` 沿用模型设置。

## 选择终端聊天或本地 API

如果不需要网页，在上面任一启动命令末尾加 `--chat`，只在终端聊天，不开 HTTP 服务。只想让它生成一次回答，用 `--cli -p "提示词"`。

要让另一个客户端发送请求，先用 `Ctrl+C` 停止之前的进程，腾出 8080 端口。以预打包版为例，下面的命令只接受本机连接：

```powershell
.\Qwen3.5-0.8B-Q8_0.llamafile.exe --server --host 127.0.0.1 --port 8080
```

OpenAI 兼容客户端的基础地址填 `http://127.0.0.1:8080/v1`，Anthropic Messages 接口用 `/v1/messages`。需要让其他设备访问时，先用 `--api-key` 或 `--api-key-file` 配置认证。

普通聊天不需要 `--server --tools all`。内置工具默认关闭，开启后有些工具能以当前进程的权限读写文件或执行命令。确有需要就按名称单独开启，不要向不可信网络开放。

## 排查启动失败和生成慢的问题

CPU 不支持 AVX 时，程序会报错退出。如果程序刚启动就被终止，[官方排障说明](https://docs.mozilla.ai/llamafile/reference/troubleshooting) 建议检查 CrowdStrike 拦截记录，请管理员核实后再决定是否放行。

GPU 不可用时，llamafile 会自动改用 CPU。Intel Iris Xe 没有专用后端。想知道用核显是否更快，可以给完整版加 `--gpu vulkan -ngl 999` 试跑，再改用 `--gpu disable`，用同一个模型问同一道题，比较生成相近长度回答所用的时间。

[官方支持说明](https://docs.mozilla.ai/llamafile/reference/support) 提醒，0.10.* 在 Windows 和 AMD 显卡上的测试有限。项目方给出的约 8 tokens/sec 是 Raspberry Pi 5 只用 CPU 跑 Qwen3.5 0.8B Q8 的结果，不能用来估算 Iris Xe 的速度。
