<p align="center">
  <img src="assets/branding/app.png" width="112" alt="星心说 stellar frames 图标">
</p>

# 星心说 · stellar frames

在不同参考系中，观察同一片星空。

**stellar frames（星心说）**是一款中文 Windows 三维天文教学程序。切换太阳、地球、月球或其他天体作为参考原点，观察同一段运动如何呈现为公转、逆行和回环。

A native Windows astronomy explorer built with Rust, egui and wgpu. Switch reference frames and explore 3D celestial trajectories, relative motion and Halley's retrograde orbit.

Mac 版提供 Apple 芯片与 Intel 通用的 Universal .app，使用 Metal 渲染。构建与安装说明见 [Mac 版说明](docs/MACOS.md)，构建产物见 [macOS Actions](https://github.com/duyingg/Stellar_Frames/actions/workflows/macos.yml)。

[下载 Windows 版](https://github.com/duyingg/Stellar_Frames/releases/latest) · [版本记录](CHANGELOG.md) · [模型与数据](MODEL.md) · [提交问题](https://github.com/duyingg/Stellar_Frames/issues)

![星心说太阳系界面](docs/images/solar-system.png)

## 可以探索什么

- **太阳系与银河**：通过顶栏切换场景，分别保存参考原点、镜头和轨迹时长。
- **参考系切换**：选择天体作为原点，对比日心行星轨道、地心火星回环和地月相对运动。
- **2D 与 3D**：平面观察、透视投影、方向立方体，以及太阳绕银河运动的教学展示。
- **历史轨迹与实时尾迹**：显示指定时长的路径，支持播放、暂停、倒放和时间步进。
- **彗星与小行星**：哈雷彗星、智神星、婚神星和矮行星谷神星均可搜索、显示轨迹、查看详情并设为参考原点。
- **天体详情**：查看介绍、相对距离和速度、公转与自转周期。太阳、八大行星及月球使用球面影像纹理。
- **教学引导**：内置太阳与地球、地球与月球、太阳与银河三组观察引导。

![哈雷彗星的日心三维轨道](docs/images/halley.png)

## 下载与运行

1. 在 [Releases](https://github.com/duyingg/Stellar_Frames/releases/latest) 下载 `StellarFrames-v版本号-Windows-x64.zip`。
2. 将压缩包完整解压到可写目录。
3. 双击 `stellar-frames.exe`。

运行无需安装 Rust，天体纹理与轨道参数随程序提供，可离线使用。需要 Windows 10/11 x64 和支持 D3D12 的显卡。遇到图形启动问题，可安装显卡驱动后重试。

## 基本操作

| 操作 | 用法 |
| --- | --- |
| 选择天体 | 点击画布中的天体，或在左侧目录搜索和选择 |
| 设为参考原点 | 顶栏「参考原点」，或右侧天体「操作」菜单 |
| 开关轨迹 | 左侧天体右侧的勾选框 |
| 旋转 / 缩放 | 拖动画布 / 滚轮 |
| 平移 | Shift + 拖动，或右键拖动 |
| 三维视角 | 点击「3D」，拖动方向立方体旋转，点击其面切换正视图 |
| 播放 / 反向播放 | 空格 / Shift + 空格 |
| 时间步进 / 回零 | 左右方向键 / Home |
| 轨迹长度 | 底栏滑条，右端上限乘 10，拖到 0 隐藏轨迹并重置量程 |
| 显示一圈 | 以太阳为原点，轨迹时长不足一周时，在天体详情点击「显示一周」 |

3D 默认可叠加银河运动。在「显示」中关闭银河运动，可查看随所选参考系移动的局部三维轨迹。银河中心出框时有方向提示，「定位银河中心」可恢复总览。

## 模型的适用范围

程序使用固定根数的开普勒教学模型，位置和速度通过解析求值计算。每个历史点使用同一时刻的参考原点。长时间窗超出采样预算时，近期保持连续线，较早时段以淡点概览。

太阳绕银河采用近似圆轨道，示踪星为虚拟教学对象。程序未模拟多体摄动、长期轨道演化、光传播或彗星喷气，无法用于精密星历、回归日期或近距离交会预报。具体根数、坐标定义和简化见 [MODEL.md](MODEL.md)。

## 从源码构建

需要 Rust stable（MSVC）、Visual Studio C++ 构建工具和 Windows SDK（含资源编译器 `rc.exe`）。

```powershell
git clone https://github.com/duyingg/Stellar_Frames.git
cd Stellar_Frames
.\scripts\cargo.ps1 test --locked
.\scripts\cargo.ps1 build --release --locked
.\build.ps1
```

项目约定将依赖和编译缓存放入共享目录，默认 `D:\ChatGPT\dependence`。可设置 `CHATGPT_DEPENDENCE` 选择本机目录。源码、素材和发布所需许可证保留在项目中。Windows 构建自动嵌入应用图标和版本信息，必要时通过环境变量 `RC` 指定资源编译器路径。

运行 `build.ps1` 会执行测试、编译和参数导出，然后生成 `dist\StellarFrames-版本号\`、Windows ZIP 与 SHA-256 校验文件。

程序支持 `--case=halley --screenshot=绝对路径.png` 截图验证，`--export-data` 导出参数表，`--numerical-benchmark` 运行数值基准。测试与数值代码位于 `tests/`、`src/model.rs` 和 `src/trajectory.rs`。

## 素材与许可

代码采用 [MIT License](LICENSE)。应用图标使用项目作者提供的图案，已整理外缘并生成多尺寸 Windows 图标。

太阳、行星和月球纹理来自 Solar System Scope / INOVE，采用 CC BY 4.0，基于 NASA 影像合成。出处、加工说明和署名见 [TEXTURES.md](TEXTURES.md)。小天体采用示意外观。Rust 依赖许可见 [THIRD_PARTY.md](THIRD_PARTY.md) 与 `third-party-licenses/`。
