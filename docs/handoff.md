# just-open 交接说明（2026-11-26 至 2026-11-27）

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
- 图片绘制与源区间编辑已完成并提交（`7305794`），行为、实机证据和撤销结论见第五节；不要重写一套。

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
- 门禁：7 lib + 1035 bin 通过，2 ignored；`cargo fmt --check` 与 `cargo clippy --all-targets --locked -- -D warnings` 通过。
- release：图片功能之后的源码已重建 release 并复制到 `target/release/just-open.exe`（18,480,128 字节）。
- 继续方式：与 `%TEMP%\baseline\page-top.png` 逐块比对，图片接续先读第五节。每步 `cargo fmt --check` / `clippy -D warnings` / `test` 全绿后提交，达标后再考虑删除 vendor 剩余整页辅助并交用户验收。

## 五、2026-11-27 图片交接（已提交）

### 仓库与验证状态

- 图片功能提交为 `7305794 feat: edit markdown pictures as one span`，随后 `ddfb249 test: save the tutor case to its own file`。此前的提交链：`fc717ff`（真实矩形/表格）→ `142f0a7`（另存为）→ `c1b2860`（交接）→ `83bbbca`（语言行/列表/引用）→ `b5c3324`（代码高亮）。
- 提交前的完整门禁全绿：`cargo fmt --check` 无输出、`cargo clippy --all-targets --locked -- -D warnings` 通过、`cargo test --locked` 为 7 lib + 1035 bin 通过、2 ignored。`.rs` ≤350 行由 `src/limits_tests.rs` 在测试里保证。
- 提交前修掉 3 个 clippy 错误：`apply.rs` 多余的 `return`；`flow_draw::laid` 8/7 个参数（改为传 `flow::Sheet`，把 `source/width/family/origin/palette/directory` 打成一个值，绘制语义不变）；`apply_tests.rs` 的空区间字面量（改用 `Range { start: 3, end: 1 }`）。
- `ddfb249` 修掉一个测试卫生问题：tutor 第 1.5 条（`:w` 保存）原先跑在未命名标签上，会把 `未命名` 写进跑测试的目录。现在它是单独测试，先写临时 `.txt`、用 `Document::open` 挂上真实路径，断言磁盘内容为 `Zabc\n`；跑完整测试后仓库根不再出现 `未命名`。
- release 已按上述源码重建（`CARGO_TARGET_DIR=%TEMP%\jo-build`，再复制覆盖 `target/release/just-open.exe`）。
- 当前工作树除本说明外干净；没有运行中的 just-open 进程。`target/capture-just-open.ps1` 与 `target/click-just-open.ps1` 是未跟踪的实机辅助脚本，不属于交付源码。

### 已实现的行为

1. `flow_picture.rs` 只接管独占段落的图片；混合文字仍走原 inline alt 文本流。相对路径按文档目录解析，本地文件用 `file:///`，远程/data URI 交给原 loader。
2. 图片使用 `egui::Image::fit_to_original_size(1.0)` + `max_width`：egui 0.37 默认会把小图放大到可用宽度，只写 `max_width` 不够。实机已确认 160×96 的 `pic.png` 以原始尺寸显示。
3. 图片 `Drawn` 的 `run.source` 与 `run.picture` 都指向完整 `![alt](src)`，`galley=None`；`page.rs` 的最小面积命中后，点击图片会选中整个源区间并画出整图选区。
4. `apply.rs` 新增 `command_in`：Insert 替换整个选区，Backspace/Delete 删除整个选区，仍复用 `Command::Edit`，不新增外壳分支或命令类型。普通空选区保持原光标行为。
5. 非法、倒序、越界、UTF-8 非字符边界的选区直接返回 `None`，不能退化成光标编辑；`page.rs` 还会比较 live source 与上一帧 shown 的对应切片，文本已变化时旧选区不执行编辑。

### 已实际看到的证据

- `%TEMP%\\baseline\\current-picture-original.png`：短文档里的图片按原始尺寸显示。
- `%TEMP%\\baseline\\current-picture-selected.png`：点击图片后整个图片矩形被选中。
- 在一次性临时文档中点击图片并输入 `replacement`，保存后完整图片语法被替换为该文本，没有残留括号或误删相邻行。
- 单字符撤销验证（2026-11-27，独立夹具 `%TEMP%\\baseline\\undo-check\\`，用后已删）：`doc.md` 为 `# 图片测试` + 空行 + `![pic](pic.png)`；真实点击图片后整图出现选区（`%TEMP%\\baseline\\current-undo-selected.png`）；`--cmd keys x` 后保存，磁盘变成 `# 图片测试\n\nx\n`（18 字节）；`--cmd keys C-z` 一次再保存，磁盘完整恢复 `![pic](pic.png)`，选区内收为图片行行首光标（`current-undo-after.png`）。**结论：整段替换只占一次 undo。**
- 更正旧结论：「连续输入 11 个字符后一次 Ctrl-Z 只撤销最后一个字符」是逐按键 undo 的既有行为，不是整段替换的缺陷，不能再当失败证据。

### 下一位 AI 的推荐顺序

1. 先只读核对 `git status`、`git log --oneline -5` 和本说明，不要重写已提交的图片实现。
2. 下一个独立任务是表格/任务框的逐块几何对照：与 `%TEMP%\\baseline\\page-top.png` 逐块比 top/height/left（≤1px），统一按逻辑点或同一 DPI 对照；它不该混进图片相关改动。
3. 每步 `cargo fmt --check` / `clippy -D warnings` / `test` 全绿后提交；实机操作前后按第一节的硬性规则收尾：关进程、删 `未命名`、用 `%TEMP%\\settings.conf.bak` 还原 settings、清临时目录。
4. vendor 里剩余的 `block_gap`/`blockquote`/`bullet_point`/`code_block`/`newline`/`number_point`/`rule`/`viewer_cache`/`SplitPoint` 等辅助，要等几何全部对齐再连同 `PATCH` 一起删，届时交用户验收。

### 关于本轮异常中断

- 图片实机操作期间多次出现模型回合异常中止/无关拒绝文本，用户怀疑与某些实机命令文本有关，但具体触发原因无法确认，不能把它当成项目代码故障。
- 恢复时以工作树、命令退出码、截图和临时文件内容为准，不依赖中断前的口头进度；已经成功的步骤不要重复。实机操作保持短命令、小窗口、软件渲染，不做 GPU 压测或大范围拖动。
