# silens

[English](./README.md) | [简体中文](./README.zh-CN.md)

源码：[GitHub](https://github.com/5-6-1/silens)（主仓库） · [Gitee 镜像](https://gitee.com/e5-6-1/silens)

轻量、原生的文本与文件查看器、编辑器。使用 Rust 与 egui/eframe，不使用 WebView。

silens 面向纯文本工作：代码、配置、日志与 Markdown。Markdown 以渲染页打开，可就地编辑源码；
CSV/TSV 以可编辑表格打开。JSON、SVG 与图片有只读视图，其他二进制文件可按十六进制查看，文件夹
与 zip 等归档按成员列表浏览。Office 文档不会被解析或预览。

> **状态：** 0.x 早期预览，当前为 0.2 系列。编辑器可以用于日常工作，但格式、配置和行为仍可能在
> 小版本之间变化，重要文件请保留另一份副本。查看与编辑、标签、Helix 键位模式、折叠、折行、查找、
> 会话、崩溃快照、`--cmd` 与 `--mcp` 都已实现。没有扩展名或带受支持后缀的文件都可以手动选择
> 配置；「设置」是任意 `.conf` 文件都可选用的普通配置。

## 安装

分发压缩包含 `silens.exe`，解压即可运行。没有安装器、服务或捆绑的运行时。需要 Windows 10/11
x64；如果机器从未运行过 C/C++ 程序，还需要 Microsoft Visual C++ 2015–2022 可再发行组件
（`VCRUNTIME140.dll`）。设置、备份和控制文件位于 `%APPDATA%\silens\`，旧版恢复快照位于
`%LOCALAPPDATA%\silens\recovery\`。可以开多个窗口，但 `--cmd`/`--mcp` 只驱动最后启动的那个。
安装、数据位置与卸载方法见 [`docs/install.md`](./docs/install.md)。

## 大文件

达到 32 MiB 的文件先用只读内存映射打开。默认 `settings.auto_load_large = true` 时，短暂空闲
（约 350 ms 无输入）后 silens 会整份读取文件，在内存护栏允许时转为可编辑文档；设为 `false`
则保持只读的映射视图，手动选择只读配置也有同样效果。大文件模式是为了保持响应，并不承诺任意大小
的文件都能放入内存。

## 构建与运行

需要 `rust-toolchain.toml` 固定的 stable Rust 工具链。

```powershell
.\scripts\run.ps1        # 调试构建并运行
.\scripts\release.ps1    # 优化构建，并按 30 MB 预算打印二进制大小
cargo run                # 也可直接使用 cargo
cargo build --release
```

## 检查

提交改动前请运行仓库门禁：

```powershell
.\scripts\check.ps1
```

它依次检查格式、以警告即错误运行 Clippy 并运行测试；`-Fix` 会格式化而不是只检查，`-SkipTests`
跳过测试。等价的原生命令：

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

GitHub Actions 在 `windows-latest` 上对推送到 `main` 和拉取请求运行同一门禁。测试套件包括模型与
单元测试、无头帧测试和 Helix 教程，默认忽略两个基准测试。`src/runtime/limits_tests.rs` 还检查源
文件大小预算，以及像素到行的几何换算是否留在几何模块内。测试通过是回归信号，不等于已经实际看过
界面结果；工程规则与当前依据见 [`docs/README.md`](./docs/README.md)。

## 控制通道与 MCP

运行中的窗口在环回通道上应答命令，脚本与测试无需操作鼠标即可驱动它：

```powershell
silens --cmd status          # 例如 status<TAB>1:1<TAB>3 lines<TAB>LF<TAB>24 B<TAB>4 chars
silens --cmd open <path>     # 打开标签
silens --cmd read            # 打印缓冲区
```

`status` 是活动标签的制表符分隔记录，不是翻译后的句子。完整命令与回复格式见
[`docs/control.md`](./docs/control.md)。`silens --mcp` 通过 stdio 提供 JSON-RPC，并把每个工具映射
为上述命令之一，因此只有一套 API。

允许打开多个窗口，但只驱动一个实例：最后启动者拥有 `control.txt`；说明见
[`docs/install.md`](./docs/install.md)。

## 目录与约定

```
src/                  应用代码
scripts/              开发脚本与夹具生成器
docs/                 工程文档；从 docs/README.md 开始
tests/fixtures/       解码、渲染与归档遍历测试的样本
vendor/               打过补丁的上游 crate 与文本模型
```

- 使用 Edition 2024、stable Rust 与 LF。
- 代码、注释、标识符和提交信息用英文；设计文档用中文。
- Conventional Commits：`<type>: <subject>`，祈使句，最长 50 个字符。
- 优先 std；新增依赖与代价记录在 [`docs/dependencies.md`](./docs/dependencies.md)。

完整约定见 [`docs/conventions.md`](./docs/conventions.md)。

## Helix 模式

Helix 键位模式遵循 `hx 25.07.1`。一致之处、有意做的不同与尚未实现的部分见
[`docs/helix-parity.md`](./docs/helix-parity.md)，对 hx 本身的参考记录见
[`docs/helix-model.md`](./docs/helix-model.md)。

## 许可证

GPL-3.0-or-later，见 [`LICENSE-GPL`](./LICENSE-GPL)。

文本模型（`vendor/zed/text`、`rope`、`clock`）采用 GPL-3.0-or-later，因此分发构建整体是 GPL
作品。我们自己的源码另外继续以 MIT OR Apache-2.0 提供（[`LICENSE-MIT`](./LICENSE-MIT)、
[`LICENSE-APACHE`](./LICENSE-APACHE)），方便取用。
