# 项目依赖

`D:\ChatGPT\dependence` 是共享依赖目录。优先在这里查找、下载和构建依赖；只有必须随项目保存的内容保留在工作区。

Rust 命令使用 `scripts/cargo.ps1`，或先点加载 `scripts/use-dependencies.ps1`。Cargo 下载缓存位于共享的 `cache/rust/cargo`；本项目编译产物位于 `cache/projects/Earth/rust-target`。不要重新创建工作区 `.build/cargo` 或 `target`。可用 `CHATGPT_DEPENDENCE` 覆盖依赖根目录。

`assets/` 是应用素材，`third-party-licenses/` 是发布所需的许可证，均保留在项目中。
