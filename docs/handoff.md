# just-open 交接说明（2026-11-26）

## 一、项目是什么

- 仓库：`D:\CS\Rust\just-open`，纯 Rust 桌面编辑器/查看器，GUI 栈是 `egui` + `eframe` 0.37，渲染默认走 D3D12（wgpu），可切 Glow，另有 CPU 软件窗口作为兜底。
- 定位：轻量、原生、无 WebView 的文本编辑器与查看器，重点在「打开即读、随手可改」，不是 IDE。
- 入口：一个窗口 + 标签页（tabs），文件树侧栏，命令行/Helix 键位、搜索、主题、Markdown 渲染等都以「配置（configuration）」为界。

### 架构要点（重构后的形态）

- 一套 trait 描述「配置」：
  - `Render`：怎么画一个页面（`draw(View)`、`body(ui, host)`、`byte_at`/`pos_of`）。
  - `Edit`：能不能改、怎么改（`editable`/`read_only`、命令处理）。
  - `Configure`：聚合前面的能力（`editable`、`tools`、`strip`、`key_mode`、`overlays`、`document_tools`、`opens_editing`）。
  - 只读 = 只实现 `Render`；可编辑 = `Render` + `Edit`。
- 外壳（`src/app/`）不得按配置名分支，守卫测试会检查：`the_shell_never_comparates_a_configuration_name`、`the_shell_has_one_body_path` 等。
- 现有配置：`默认`（纯文本，可编辑）、`只读`（纯文本，禁改但仍有光标与底纹）、`Markdown`（渲染+可编辑）。

### 目录速览

| 路径 | 作用 |
| --- | --- |
| `src/app/` | 外壳：窗口、标签、菜单、工具栏、状态栏、输入分发 |
| `src/app/view/` | 绘制：行排版、光标、选区、换行索引（`wrap_map`、`wrap_hold`） |
| `src/app/control/` | `--cmd` 控制通道、MCP、卡顿探针（`stall`/`watch`/`gpu`） |
| `src/configure/` | 每个配置一份实现；`plain/` 与 `markdown/` 是两套 |
| `src/configure/markdown/` | 源码锚定投影编辑器（见第三节） |
| `src/text/` | 文档模型、窗口边缘命中、窗口消息工具 |
| `src/theme/` | 配色、Mica、chrome（卡片/浮层统一配方）、Material 色板 |
| `vendor/` | `egui_commonmark` 等以 `[patch.crates-io]` 引入，改动处标 `PATCH(just-open)` |

### 硬性规则（务必遵守）

