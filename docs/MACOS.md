# 星心说 · stellar frames Mac 版

本包为 Universal 应用，包含 Apple 芯片（arm64）和 Intel（x86_64）两种架构，构建目标为 macOS 11 或更高版本，使用 Metal 图形后端。

解压后，将「星心说.app」拖到「应用程序」，然后双击运行。天体素材随应用提供，可离线使用。触控板双指滚动缩放，拖动画布旋转，Shift + 拖动平移。中文界面使用 Mac 自带的中文字体。

此包使用 ad-hoc 本地签名，尚未使用 Apple Developer ID 签名或公证。下载后如果系统阻止启动，可在「系统设置 → 隐私与安全性」中检查并允许打开该应用。

包内的 SOURCE-COMMIT.txt 记录对应源码提交。SHA256SUMS 文件用于核对下载完整性。轨道模型的适用范围见 MODEL.md，素材来源与许可证见 TEXTURES.md 和 THIRD_PARTY.md。

## 从源码构建

安装 Rust stable 和 Xcode Command Line Tools 后，在项目根目录执行以下命令。

```sh
bash scripts/build-macos.sh
```

脚本会测试、构建两种架构、生成带 ICNS 图标的 .app、进行 ad-hoc 签名并输出 Universal ZIP。依赖默认位于用户缓存目录，可使用 CHATGPT_DEPENDENCE 指定共享依赖根目录，CARGO_HOME 和 CARGO_TARGET_DIR 可分别覆盖下载及编译缓存。GitHub Actions 使用运行器临时目录中的共享依赖路径。
