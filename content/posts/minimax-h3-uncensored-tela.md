---
title: "辨别 MiniMax H3 社区权重：Tela 兼容性、显存要求和许可"
date: 2026-12-25T11:30:00+08:00
summary: "对照三个社区模型页，区分为 stable-diffusion.cpp 打包的 GGUF、适配 Tela 0.5.26 的 INT8 主模型和单独的文本编码器。看清每份文件做什么，再判断 16GB 显卡的测试是否适用于自己。"
tags:
  - AI
  - MiniMax H3
  - Tela
  - Hugging Face
  - 本地推理
  - 量化
cover: /images/minimax-h3-uncensored-tela/cover.svg
recommend: 70
---

MiniMax H3 能根据文字和参考画面生成带声音的视频。准备在本地运行时，下载页上写着 H3 的文件可能只负责读提示词，也可能包含生成视频所需的几种模型。只看文件名里的“16GB”，还判断不了它能不能在自己的电脑上出片。

Hugging Face 上有些 H3 文件带有 `Uncensored`、`Abliterated` 或 `Heretic` 标签，都是社区改版，未经 MiniMax 官方发布。有的改了文本编码器或视频主模型，有的重新做过量化。要判断文件能不能用，先看模型卡里的文件清单、引擎版本和许可。

## 先辨认整包、主模型和文本编码器

一段提示词交给 H3，文本编码器先把文字转成生成条件；主模型（DiT）利用条件生成内容；视频和音频 VAE 负责画面与声音的编解码。下载页列出的文件决定了你拿到其中哪几部分。

| 社区发布 | 包含什么 | 读模型卡时要区分的数字 |
|---|---|---|
| MobiusDevelopment Q4_K_M | FL2VA 主模型、文本编码器和音视频 VAE | 约 32GB 是整包文件大小，约 20GB 是所列运行方式的显存要求 |
| CCmTim Cobijada INT8 | 为 Tela 0.5.26 补齐量化标记的主模型 | 16GB 是一次完整渲染所用显卡的容量 |
| pottokao 16GB GGUF | 只有文本编码器 | 11.5G、12.5G、13.6G 是三档文件大小 |

GGUF 和 safetensors 是存放模型数据的文件格式；Q4_K_M、INT8 则描述量化方式。同样是 GGUF 文件，一个可能负责理解提示词，另一个负责生成画面。

## stable-diffusion.cpp 的 GGUF 整包

[MobiusDevelopment/MiniMax-H3-Uncensored-Q4_K_M](https://huggingface.co/MobiusDevelopment/MiniMax-H3-Uncensored-Q4_K_M) 列了这些文件：

- 剪枝后的 FL2VA DiT：`minimax_h3_fl2va_pruned-Q4_K_M.gguf`
- Sakura 去审查文本编码器：`Sakura-MiniMax-H3-TextEncoder-Uncensored-Q4_K_M-14.05GiB.gguf`
- 视频 VAE 和音频 VAE

模型卡里的 `sd-cli --mode vid_gen` 对应 stable-diffusion.cpp。在它给出的配置下，文本编码器已经放在 CPU 端运行，显卡仍约需 20GB 显存。16GB 显卡低于这份配置的要求，模型卡也没有说明该整包能用 Tela 加载。

## Tela 0.5.26 读取 INT8 权重时检查什么

[Tela](https://github.com/sfumato-ai/tela) 是用 C++20/CUDA 写的 H3 推理引擎。它提供单个原生可执行文件，可以在命令行运行或提供 OpenAI 兼容服务，推理不依赖 Python。`0.5.26` 仍是 beta 版，预编译包支持 RTX 30、40、50 系，RTX 20 系需自行编译，A100（`sm_80`）不在支持范围内。

以 [CCmTim/Cobijada_H3_Hybrid_Uncensored_Tela_INT8](https://huggingface.co/CCmTim/Cobijada_H3_Hybrid_Uncensored_Tela_INT8) 为例，同是 INT8 的 safetensors 文件，上游 Cobijada H3 Hybrid 把量化信息存在文件的 metadata 里，Tela 0.5.26 却会逐层找名为 `.comfy_quant` 的张量。位置不匹配时，报错会指出缺少哪个标记：

```text
missing model.diffusion_model.blocks.0.attn.qkv_proj.comfy_quant
```

这种报错指向文件结构，和显存够不够是两件事。发布者说，兼容包只给 200 个 INT8 线性层补了 72 字节的 `comfy_quant` 标记，没有重新量化、微调或改动原有权重字节。

模型卡记录了一次完整渲染：RTX 4080 16GB、32GB 系统内存、Tela 0.5.26，输出 1152×640、192 帧、8 秒，带音频。采样器为 `er_sde`，15 步，CFG 1，V2 渐进 Sigma，Spark 开启，未加加速 LoRA。这个结果对应这组参数，换分辨率或片长，显存需求也会变。

## 文本编码器的文件大小与运行显存

[pottokao/MiniMax-H3-TextEncoder-16GB-abliterated-GGUF](https://huggingface.co/pottokao/MiniMax-H3-TextEncoder-16GB-abliterated-GGUF) 只保留 H3 需要的 50 层，没有负责输出文字的 LM head。它能为 H3 提供条件输入，单独拿来既不能生成视频，也不能聊天或写文章。模型卡说明，第 31–39 层的 `self_attn.o_proj` 来自 Qwen3-VL-32B 的 abliterated 版本。

模型卡对 16GB 显卡的建议是 11.5G 那一档。12.5G 和 13.6G 两个文件虽然都小于 16GB，按默认设置运行仍会显存不足（OOM）。作者记录的内存分配参数是 `--reserve-vram 1.5`，让一部分编码器留在系统内存里。这是该模型卡的参数，不能直接套到 Tela 上。

作者在 RTX 5070 Ti 16GB 上记录的是 1344×768、61 帧，约 75 秒一条，GPU 峰值约 15GB。和前面 RTX 4080 的 192 帧样例相比，显卡、分辨率、帧数都不同，不能拿这 75 秒去估算另一套模型生成 8 秒视频的耗时。

## 分别核对引擎、模型和素材的许可

[Tela 的 BUSL-1.1 许可](https://github.com/sfumato-ai/tela/blob/v0.5.26/LICENSE) 允许个人非商用、符合条件的非商业教学研究和非生产评估。商业生产要把自己和关联方合并计算，年营收、累计外部融资和年度运营预算三项都须低于 100 万美元，才满足免费使用的财务条件。对外提供托管推理 API 另有限制。超出授权范围或需要定制 CUDA 内核，需单独联系项目方。

社区包还要逐一读 `LICENSE` 和 `NOTICE`，核对上游 [MiniMax H3 权重许可](https://huggingface.co/sfumato-ai/MiniMax-H3-INT4/blob/main/LICENSE) 的地域和用途限制。模型卡对成人内容、未成年人和使用真实人物形象时的同意要求也有说明。`Uncensored` 这个标签不改变这些限制。

如果只是想在本地做第一段参考视频，建议先用官方支持的模型和工具。站内[用 Tela 运行 MiniMax H3 的教程](/page/e414dcbeeb09.html)按 Ref2VA 的 W4A8 配方说明了硬件条件和下载流程，便于把环境问题和社区文件的兼容问题分开。