- 门禁：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked` 三项全绿才能提交。
- 每个自有 `.rs` ≤ 350 行（`src/limits_tests.rs` 递归扫描 `src`）。
- 提交：Conventional Commits，英文祈使句，≤50 字符，用 `git commit -F` + `%TEMP%` 消息文件（首行是标题）。
- 改动源码只用 `apply_patch`/`edit`/`write`；PowerShell 字符串改写 Rust 源码已两次造成损坏，禁止。
- release 构建走 `CARGO_TARGET_DIR=$env:TEMP\jo-build` 再 `Copy-Item` 覆盖 `target\release\just-open.exe`（有外部进程占用时原地方案会报 `拒绝访问。 (os error 5)`）。
- 每次实机验证后：关进程、删 `未命名`、用 `%TEMP%\settings.conf.bak` 还原 `%APPDATA%\just-open\settings.conf`、清理临时目录。
- 用户约束：不要更新 Intel 显卡驱动；未经同意不做 GPU 压测/大范围拖动；实验前先说明。

## 二、进行中的任务（Markdown 投影编辑器）

目标：Markdown 配置 =「源锚定的投影编辑器」——页面上任何一个选择/光标都对应文件的字节区间，删除 vendor 的整页绘制路径。

已完成：

1. `select.rs`：选区模型只存 `{anchor, head}` 字节区间，`visible` 把区间换算成「每个 run 内的字符范围」（所以 `**bold**` 只选 `bold`）。
2. `page.rs`：屏幕点 → 偏移（`offset_at`）、选区带（`bands`）、页面级光标、`Page` 保存上一帧绘制结果，并提供 `refresh`/`stale`/`settle`/`place`/`rects`。
3. `flow.rs` + `flow_draw.rs` + `flow_table.rs`：自建页面流。块级输出（heading/code/quote/list/table/task/rule），每个 run 一个矩形；真正的绘制放在 `flow_draw::laid` 的 widget pass 里，保证矩形就是 egui 分配的矩形。
4. `typing.rs` + `apply.rs`：零尺寸无边框 `TextEdit` 持焦点与 IME，输入变成 `Command::Edit{span, text}`，按源码区间一次替换（一次 undo）。
5. 更新策略：命令后立即局部重投影；手动打字不重绘（不跳动）；显式刷新/离开块/保存/切标签/切配置才重绘；过期页面在状态栏显示 `未刷新`。
6. vendor 整页路径已删：`MarkdownRender::draw` 现在只调 `flow::furnish` → `flow_draw::laid` → `page.place`；`src/configure/markdown/session.rs` 及其测试已 `git rm`。
7. 饰面几何已统一：`flow::furnish` 改为消费 `page.rects()` 保存的上一帧真实矩形，不再自行估算；`flow_table::chrome` 已补表头底色与逐行 1px 分隔线。饰面仍在 `flow_draw::laid` 之前画，保证位于文字下方；首帧无饰面是可接受的瞬时状态。
8. 代码块语言行已恢复：`flow_code.rs` 用真实整宽 anchor 记录语言行，保留旧版 `small + 4` 行高、1px 分隔线、左右 10pt 代码 inset 和右侧复制按钮；复制内容只取代码本文，不把语言名写入源文件。
9. 列表与引用已按实机复查修正：`map_list.rs` 保留源有序编号、嵌套空心圆点和缩进，列表项间距回到约 5pt；`flow_quote.rs` 恢复整宽引用底面、上下 5pt inset、3px 竖条，强调色与旧版同为 `text.gamma_multiply(0.40)`。
10. 代码块语法着色已接回：`flow_code::body` 复用 `text::highlight` 的 syntect 高亮，将整段代码作为一个 galley 与连续源码区间；实机已确认 `fn`/宏/字符串等着色，并有第二行点击映射回归测试。

当前下一步：

- 继续逐块对照旧基线（每块 top/height/left ≤1px），确认表格饰面、任务框和剩余几何细节；不同 DPI 统一按逻辑点对照。
- 图片按源区间编辑（`map::Run::picture` 已带整段 `![alt](src)` 区间）。

已知观感差距（用户口径 m33805「风格相比原来的变化太大了」）：

- 块间距偏松（已按库数值两轮调整：`4d189bd`、`72c7180`）。
- 表格表头底色与行线已恢复；代码块语言行、列表编号/嵌套 marker、整宽引用底面也已在软件渲染实机确认。
- 代码块语法着色已恢复；`current-highlight.png` 已在 1100×720 逻辑点、200% DPI 的软件渲染窗口中实际检查。不同 DPI 的截图不能直接比较物理像素，需按逻辑点或固定同一缩放级别对照。

## 三、原 Markdown 渲染（用户认可的旧观感）

背景：Markdown 渲染最初用「两个视图」（源码 / 渲染）被用户否决（m22146「蠢货，谁看两个视图」），随后改为单一可编辑渲染面；这一版的外观就是用户认可的样子，基线截图在 `%TEMP%\baseline\page-top.png`（同目录有 `page.md` 与 `pic.png` 夹具）。

旧实现怎么画的：

- 用 `egui_commonmark`（vendored，`[patch.crates-io]`）的 `CommonMarkViewer` 直接输出整页：真实 `<table>`（表头有底色、每行有分隔线）、标题按级放大、列表带悬挂缩进、引用左侧竖条、代码块带底色与语言行、任务框 `☐`/`☑`、图片按宽度缩放。
- 渲染配置下的编辑：每个块是一个「活动块」，用真实 `TextEdit` 覆盖在原位，块被点击/焦点进入后变成原始文本编辑，提交时机是切换块、空行、Enter、Esc、失焦、切标签、保存。
- 失败尝试（已删）：自建 `markdown_page.rs` 页面画笔（用户当场否决 m23437「整体观感必须回到那个旧版本…专门设计的渲染样式」），以及后来的「带边框 Area + 每块 TextEdit」块会话（m32758 三张截图否决）。

为什么后来要替换：旧路径只能「整页重绘」，选区与光标无法对应文件字节，做不到原地编辑；新路径把绘制搬到自己的流里，同时尽量沿用 vendor 的几何参数（字号 24/13+12/16+12、块间距、列表悬挂缩进、表格列宽 = 最宽单元格）来保观感。

当前替换到什么程度：

- 结构、文本、粗斜体/删除线/等宽、列表、引用、代码块底纹、分隔线、任务框标记、表格分列与列左沿对齐，都已经由新流产出并在实机确认（`167a052`）。
- 表头底色、行分隔线、代码块语言行和引用底面已接入真实矩形；实机截图 `%TEMP%\baseline\current-quote-accent.png` 中引用底面 RGB 为 `(222,236,236)`，与旧基线一致。
- vendor 里仍保留少量绘制辅助（`block_gap`/`blockquote`/`bullet_point`/`code_block`/`newline`/`number_point`/`rule`/`viewer_cache`/`SplitPoint` 等已 `pub use` 出来复用），待与基线逐块对齐后再决定是否连同 `PATCH` 一起删除。

## 四、当前状态与继续方式

- 本次接手从 `ca33532` 接续，真实矩形与表格饰面修复见 `fc717ff`。
- 另存为修复见 `142f0a7`：标签页采用目标路径，保留 CRLF，同步 saved/mtime/disk_len，失败时保留 dirty；新增 2 个回归测试。
- 门禁：7 lib + 1026 bin 通过，2 ignored；`cargo fmt --check` 与 `cargo clippy --all-targets --locked -- -D warnings` 通过。
- release：包含 `83bbbca` 的 release 构建通过，已复制到 `target/release/just-open.exe`。
- 继续方式：与 `%TEMP%\baseline\page-top.png` 逐块比对，随后补图片源区间编辑。每步 `cargo fmt --check` / `clippy -D warnings` / `test` 全绿后提交，达标后再考虑删除 vendor 剩余整页辅助并交用户验收。
