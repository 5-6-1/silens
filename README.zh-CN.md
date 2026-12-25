# silens

[English](./README.md) | [简体中文](./README.zh-CN.md)

轻量、原生的文本与文件查看器、编辑器。纯 Rust（egui / eframe），不使用 WebView。

它面向纯文本工作：代码、配置、日志与 Markdown。Markdown 文件以渲染页打开，并可就地编辑
源码；CSV/TSV 文件以可编辑表格打开。JSON、SVG 与图片各有只读视图；其他二进制文件可按
十六进制查看；目录以及 zip 等归档文件可按成员列表浏览。Office 文档不会被解析或预览。

> **状态：** 查看器与编辑器均已实现。只有一扇窗口、一组标签，入口只有「一个文件」或
> 「一个文件夹」两种。标签按当前配置呈现在对应面：纯文本、Markdown 与 CSV 可编辑，
> JSON、SVG、图片与十六进制视图只读。达到大文件阈值的文件通过内存映射只读打开，而不是
> 整份载入。Helix 键位模式、折叠、折行、查找、会话与崩溃快照都已就绪，另有 `--cmd`
> 控制通道，以及建立在同一组命令之上的 `--mcp` 服务器。Helix 键位移植遵循
> `hx 25.07.1`；一致之处与有意未做的部分见
> [`docs/helix-parity.md`](./docs/helix-parity.md)。

## 安装

分发包是一个 zip：解压后运行 `silens.exe`。没有安装器、没有服务、没有捆绑运行时。需要
Windows 10/11 x64；如果机器从未运行过 C/C++ 程序，还需要 Microsoft Visual C++
2015–2022 可再发行组件（`VCRUNTIME140.dll`）。设置、备份与控制文件位于
`%APPDATA%\silens\`，旧版的恢复快照位于 `%LOCALAPPDATA%\silens\recovery\`。可以同时打开
两个窗口，但 `--cmd`/`--mcp` 只驱动最后启动的那个。完整说明以及卸载方法见
[`docs/install.md`](./docs/install.md)。

## 构建与运行

需要 stable Rust 工具链（版本固定在 `rust-toolchain.toml`）。

```powershell
.\scripts\run.ps1        # 调试构建并运行
.\scripts\release.ps1    # 优化构建，并按 30 MB 预算打印二进制大小
```

直接使用 cargo 也可以：

```powershell
cargo run
cargo build --release
```

## 质量门禁

一条命令，零警告：

```powershell
.\scripts\check.ps1
```

它会运行 `cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings` 与
`cargo test --locked`。加 `-Fix` 改为格式化而不是检查，加 `-SkipTests` 跳过测试做快速检查。

等价的原生命令：

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

GitHub Actions 在 `windows-latest` 上对每次推送到 `main` 和每个拉取请求运行同一套门禁
（`.github/workflows/ci.yml`）。当前门禁通过；每次提交前要保持这一点。测试套件约 1,500 个
用例，覆盖库与二进制目标；仅有两个基准测试被忽略。`src/runtime/limits_tests.rs` 也是测试的一部分，
因此一旦改动越过 350 行预算，或越过「只有 `geometry.rs` 把像素变成行」的规则，测试会立刻失败。

`src/gui/editing/gui_caret_tests.rs` 检查光标与它被绘制时所在的那一帧是否一致，而不是对比模型：
五十个按键序列，每个都断言块的左边缘就是它覆盖的字形左边缘。`--cmd view` 回答不了这个问题
——它报告的是模型，而之前像素出错的时候，模型恰好是对的。

`cargo test --locked gui_tutor` 把 hx 自带的教程当作检查清单运行：每个练习一个用例，按键
固定，效果与真实的 `hx 25.07.1` 一致（见 `src/gui/commands/gui_tutor_tests.rs`）。两章的测试都通过，
因此这份清单是门禁的一部分，而不是被忽略的列表。

## 控制通道与 MCP

运行中的窗口会在环回通道上应答命令，因此脚本与测试无需操作鼠标就能驱动它：

```powershell
silens --cmd status          # 例如 "status<TAB>1:1<TAB>3 lines<TAB>LF<TAB>24 B<TAB>4 chars"
silens --cmd open <path>     # 打开一个标签
silens --cmd read            # 打印缓冲区
```

`status` 是当前标签的制表符分隔记录，不是翻译后的句子：字段依次为左侧的位置与行数、换行符、
大小与字符数，可选地还有磁盘上的字节数。完整列表与精确的回复格式见
[`docs/control.md`](./docs/control.md)。`silens --mcp` 通过 stdio 使用 JSON-RPC，并把每个工具
格式化为上述命令之一，因此只有一套 API。

允许打开第二个窗口，但只有一个实例能被驱动：最后启动的那个拥有 `control.txt`，较早的那个
只有在后者退出之后才会拿回它。见
[`docs/install.md`](./docs/install.md#单实例语义不阻止但只有一个能被驱动)。

## 目录结构

```
src/                  应用代码
scripts/              开发脚本（PowerShell）与夹具生成器
docs/                 工程文档；从 docs/README.md 开始
tests/fixtures/       用于解码 / 渲染 / 容器遍历的示例文件
```

## 约定

- 使用 Edition 2024 与 stable 工具链，仓库与工作树使用 LF。
- 代码、注释、标识符与提交信息用英文；设计文档用中文。
- 使用 Conventional Commits：`<type>: <subject>`，祈使句，最长 50 个字符。
- 依赖：优先 std；任何新依赖都记录在 [`docs/dependencies.md`](./docs/dependencies.md)。

完整约定见 [`docs/conventions.md`](./docs/conventions.md)。

## 许可证

GPL-3.0-or-later。见 [`LICENSE-GPL`](./LICENSE-GPL)。

文本模型（`vendor/zed/text`、`rope`、`clock`）采用 GPL-3.0-or-later，因此分发构建整体是 GPL
作品；本程序明确说明这一点，而不是反过来声称别的。我们自己的源码另外继续以 MIT OR
Apache-2.0 提供（[`LICENSE-MIT`](./LICENSE-MIT)、[`LICENSE-APACHE`](./LICENSE-APACHE)），
方便任何人从中取走一部分代码。
