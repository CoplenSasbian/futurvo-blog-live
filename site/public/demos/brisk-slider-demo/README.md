# Brisk 滑块 demo

文章《用 Brisk 写 C++20 桌面界面，值得从 Qt 迁过去吗？》配套源码。

界面只有一个 0–100 的滑块、一个绑定到同一个 `float` 的读数，以及「Reset to 50」「Set to 75」两个按钮。点击按钮后先改 `m_level`，再调用 `bindings->notify(&m_level)`，滑块和读数会一起更新。

## 构建环境

- Windows x64，MSVC 2022（本次 19.44.35230）
- CMake 3.29.3、Ninja 1.12.0
- Brisk v0.11.0 预编译包：`Brisk-Prebuilt-v0.11.0-x64-windows-static-md.tar.xz`
- Brisk 依赖包：`Brisk-Dependencies-bed3ecd3-x64-windows-static-md.tar.xz`（也可从 `https://download.brisklib.com/brisk-deps/x64-windows-static-md-bed3ecd3.tar.xz` 下载）

把两个压缩包分别解压到 `brisk/prebuilt` 和 `brisk/deps`，在已加载 MSVC 环境的终端里执行：

```sh
cmake -G Ninja -DCMAKE_BUILD_TYPE=Release ^
  -DCMAKE_PREFIX_PATH=<brisk>/prebuilt/lib/cmake ^
  -DCMAKE_TOOLCHAIN_FILE=<brisk>/deps/scripts/buildsystems/vcpkg.cmake ^
  -DVCPKG_INSTALLED_DIR=<brisk>/deps/installed ^
  -DVCPKG_TARGET_TRIPLET=x64-windows-static-md ^
  -DVCPKG_HOST_TRIPLET=x64-windows-static-md ^
  -S . -B build
cmake --build build
```

## 实测环境

Windows 11 专业版 Insider Preview 26H2（Build 26340）、AMD Ryzen 7 7800X3D（8 核 16 线程）、32 GB 内存、NVIDIA GeForce RTX 3080 Ti（驱动 32.0.16.2147）。

实测数据见文章「本机实测：滑块、读数和重置」一节。
