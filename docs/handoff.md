# just-open 交接说明（2026-11-26 至 2026-12-02）

> **改名提示（2026-12-15）**：本项目已更名为 **Silens**，可执行文件为 `silens.exe`，数据目录为 `%APPDATA%\silens\`。本文件写于旧名时期，正文中的 `just-open`、`target\release\just-open.exe`、`%APPDATA%\just-open\` 均指同一程序在当时的样子；数据目录的旧名被 `src/paths.rs` 只读地认领一次（见第七十五节）。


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
| `src/configure/markdown/` | 源码锚定投影编辑器（见第二节） |
| `src/text/` | 文档模型、窗口边缘命中、窗口消息工具 |
| `src/theme/` | 配色、Mica、chrome（卡片/浮层统一配方）、Material 色板 |
| `vendor/` | 只剩 `zed/`（`text`/`rope`/`clock`，只借源码）；渲染库及其补丁已删 |

### 硬性规则（务必遵守）

- 门禁：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked` 三项全绿才能提交。
- 每个自有 `.rs` ≤ 350 行（`src/limits_tests.rs` 递归扫描 `src`）。
- 提交：Conventional Commits，英文祈使句，≤50 字符，用 `git commit -F` + `%TEMP%` 消息文件（首行是标题）。
- 改动源码只用 `apply_patch`/`edit`/`write`；PowerShell 字符串改写 Rust 源码已两次造成损坏，禁止。
- release 构建走 `CARGO_TARGET_DIR=$env:TEMP\jo-build` 再 `Copy-Item` 覆盖 `target\release\just-open.exe`（有外部进程占用时原地方案会报 `拒绝访问。 (os error 5)`）。
- 每次实机验证后：关进程、删 `未命名`、用 `%TEMP%\settings.conf.bak` 还原 `%APPDATA%\just-open\settings.conf`、清理临时目录。
- 用户约束：不要更新 Intel 显卡驱动；未经同意不做 GPU 压测/大范围拖动；实验前先说明。

## 二、Markdown 页面是什么形态

一句话：Markdown 配置是**源锚定的投影编辑器**——页面上任何一个选择/光标都对应文件的字节区间，
每一次操作都是对字节区间的替换。投影怎么搭起来的、每个构件在哪个文件，见
[markdown-edit.md](markdown-edit.md) 的「已实现」表；这里只记形态与边界。

- 绘制只有一条路：`flow::furnish` → `flow_draw::laid` → `page.place`。块级家具（围栏底面、引用竖条、
  表头带、行线、分隔线）由 `flow::furnish` 消费 `page.rects()` 保存的**上一帧真实矩形**来画，
  且画在 `flow_draw::laid` 之前，保证在文字下方；首帧没有饰面是允许的瞬时状态。
- 输入只有一扇门：零尺寸无边框 `TextEdit` 只留给 IME，键盘由页面自己从 `input.events` 收，
  每条输入变成一次 `Command::Edit{span, text}`，按源码区间一次替换 = 一次撤销。
- 投影的时机：打字立刻重排，但只有**这次写下的字节**按字面画（`Page.lit`）；「刷新」才把它们
  解析成排版。撤销不是打字，`undo_in_model` 推动缓冲后当场 `refreshed()`。
- 几何只有一个出处：字号来自配置的 `size`（正文 13），标题 ×1.75/1.40/1.20，表格
  `PAD 12 / GAP 10 / 行高 size*1.5+12`，列宽取最宽单元格。任何一处硬编码字号都是回归。

## 三、旧观感从哪来（历史，已收口）

Markdown 曾经有两个视图（源码 / 渲染），被否决（m22146「蠢货，谁看两个视图」）后改成单一可编辑渲染面；
那一版的外观就是用户认可的样子，基线截图在 `%TEMP%\baseline\page-top.png`（同目录有 `page.md` 与 `pic.png` 夹具）。

那版是 `egui_commonmark`（vendored）的 `CommonMarkViewer` 直接输出整页：真实 `<table>`、标题按级放大、
列表悬挂缩进、引用竖条、代码块底色与语言行、任务框、图片按宽度缩放；编辑靠「每个块一个覆盖在原位的
`TextEdit`」。它只能整页重绘，选区与光标对应不到文件字节，所以做不到原地编辑——这才是换掉它的理由。

现在的页面沿用它的几何配方（正文 13、标题 ×1.75/1.40/1.20、表格列宽取最宽单元格、`PAD 12 / GAP 10 /
行高 size*1.5+12`），但绘制只有 `flow_draw::laid` 一条路。`vendor/egui_commonmark{,_backend}` 与
`[patch.crates-io]` 已于 2026-11-27 整体删除（`075fd87`），页面自己回答查找与大纲（`5e9243f`）。
两次被当场否决的弯路不必重走：自建 `markdown_page.rs` 画笔（m23437）、带边框 Area + 每块 `TextEdit` 的
块会话（m32758）。

## 四、当前状态与继续方式

本节只写「现在是什么样」；历史取舍在第五至第十节，读的时候按提交号查。

- 门禁：`cargo test --locked` = 7 lib + 1218 bin 通过、2 ignored；`cargo fmt --check` 与 `cargo clippy --all-targets --locked -- -D warnings` 通过。
- 现行 release 见第六节「环境与手法」里那一行（字节数、sha256、日期与功能摘要都在那里，每次重建后改那一行）。
- 继续方式：先读 `docs/markdown-edit.md` 的「已实现」表与「下一步」，那里是 Markdown 页面的现行规矩；观感对照仍以 `%TEMP%\baseline\page-top.png` 为基准。每步 `cargo fmt --check` / `clippy -D warnings` / `test` 全绿后提交。

## 五、2026-11-27 图片交接（已提交）

### 仓库与验证状态

- 图片功能提交为 `7305794 feat: edit markdown pictures as one span`，随后 `ddfb249 test: save the tutor case to its own file`。此前的提交链：`fc717ff`（真实矩形/表格）→ `142f0a7`（另存为）→ `c1b2860`（交接）→ `83bbbca`（语言行/列表/引用）→ `b5c3324`（代码高亮）。
- 提交前的完整门禁全绿：`cargo fmt --check` 无输出、`cargo clippy --all-targets --locked -- -D warnings` 通过、`cargo test --locked` 为 7 lib + 1035 bin 通过、2 ignored。`.rs` ≤350 行由 `src/limits_tests.rs` 在测试里保证。
- 提交前修掉 3 个 clippy 错误：`apply.rs` 多余的 `return`；`flow_draw::laid` 8/7 个参数（改为传 `flow::Sheet`，把 `source/width/family/origin/palette/directory` 打成一个值，绘制语义不变）；`apply_tests.rs` 的空区间字面量（改用 `Range { start: 3, end: 1 }`）。
- `ddfb249` 修掉一个测试卫生问题：tutor 第 1.5 条（`:w` 保存）原先跑在未命名标签上，会把 `未命名` 写进跑测试的目录。现在它是单独测试，先写临时 `.txt`、用 `Document::open` 挂上真实路径，断言磁盘内容为 `Zabc\n`；跑完整测试后仓库根不再出现 `未命名`。
- release 已按上述源码重建（`CARGO_TARGET_DIR=%TEMP%\jo-build`，再复制覆盖 `target/release/just-open.exe`）。
- **不要再把 `CARGO_TARGET_DIR` 指到 `%TEMP%`**：Windows 的临时目录清理会删掉 `release/build/*/out` 里的构建脚本产物，留下“fingerprint 是新的、文件已不在”的状态，release 构建随即报 `couldn't find file .../out/private.rs`（`serde_core`、`rustversion`）。直接 `cargo build --release` 用仓库内的 `target/` 即可。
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
4. ~~vendor 剩余的整页辅助~~（2026-11-27 已删，见第六节末尾）。

### 关于本轮异常中断

- 图片实机操作期间多次出现模型回合异常中止/无关拒绝文本，用户怀疑与某些实机命令文本有关，但具体触发原因无法确认，不能把它当成项目代码故障。
- 恢复时以工作树、命令退出码、截图和临时文件内容为准，不依赖中断前的口头进度；已经成功的步骤不要重复。实机操作保持短命令、小窗口、软件渲染，不做 GPU 压测或大范围拖动。

## 六、2026-11-27 几何对齐（已提交）

这一轮做的是第五节「下一位 AI 的推荐顺序」的第 2 项：与 `%TEMP%\baseline\page-top.png` 逐块对照表格、任务框与标题节奏。五个提交：

1. `e81daf5 fix: give the markdown page a scroll range`
2. `1c5b442 fix: draw a markdown table the way the page did`
3. `4594721 fix: draw a markdown task box as a ring`
4. `557ae07 fix: give a markdown heading the air the page had`
5. `bc1f6ff fix: keep the last line whole at the end of a page`（滚动到末尾时最后一行曾被视口切掉半个字：`used` 加 12 点底部空气）

### 对照前先修掉的真 bug：页面根本不滚

- 症状：滚轮只能滚一次，之后滚轮、`PageDown`、点击全都不动；进程 `Responding=True`，点大纲还能改高亮，所以不是死锁。
- 根因：`ScrollArea` 的内容尺寸是 0。`mod.rs` 的页面用 `scope_builder` + `flow_draw::laid` 里的 `ui.put` 按绝对矩形摆放，这些嵌套 scope 的矩形不会被内容 ui 吸收，`content_ui.min_size()` 永远是 `[[60,82]-[60,82]]`，于是 egui `scroll_area.rs:1315` 的 `max_offset = content_size - inner_rect.size()` 为负，滚轮与滚动条一起失效。
- 修法：在 ScrollArea 的内容 ui 上显式上报页面高度——闭包里取 `let start = ui.cursor().min;`，画完把 `laid` 的 `rect.bottom()` 最大值减去 `start.y` 得到 `used`，再 `ui.allocate_exact_size(vec2(ui.available_width(), used), Sense::hover())`。
- 调试手法（下次还用它）：临时在 `mod.rs` 打 `page: content=.. inner=.. offset=.. clamped=..`，`scroll.state.offset()` 已 deprecated，用 `clamped_offset()`。脚手架与打印都已删。

### 表格

- 字号从硬编码 13 改回正文 16（`flow_table::SIZE`），行高 `size*1.5 + 12 + INSET*2 = 42`，单元格内边距 `PAD = 12`、列间距 `GAP = 10`、行内上下 `INSET = 3`；列左沿 `sum(widest[..col]) + col*(PAD*2+GAP) + PAD`，行上沿 `sum(tallest[..row]) + INSET`（行必须首尾相接，之前的 `row*2*INSET` 让表格压到后面的任务行）。
- 表头带改为 `palette.faint_surface()`（浅色 `#FAFAFA` / 深色 `#222222`，派生色从 `src/theme/theme.rs` 搬到 `src/theme/theme_derived.rs` 以守住 350 行），范围取 `Drawn::cell` 的并集，所以跨整表宽；行线颜色仍是 `text.gamma_multiply(0.35)` / `0.22`。
- 对齐按 `block.align`：`flow_table::place(content, width, align)` 让 `Center`/`Right` 在单元格内摆正，纵向仍取 `content.top()`。
- 实测量（逻辑点）：基线表头墨迹起点 429/479/528、列距 49.5–50、表头带 417..555；改造前当前是 225.5/258.5/289.5（列距约 32），现在是 460/519/578（列距约 29.5→50 视觉等价，截图 `t3.png`）。

### 任务框

- 基线是**圆圈 + 圈内深色勾**，旧实现把 `☐`/`☑` 当文字画，字体回退成方框。
- 新增 `src/configure/markdown/flow_task.rs`：`shapes(rect, checked, palette)` 出 `Shape::circle_stroke(ring.center(), side/2, Stroke::new(1.2, palette.text3))`，勾选时再一条 `Stroke::new(1.6, palette.text)` 的折线；`side = (rect.height()*0.9).min(rect.width()-4).max(10)`，留出两点的呼吸。`flow_draw::laid` 的 marker 分支改为 `match block.task { Some(checked) => flow_task::draw(..), None => painter.galley(..) }`。
- 3 个测试：开口只有环、勾选多一条三点折线且折点在环内、宽 bullet 里仍是圆且居中。

### 标题节奏

- 基线（逻辑点）间隔：H1→段落 36、段落→H2 50、H2→列表 36、列表行距 10；改造前分别是 34 / 39.5 / 24.5 / 11。
- 修法：`Shape::of` 里一级标题仍取 24，二级及以下取 `size * 1.45`（H2 = 34.8）。改后：34 / 50.5 / 31 / 11，前两项与基线一致，H2→列表仍差 5，属可接受残差；若用户要求更贴近，就把标题的下方空气从 `gap * 0.6` 单独调大（`flow.rs:203`、`flow_draw.rs:69/89/169` 四处同改，别只改一处，否则命中与绘制会错位）。

### 环境与手法

- 本机屏幕 1560×1040 物理、DPI 192（逻辑 780×520），**复现不出基线的 1500×982 逻辑窗口**；因此对照一律换算成逻辑点逐块比，不做整图叠图。辅助脚本：`target/capture-just-open.ps1`（按窗口矩形截图）、`target/click-just-open.ps1 -X -Y [-Wheel -720]`（Win32 SendInput，坐标是物理像素）。
- `Start-Process` 起 GUI 时不要带 `-RedirectStandardError`（bash 会挂住），并且**不要 kill 那个后台 job**，否则会连带杀掉 GUI 子进程。
- **release 构建的路径坑（这一轮踩了两次）**：在 bash 里写 `CARGO_TARGET_DIR=/c/Users/.../jo-build` 不会生效——cargo 拿到的是 POSIX 路径，会当成别处的目录，于是 `jo-build` 里的 exe 仍是上一次的旧文件，`cp` 进去后 `target/release/just-open.exe` 看起来是新的（尺寸/时间都像），实际跑的还是旧代码，表现是「滚动只能滚两下」。正确做法：用 PowerShell 设 `$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'jo-build'` 再 `cargo build --release --locked`，构建后核对 `ls -l "$env:TEMP\jo-build\release\just-open.exe"` 的**时间戳是刚才**，并与 `target/release/just-open.exe` 比 sha256。
- 门禁：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked` = 8 lib + 1432 bin 通过、2 ignored（下面「现行 release」是这一轮的产物）。
- 测试脚手架只有一个出处：`src/gui/harness.rs` 的 `app_with` / `frame` / `frame_after_keys`，各测试模块写 `use super::harness::{app_with, frame};`，或按需改名（`frame_after_keys as frame`）。`window_frame`/`settle` 随「对照」的五个 follow 测试一起删了（它们是唯一用户，整窗加 `frame_body` 不再有调用者）。此前 16 份 `app_with`、25 份 `frame` 各有一点没打算的差别（有的多写一句 `active = 0`、有的少写、有的不设 Helix），`2c63a75` 收掉其中 11 个文件、净 −216 行；剩下的（`gui_caret_tests`/`gui_tests`/`gui_tutor_tests`/`gui_markdown_tests` 等）签名或内容真的不同，仍留在各自文件里。**注意 `settle` 画的是整窗（`app.frame_body`）而不是只有正文**：表格与图形那两页的「左列与主体互相认账」要它，只画正文会因为少了外壳那一层而永远不收敛（这一条改错过，三个用例红了）。
- 上一版 release（`fc2e1ff` 记录的那一轮）当时以为未变：`target/release/just-open.exe` 18,748,416 字节、sha256 `3e107c23…` 与上一版逐字节相同。这一轮只做两件不产出新二进制的事：（一）**关掉 egui 的「Unaligned」调试叠加层**——读者在 debug 版里看到的、盖在标题上那个红框是 egui 自己的 `debug.show_unaligned`（默认 `cfg!(debug_assertions)`，见 `egui-0.37.0/src/ui.rs:3042`），不是本项目画的；`src/theme/theme.rs` 的 `apply` 里把它设为 `false`，release 里本来就是关的，所以二进制不变（提交 `9ab9d0e`）。（二）**量了滚动到底有多快**：用程序自带的 `JUST_OPEN_FRAMES=<文件>` 计时器（每 120 帧写一行 p50/p95/max，慢帧单独写一行），release、610 KB 的 Markdown（600 节标题＋段落＋表格＋代码块）、`PageDown` 连按 300 次：稳态 **p50 1.6–2.8 ms、p95 2.5–4.8 ms、最慢 5.7 ms**；只有启动后第一帧 190–200 ms，而 20 字节的 `tiny.md` 同样是 190 ms，可见那不是 Markdown 的解析成本，是窗口首帧本身（字体图集等）。（**更正**：这段说「二进制不变」是错的——那行 `style.debug` 只在 debug 构建里存在，`cargo build --release` 当场失败，见下一条。）
- 现行 release：`target/release/just-open.exe` 19,040,256 字节（2026-12-12 09:21），sha256 `dbf104559345efd5e47106c3518051b238ca3e3083f1e03a46d6ec2855f7e4c8`（**德文目录**，见第六十一节。8 lib + 1476 bin + 2 ignored 全绿，提交 `1dc1552`）
- 上一版 release：`target/release/just-open.exe` 18,914,304 字节（2026-12-12 05:46），sha256 `2e6834242131797090dbe916a41e938f5cae7a8fb0ce94aa8e643427ed3740ee`，sha256 `a91639e7158e55143767753a86a60ad31f2ec00acdd98de53960eb94dfbef217`
- 更早：`target/release/just-open.exe` 18,892,288 字节（2026-12-12 03:45），sha256 `5625eb305ebfe1cdebab65f335f9f2913d9ad66eeba086bda411f6741051debb`
- 上一版 release：`target/release/just-open.exe` 18,860,032 字节（2026-12-12 02:15），sha256 `09c390aa1858f0874cf29b14fc82244e2c2ad449588be433b1323509ac02b236`
- 上一版 release：`target/release/just-open.exe` 18,856,448 字节（2026-12-12 01:53），sha256 `053f204a4f0f75daf0352b34e77c03523095eae5794ea4c7f40d63b65177dfae`
- 上一版 release：`target/release/just-open.exe` 18,851,328 字节（2026-12-12 01:26），sha256 `56d24691926d2dd0d8f18fb83750c4af96673feba0d56328bb6e74550b4cbbe9`
- 上一版 release：`target/release/just-open.exe` 18,847,744 字节（2026-12-12 01:07），sha256 `43aba04d66acba50b31e803fbfed01c05b7bea58dd4e6e9f2df7a952044b7e18`
- 上一版 release：`target/release/just-open.exe` 18,839,552 字节（2026-12-12 00:26），sha256 `758d507b646e89534cf2477711656ae11dee6dadd7493bc0d52c7337138caec2`
- 上一版 release：`target/release/just-open.exe` 18,833,408 字节（2026-12-11 23:54），sha256 `838144ced0b552fa63860a46d9641c2019a540d1936226ff9b06676d2fae44b1`（**多语言基础设施：菜单与日志读 Fluent 目录，`lang` 设置与 `--cmd lang`**，见第四十九节。8 lib + 1462 bin + 2 ignored 全绿，提交 `62886ea`）
- 上一版 release：`target/release/just-open.exe` 18,704,896 字节（2026-12-11 21:59），sha256 `489425545e09c57c8b23c10e5d2cc0a1c25a76d8abeef2be60adb086b7d70255`（**混排 run 逐 run 整形 + RTL 基行贴右缘**，见第四十八节。8 lib + 1455 bin + 2 ignored 全绿，提交 `8c9b574`）
- 上一版 release：`target/release/just-open.exe` 18,733,568 字节（2026-12-11 14:19），sha256 `896c5842489c5def6a4b984d10a3f492cfaae0a631e740fa0cef8973b85c17a0`（vendor epaint + `Galley::mirror_rows`，见第四十三节）
- 上一版 release：`target/release/just-open.exe` 18,733,568 字节（2026-12-11 13:44），sha256 `03927e392395fcbf370af55b452d1a7309bc06e252e5819d292cbd9995883018`（**P1.5a 的 run 表** `text::bidi::visual_runs` + 5 例；见第四十二节）
- 上一版 release：`target/release/just-open.exe` 18,733,568 字节（2026-12-11 13:08），sha256 `509f2513…`（P1.5a 第二步「真的画出来」试过并撤回，原委见第四十一节：码点反转对阿拉伯文错误、混排行有方框；绘制回退到 `cec0c09` 的状态，只保留 `fonts.rs` 的 Segoe 脚本兜底。8 lib + 1432 bin 全绿）
- 上一版 release：`target/release/just-open.exe` 18,733,568 字节（2026-12-11 11:49），sha256 `9eaecf05a43627de15fffce934c63bcd97a96a156dcbf3633075b3f59c3a5db1`（**P1.5a 第一步：段落方向**。egui 自己不排 bidi（epaint 的 `text_layout` 里还是 `TODO(emilk): heed bidi characters`），所以 `src/text/bidi.rs` 按 UAX #9 的 P2/P3 判段落基准方向：**第一个强字符**说了算（`L` → LTR，`R`/`AL` → RTL），一个强字符都没有就按 P3 的默认 LTR；LRM/RLM 这类显式标记自然生效。方向类的真值来自 `unicode-bidi`（本来就在树里，经 usvg 引入），这条依赖只是显式声明。`is_pure_rtl` 与 `reorder`（1 级整体反转 + 2 级把数字串再反转回来，使 `1,234` 不会被读成 `432,1`）已写好并逐条测过，但**还没有接到绘制上**——按「纯 RTL 才反转、混排留给 P1.5b」的分界，接的那一半要同时改绘制、命中与光标三处。这一轮只把 `direction_of` 接进状态条：当前行是 RTL 时事实栏多一个 `RTL`（实机：希伯来/阿拉伯两行显示、第三行 Latin 不显示）。6 条 bidi 测试。8 lib + 1431 bin 全绿，提交 `4074243`）
- 上一版 release：`target/release/just-open.exe` 18,732,544 字节（2026-12-11 11:27），sha256 `6fbc53116f174ec83057bb0f7c4eaa4290cf10470f33c78219347eab98f1426b`（一个压测撞出来的真缺陷：**Markdown 页面没有翻页键**。`↑↓ Home End` 都有，`PageUp`/`PageDown` 没绑，按下去什么也不发生——纯文本页正常，那一页在 `src/configure/plain/input.rs:221`。现在 `page_input::move_caret` 收下两键，按「这一页画出了多少行」步进：`caret_rows::rows_on_page` 数的是与页面矩形相交的 run 的去重顶边，`caret::page` 把 `above`/`below` 重复那么多次，到头自然停住；不用平均行高去除，因为一页里标题、代码、正文没有统一行高，猜一个就会在第一次按键冲过页底。顺带把 `caret.rs` 超预算（366 > 350）的纵向运动拆到 `src/configure/markdown/caret_rows.rs`，`caret` 用 `pub(crate) use` 转出去，调用点一字未改。两条测试：两行下正落第三行、超页高止于末行、上行止于首行、单行等于方向键。8 lib + 1425 bin 全绿，提交 `e6fa06a`）
- 上一版 release：`target/release/just-open.exe` 18,731,008 字节（2026-12-11 05:00），sha256 `2f9f3cbdd69820af9a06553b599958f140294f04d6d8b919cfbc8d76862416f1`（**行高从估的 1.5×字号改成按字体的实测行高**：`src/geometry/rows.rs` 的 `ROW_LEADING = 1.5` 与 `text_util::row_height()` 删掉，改由 `src/app/view/viewer_metrics.rs::row_metrics()` 一次量出 `row_h`/`baseline`/`ascent`（量 `HxWg` 里最高的上延与最深的下降，基线落到 0.2 点栅格），`egui` 的 `Fonts` 缓存让它只量一次；行、光标块、选区带、折行、缩进导引、点击命中、Markdown 预览、代码块、表格、以及 `harness::row_h()` 都读这一个数。13 号等宽下 19.5 → 15.0，于是行距与字形贴合、`Ctrl+A` 的整行带不再高出字面。顺带 `text/highlight.rs` 的 `highlight_prefix` 收下 `line_height` 参数（不再自己乘 1.5），`syntax_rows` 只在折行时才带 `line_height`。`gui_caret_tests` 的「光标压在它覆盖的字形上」改成按绘制出的 galley 反推单元格（并把这段探针按 350 行预算拆到 `src/gui/caret_cell.rs`；行号 galley 与查找栏 galley 都按「全数字」「高度≠行高」排除）。8 lib + 1423 bin 全绿，提交 `7461ee6`）
- 现行 release：`target/release/just-open.exe` 18,729,472 字节（2026-12-11 02:08），sha256 `e16537c419cf042a8ad2db28c71e8da17f41452a66c10c7206b058bd4a7eeabb`（审计第四节前提 3 的复核与钉住：报告说 `places.rs` 把字节列当字符列用——核实后不成立，它记的是 `Doc::line_col`（字符列）；但同一次核对发现映射体真正的边角：行索引未就绪时 `line_start` 返回文件长度，`Doc::line_col` 因此把列算成 0，现在映射体的 `line_col`/`index_of` 搬进 `src/app/edit/doc_mapped.rs` 并取 `min(index)` 保证切片合法；新增 `a_mapped_line_reports_character_columns_too`（`第中文行`：字节 3 → 列 1，字节 12 → 列 4）。8 lib + 1424 bin 全绿，提交 `cd60c5f`）
- 上一版 release：`target/release/just-open.exe` 18,729,472 字节（2026-12-11 01:36），sha256 `a740d98173a0528679c17a2ee610163fff321e2e570f1369b365053f2a804565`（`docs/audit.md` 2.1 收口：**一帧的几何只剩一个值**——`viewer_input_frame::Geometry`、`viewer_caret::Caret`、`viewer_caret::Follow` 三个平行结构删掉，统一成 `viewer_hit::Canvas`（补上 `last` 字段）；输入、行、光标、标签、命中都读同一个 `&Canvas`，`hscroll` 只多一个 `max_x` 参数。顺带修掉一个真 bug：`canvas.long` 从来没被赋值（一直是 `None`），于是超长行上的点击是从第 0 列量的，而现在在构建后写入。`src/app/view/text_util.rs` 也去掉了一处二次导出的 `row_y`。净 −57 行，8 lib + 1423 bin 全绿，提交 `a7aeb0e`）
- 上一版 release：`target/release/just-open.exe` 18,735,104 字节（2026-12-11 01:07），sha256 `3d3b74653d63d97aa8fe23fafa249273537a777e23a26edbd60c63afda463153`（一件事：**一个标签的缓冲与基线只在一处建**（`docs/audit.md` 3.4）。以前编辑侧 `src/app/control/files.rs` 用 `text_hash` 加窗口长度手拼 `Snapshot`，渲染侧 `src/app/view/buffer_seed.rs::ensure_buffer` 又 `Doc::load`/`Doc::new` 加 `Snapshot::of` 各建一次——同一事实两种构造，正是「未保存」在没人碰过时翻面的途径。现在两处都走 `src/app/edit/buffer.rs` 的 `build(path, loaded, crlf)`；还没有 buffer 的大文件用同文件的 `window_baseline()`，注释写明它是临时的，`ensure_buffer` 会用整篇基线替换。`src/app/edit/buffer_tests.rs` 四条：整篇读取且基线是整篇、无文件保留载入文本且带 crlf、临时基线等于整篇基线（同一文本两种时刻同一规则）、新 buffer 不报修改。提交 `bbc2d66`）
- 上一版 release：`target/release/just-open.exe` 18,735,104 字节（2026-12-11 00:41），sha256 `3f4802a8b25b66db9f88f283f816755df1466f15971c4eec99a6a2413a1c7879`（执行 `docs/audit.md` 里除「外观重排」之外的余项，逐项走门禁后各自提交：**1.6 一处切行**（`src/text/columns.rs` 的 `byte_of`/`slice`，`d57ea85`）；**1.3 Markdown 少一次全文复制**（`resolve_relative_targets` 返回 `Cow`，无事可改时借用，`6ff1aac`）；**1.1 只给读它的页复制文本**（`RenderConfigure::reads_source`，参数改借不克隆，`37ff7a3`/`61db5eb`）；**1.8 调色板去锁**（每帧调色板进 `thread_local`，锁只留给主题切换，`522f691`）；**1.5 折叠扫描收敛**（`partition_point` 定界，`7fbb289`）；**3.6 脏状态一个门**（`recompute_dirty` → `note_edit_changed`，并加源扫描测试，`d303360`）；**2.5 `configure/mod.rs` 按职责拆分**（341 → 103 行，新增 `view.rs`/`traits.rs`，`35eb4fe`）；**2.6 抽 `src/geometry/`**（`configure` 不再经 `app::view` 拿行/列几何，`48d85e7`）；**2.1 部分**（输入侧的 `Frame` 直接持有绘制侧的 `Canvas`，`f498329`）；**前提 8 保存原子性**（新 `src/app/edit/atomic.rs`：同目录临时名 + `rename`，失败删临时名，`a807d9d`）。3.4（基线快照三处）与 2.1 余下的 `Mapping`/`Mapped`/`Rows` 合并没动，理由写在 `docs/audit.md` 第六节：都在打开/绘制主流程上，错误代价是「打开即脏」或「点和画对不上」，要先补能区分的回归测试。）
- 上一版 release：`target/release/just-open.exe` 18,753,024 字节（2026-12-10 21:35），sha256 `eff7a0e210a8736c16c13f1d6ae311a42a5ec5b55bc27d3e92e7ab88fe089706`（在 `c2cfd2d0…` 那一版之上，执行审计第五节余下三条里的三条「看不见外观」的：**一、字号只有一个数**——`src/configure/typography.rs` 的 `SIZE_DEFAULT`/`SIZE_MIN`/`SIZE_MAX` 是唯一来源，设置默认值、参数默认与范围、视图浮窗的 `字号` 步进器、`set_body_size` 的 clamp、`hex.rs` 与 `json.rs` 的 `unwrap_or` 与基准比例都读它；**二、字体只有一个字段**——`App.font_file` 与 `documents.rs::persist()` 里的手工同步整条删除，字体只存 `Settings.font_file`；**三、字样表与菜单行共用行几何**——`menu_row::ROW_H`（26）与 `GUTTER_X`（14）由两边共读，像素未变（样例表文字缩进 26 与菜单 24 的 2 px 差异是刻意的，已加注释）。测试 8 lib + 1410 bin 通过、2 ignored，提交 `dc19b28`。）
- 上一版 release（2026-12-10 19:52）：`target/release/just-open.exe` 18,754,048 字节（2026-12-10 19:52），sha256 `c2cfd2d0bccef2b11821a1bc15075e00e4fee5a1705a61178c98a87b82228a0a`（在 `2c5d2e2…` 那一版之上，执行 `docs/audit.md` 批准的三条中的两条半。**一、映射文档不再整篇哈希**：`recompute_dirty` 对 `Body::Mapped` 走的是 `Doc::spawn_hash` → `Job::ready(self.hash())`，即在本线程把整篇解码、拷贝、哈希；而映射文档的每个写方法（`insert`/`backspace`/`delete_forward`/`undo`/`redo`/`replace_range`）对 `Body::Mapped` 都是空操作，它**永远不可能未保存**，所以现在直接判干净、不起作业（`src/app/edit/dirty.rs`；`dirty_tests.rs` 三条钉住：映射不脏不起哈希、绳文与存档相同不脏、长度不同当场判脏不必哈希）。**二、图片后缀只剩一张表**：`src/types/picture.rs::SUFFIXES` 是唯一来源，`kind` 在分派前先按它把图片判成二进制，`image` 配置的 `suit()` 也读它——三张各写一遍的表（`kind`、`image`、`csv`）里那张错的正是 `.jpe`：`kind` 说它是图片、`image` 不认它，于是 JPEG 被当成文本按只读字节页打开。测试逐项断言「表里每个后缀都被 `kind` 判为二进制、都被配置接受」，另加一条 `.jpe` 的具名回归。**这条只到路由为止**：截图实测 `.jpe` 落到「图片」页但画的是红三角——`egui_extras` 用 `image::ImageFormat::from_extension` 判后缀，表里只有 `jpg`/`jpeg`/`jfif`，没有 `jpe`。于是 `ImageRender::loader_uri` 对 `image` 不认的后缀改用 `bytes://<名>.jpg` 并 `ctx.include_bytes` 一次，让同一个 JPEG 解码器吃到字节（实机：400×200 的真 JPEG 改名 `.jpe` 正常显示；`needs_bytes` 有测试钉住 png/jpg/gif 不走这条路）。顺手把 `.tab` 认作文本（`csv` 早已接受它而 `kind` 不认）。**三、`JUST_OPEN_TIMING` 只读一次**（`OnceLock`），不再每次取进程环境锁。测试 8 lib + 1408 bin 通过、2 ignored。报告里「每帧 `capture`」一条在量级核算后判为噪声（每可见行一个小 `String` 加一次 `chars().count()`，几十 µs），已降级不做，理由写进 `docs/audit.md`。）
- 上一版 release：`target/release/just-open.exe` 18,749,952 字节（2026-12-10 16:08），sha256 `121258aa55cd58db39b8045e584a3422da5aa8e28840a77ff0f9749003af5fe9`（在 `39df483…` 那一版之上，一件事：**光标与点击都用读者选的那张脸来量**。前缀宽度缓存 `viewer_metrics::PREFIXES` 的键只含文本与字号，于是换字体族之后仍然沿用先测的那一族的宽度——默认等宽下的光标块贴在等宽字形上，换成衬线/无衬线就贴在字形的左半边或右半边，读者说的「视觉光标不贴合字体」就是它。这行缓存由 `045407d`（2026-11-05）引入，`d1e8ecc` 只把文件从 `src/app/viewer_metrics.rs` 挪到 `src/app/view/viewer_metrics.rs`（0 行改动），所以是远古残留而不是这一轮改坏的。现在键里加了 `font.family`；顺带把三处仍在用等宽假设的地方改成同一次测量：`viewer_cues::canvas_advance`（原 `size * 0.6`）与 `indent_guides`/`draw_matches` 的 advance 都向 `viewer_metrics::width` 要 `"0"`/`" "` 的实际宽度，`viewer_hit::Canvas` 新增 `font` 字段，点击改用画行的那张脸量（原来固定 `FontId::monospace(self.font_size)`）。两条测试钉住：`viewer_metrics` 的「同字号两种族各自量自己的宽度」（删掉 `font.family.hash` 那一行立刻失败，报 `one size, two families, one cache entry: 101.15625 vs 101.15625`），`viewer_hit` 的「点击用画行的那张脸量」。测试 8 lib + 1404 bin 通过、2 ignored）
- 上一版 release：`target/release/just-open.exe` 18,748,928 字节（2026-12-10 03:30），sha256 `0a48cd41bfd850e74046674f26becf6c5b46054d4fffa871992369ed23eef725`（在 `8b83b35…` 那一版之上，一件事：**三张浮窗换成同一套画法**。问题出在配色而不是布局——`theme::floating()` 填的是 `Surface::High`，而 M3 的色调是「浮得越高越往强调色上偏」（`Surface::High.tint() = 0.08`，页面用的 `Lowest` 是 0），于是卡片永远比页面深一档灰，像贴纸；再叠一条 header 分隔线，就成了读者说的「丑陋的灰底 panel」。现在卡面直接用页面的 `Surface::Lowest`，边界只靠一条 1 点细线与更深的影子（偏移 (0,6)、模糊 20）；共享卡的 header 从 30 点收到 26 点、标题 12 点 `text2` 换成 11 点 `text3`、标题下的分隔线删掉、`×` 平常只有 55% 强度、指针进卡才实——「一直满强度的叉」是家具，「安静等你」才是出口。选中态从整条 `theme::accent()` 实心带改成 8% 的强调色薄雾（`from_rgba_unmultiplied(accent, 22)`）加左槽一个勾：勾已经说明是哪一行，底色只该把眼睛放对地方。消息历史的行不再用等级色块，改成时间（左槽 52 点）、等级词（右槽）、正文三段，错误行整行用 `theme::error()`。字体卡收成一张清单：等宽／衬线／无衬线／系统字体四行，各用**自己的字体**写例子；`系统字体` 被选中时在它下方展开当前字体文件名与 `选择字体…`（卡片高度随之 164/192 两档，明细行不会再被挤出可视区）；选择字体卡把搜索框换成放大镜加无边框输入、条数写进标题、底部一条「Aa 0123 中文示例 + 当前字体名」——列表是唯一的滚动区，底栏因此永远在。实机截图逐张对过（2200×1440、release 与 debug 同源）。提交 `39df483`（卡面）、`634854f`（共享卡与消息历史）、`048b50d`（字体卡））
- 上一版 release：`target/release/just-open.exe` 18,758,656 字节（2026-12-10 01:29），sha256 `989642b0fb23b1bd0e16b18f41d9d4b473f04723019cde31ed0dbbb19c29c442`（在 `8b83b35` 那一版之上：**字号、字体、折行只留一个入口**——那张塞着字体码、字体文件、自动换行与缩进的「排版…」浮窗，连同 `src/app/ui/typography_panel.rs` 及其测试一起删了；视图菜单现在是 字体／字号／页面亮度 三行，字体行用灰字写出当前字体族，点开是一张清单：等宽、衬线、无衬线、系统字体各用**自己的字体**画 `Aa 0123 中文示例`，底部是 `自定义 Maple Mono NF CN` 与 `选择字体…`（后者才打开字体文件窗，标题改为「选择字体」）；读数用 `DragValue`，字号能拖也能输入。顺手修了两个真 bug：同一浮窗里两个 `+`/`−` 共用一枚 widget id（debug 版把「First/Second use of Widget ID」红框盖在那两枚按钮上，点击落到先注册的那个），id 现在带行名；四行宽度改成一次量定，不再一帧比一帧宽几个点。**并修掉上一轮的 release 编译错误**：`9ab9d0e` 的 `style.debug.show_unaligned = false` 只在 debug 版编得过（`Style::debug` 这个字段只在 debug 构建里存在），`cargo build --release` 因此一直失败而没被发现，上一版 release 实际停在滚动条那一版；现在那行由 `#[cfg(debug_assertions)]` 包住，release 才真正带上「关掉 Unaligned 叠加层」。测试 8 lib + 1402 bin）
- 上一版：`target/release/just-open.exe` 18,748,416 字节（2026-12-09 21:49），sha256 `3e107c23ab5a6b4c81364731261356c9d86bc325e3f471719885e0a6ed521407`（在 `adbe04d` 那一版之上，一件读者当面提的事：**Markdown、JSON、CSV、十六进制、图片、SVG 都有可见的滚动条了**。egui 自带的条在这个配色下等于不存在——浮动态宽度从 2 点起、`dormant_handle_opacity` 是 0，而手柄颜色取自 `widgets.inactive.bg_fill`，本主题把它涂成透明——于是六个区都能滚却没有任何迹象。现在它们用文本查看器早就有的那条：静止时一根发丝，指针靠近时是一段可抓的轨道。偏移仍归 `ScrollArea`（滚轮、拖动、夹取都是它的），所以条上的拖动被记成「下一帧的请求」。第一版把请求按 `ui` 记，而条是从区块交回的子 `Ui` 里画的、区块本身建在父 `Ui` 上——两个作用域 id，于是请求写在没人看的地方：条对每一次拖动都有反应，页面一动不动。现在键由调用方自己的 salt 得来（`pending_key`），`a_drag_on_the_bar_asks_the_area_to_move` 与 `a_queued_offset_is_spent_by_the_area` 各钉一半，`a_page_that_fits_needs_no_bar`/`a_long_page_can_reach_its_last_line` 钉几何。实机：六页都画得出、跟着滚轮走（未折行的 Markdown 页比窗口宽，所以条的位置由调用方传入的可见矩形决定，不能从 `Ui` 上读）。
- 上一版 release：`target/release/just-open.exe` 18,745,856 字节（2026-12-08 18:23），sha256 `d5c043fe458d9225aa2637b4f3540387634a1f010e8754dc71bf7ff0d2b00591`（在 `12ae463d…` 那一版之上：**字号与字体也归窗口**。`size`/`font` 以前和 `wrap` 一样声明在每个配置的参数表里，于是「排版…」与 `--cmd typography` 写的是**每配置**的值（`typography_panel::set_value` 把同一个数复制进所有 `config_values`），而 `startup::config_defaults` 又把参数默认值（`size = 13`）灌进每个配置，`active_value("size")` 永远 `Some(13)` —— 结果 `[window] font_size` 从未真正生效，读者在窗口里改的字号被另一条静默压过。现在面板、视图菜单、`--cmd typography size|font|wrap` 都写窗口的那一组值（`font_size`、新增的 `font`、`wrap`），并顺手删掉当前配置的同名覆盖；`config_defaults` 过滤掉 `typography_keys()`，只有手写的 `typography.<配置>` 或 `rule.<后缀>` 才会覆盖——那才是每配置形式存在的意义。`body_font()` 的字体码兜底改为 `settings.font`（0 等宽 / 1 衬线 / 2 无衬线 / 3 系统字体）。旧文件不需要手改：`typography.<配置> = 0,15,1` 这类位置式行与复制出来的 `size=13`，在 `[window]` 什么也没说时被折进窗口、只是重复时被删掉（`Settings::migrate_typography`，`src/settings/settings_typography.rs`）。`src/gui/gui_font_tests.rs` 两条钉住（正文字体跟窗口、带 `font` 的 `[window]` 往返），`src/settings/settings_tests.rs` 一条钉住「不同就算覆盖、相同就算复制」。`typography_panel.rs` 的代码测试搬去 `typography_panel_tests.rs` 以守住 350 行。）
- 上一版 release：`target/release/just-open.exe` 18,734,080 字节（2026-12-08 16:52），sha256 `12ae463d25db889714f9583813167ec7301d81bc2604d20c7e813d161d47b6c6`（在 `64e35244…` 那一版之上：**自动换行改成窗口的一个属性**。它原来和字号、字体一起声明在每个配置的参数里（`typography_keys()` 的 `"wrap"`、`typography_parameters()` 的那一项），于是同一个开关有三种作用域——`rule.<后缀>.wrap`、`typography.<配置>`、`[window] wrap`——却有两个门写不同的地方：工具栏/视图菜单的 `Action::Wrap` 写的是**每配置**（`set_parameter("wrap", …)`，还特意注释「不应碰全局默认」），而 排版… 的勾选框写的是**窗口**（`typography_panel.rs` 的 `set_value("wrap", …)`）。读者文件里的 `typography.默认 = 0,13,1`（旧位置式第三位是折行）因此把「默认」这个配置钉成 wrap=1，压过了 `[window] wrap = false`。现在 `wrap` 从参数表里整个拿走（`typography_keys()` 只剩 `size`/`font`），`body_wrap()` 只读 `settings.wrap`，`Action::Wrap` 与 `--cmd typography wrap` 都翻那一个值，位置式旧行的第三个数在读盘时被丢掉、下次存盘不再写出；唯一例外是「某行太长、折行索引盖不住」这一页，它记在 `TabView.nowrap` 上只让本标签横向滚动，读者再要折行时清掉——不再去改窗口的开关。`src/gui/gui_wrap_tests.rs` 两条钉住它（`body_wrap` 只跟窗口走、任何配置都不再往盘上写 `wrap`）。
- 上一版 release：`target/release/just-open.exe` 18,733,568 字节（2026-12-08 16:11），sha256 `64e3524421042ef2eaf10f59babf92b7a584c237b247552f79ae04d68c200f95`（上一版是 `bd3672cd…`，这一版只做一件事，也是用户当面裁定的：**「对照」整套删掉**。原话：`删了这个模式，彻底删了。功能需求没问题，但是他不适合交给现在的你。一个不完善的功能远远丑陋于没有这个功能`。删掉的是开关（`typography.rs::compare_parameter()` 与五处 `parameters()` 里的 push）、每页左侧的源码列（`configure/compare_column.rs`、`markdown_compare.rs`）、两套「页面滚到哪一列知道哪个字节」（`json/follow.rs`、`svg/follow.rs`、表格的 `followed()`、Markdown 的 `compare_follow_*`/`compare_pull`）、只服务它的扫描器（`json/scan.rs`、`svg/scan.rs`、`text_lines.rs`）、只服务图片事实列的 `image_depth.rs`、每标签的第二文本面 `app/edit/pane.rs`、`Companion` 枚举与 `companion::publish`、`Command::Compare` 与 `compare on|off`、`View.editor`/`View.side`/`View.grammar` 三个字段，以及 `gui_compare_tests`/`gui_image_facts_tests`/`gui_json_follow_tests`/`gui_svg_follow_tests`/`gui_table_follow_tests` 五个真帧测试。JSON 只剩树、SVG 只剩图、表格只剩表、图片只剩图与缩放行、Markdown 只剩页面，都占满窗口宽度。净结果 −2 971 行（+68/−3 039，43 个文件）；`cargo test` 1388 条全绿。
- 上一版 release：`target/release/just-open.exe` 18,772,480 字节（2026-12-08 14:31），sha256 `bd3672cd11ed27609f5463b55909b562ee2153e9efa647891e371456adee429f`（在 `d3c4aa2f…` 那一版之上，两件事，都是「光标是文件里的一个位置」这件事推到底：**源码栏也画同一个光标与选区**——读者要的是「一侧有光标选择，另一侧是对应过来的光标选择」，`compare_column` 原来只在键盘落到它这一面时才画（`memory.has_focus`），于是页面的光标在源码栏里看不见，对应关系读不出来；现在 `caret` 恒为真，页面有哪个字节的光标、源码栏就把同样那些字节上色，当时那条「源码栏第一行总被选中」不是画了两份，而是带子停在第一行不走。**「拖到文本区外继续滚」只认真在拖**——`viewer.rs` 的横滚分支原先只判 `doc.selection().is_some()`，而选区在松开鼠标后还活着，于是只要有选区、指针又停在文本区外，视图就每帧挪约一个像素（源码栏会自己被推着往左走，实测两秒 8 像素）；现在 `viewer_xscroll::drag_push(pointer, held, selection, clip)`，`held = input.pointer.any_down()`。`a_selection_nobody_is_dragging_pushes_nothing` 钉住它。实机：点页面 → 源码栏的带子跳到对应那一行，`S-Right` 三次后两边选区一致，两秒内源码栏逐像素不变）
- 上一版 release：`target/release/just-open.exe` 18,773,504 字节（2026-12-08 07:36），sha256 `d3c4aa2fe60d8128c73d2c1a5e17181edfbac7770daba7b0675bf5a0c7c132c1`（在 `e926209e…` 那一版之上，三件事，都是「一帧不要重算不必要的东西」：**同一份文本不再每帧重新解析**——`map::blocks` 对 `docs/handoff.md`（188 KB、593 块、7 486 段）每次 3.2 ms，而重画帧根本不需要它，只有「刷新」「换宽」「换文本」才需要；现在 `src/configure/markdown/blocks_cache.rs` 的 `Blocks` 用「长度 + 摘要」认文本（摘要 0.04 ms 对整份解析 3.2 ms），命中就 `Rc::clone`，需要改写时 `Rc::make_mut` 才真的复制，于是「刚打的几个字节按字面画」也不必每帧重解析；**装饰不再逐块扫全部片段**——`flow::chrome` 与 `flow_table::chrome` 原来对每个块、每一行都把 7 808 个 `Drawn` 过一遍（约 460 万次比较，每帧 6.9 ms，空闲帧也付），现在 `src/configure/markdown/flow_runs.rs` 的 `Runs` 一趟遍历建「块 → 面积 / 锚点 / 单元格」索引，装饰按块直取，并跳过与 `clip_rect()` 外扩 4 点不相交的框，6.9 ms 变 0.2 ms；**滚动只搬矩形、不再重排**——`Page::moved_to` 原先是「原点变了就 `refresh()`」，滚一格就把 7 808 段全部重新量一遍字体（17–29 ms），而文本一个字都没变；现在按差值平移每个矩形与单元格，`Page::keep` 相应改成 `kept()`（只记「这一帧已经画过」，`page::frame` 因此不再自己排一次），`page::frame` 里的 `map::blocks` 也移进「这一帧没人画过」的分支。实测（debug 构建、`docs/handoff.md`）空闲帧 9–11 ms → **3.4–3.9 ms**，滚动帧 17–29 ms → **3.1–4.5 ms**；`a_scrolled_page_carries_its_rectangles_along` 钉住「滚动搬矩形且不要求重排」，`flow_runs` 两条钉住索引（面积并集、锚点取第一个没有 galley 的段），`blocks_cache` 三条钉住「同文本复用、变了重解析、读副本不影响缓存」）
- 上一版 release：`target/release/just-open.exe` 18,768,896 字节（2026-12-08 05:36），sha256 `e926209eec23a1dc18222fcdcf31254bc0b49952aa8008d4a87e4a11ccef565e`（在 `f7814222…` 那一版之上，两件事，都是把两份一样的代码收成一份：**事实列的字节数只有一种写法**——图片页的「大小」与字节页的「大小」各写了一遍三分支，一处在千字节以下说 `939 字节`、另一处说 `939 B`，读者对着两页比大小时无从判断差别是不是有意义的；现在 `src/text_size.rs` 一份 `bytes()`，说 `B`（状态条本来就是这么说的，而状态条是这个数字被看得最多的地方），于是图片页那一格从 `939 字节` 变成 `939 B`，字节页一个字都没动；**「列被读者搬走了吗」只有一种判据**——JSON 的树与 SVG 的图各自写了同样三行 `(placed - forced).abs() > 0.5`，现在`src/column_place.rs::moved_by_reader(forced, placed)`，两页各自保留自己的 `followed` 相等判断（那是它们真正的差别）。两个模块都放在 crate 根：`src/configure/mod.rs` 已顶到 350 行预算，放进去就超；两处各带单测（`a_megabyte_is_a_thousand_and_twenty_four_kilobytes_not_a_million_bytes` 钉住二进制边界，`a_column_more_than_half_a_point_away_was_moved_by_the_reader` 钉住半点的意思））
- 上一版 release：`target/release/just-open.exe` 18,768,896 字节（2026-12-08 05:12），sha256 `f7814222b256a66cc8da4c05325f2977c38bdf3f6e221f402d65527027f9191b`（在 `f3b6a12a…` 那一版之上，一件事：**图片的尺寸改成向解码器要**——`src/configure/image_size.rs` 原来按格式手写了五个解析器（PNG 的 `IHDR`、GIF 的屏幕描述符、BMP 的有符号高、WebP 的三种布局、JPEG 逐 marker 段走到 SOF），每一个都要自己知道数字在第几个字节，而 `Cargo.toml` 里 `image` 明明开了 TIFF 与 ICO 这两门，五个解析器一个都不认。现在是一行 `ImageReader::open(path)?.with_guessed_format()?.into_dimensions()`：每个编解码器都在头里回答尺寸，一个像素都不读；213 行变 81 行，TIFF 也说得出来了（`a_tiff_is_read_by_the_decoder_this_never_had_a_parser_for`）。位深没有跟着换，因为解码器只会报它自己转换之后的像素类型：1 位扫描与 16 位照片出来都是 8 位灰度、调色板 GIF 出来是 RGB——而那些正是「位深」「色彩空间」两行要说的东西，所以 `image_depth.rs` 仍自己读那个字段，`read_head` 随之从 `image_size` 搬进它。测试改成让编码器现场写出 PNG/GIF/BMP/JPEG/TIFF 再问尺寸，`gui_image_facts_tests` 里「1 位扫描不许被说成照片」那条仍然绿）
- 上一版 release：`target/release/just-open.exe` 18,567,168 字节（2026-12-08 04:20），sha256 `f3b6a12a4505dcb57c7a29353bb8ff2beca187eac645729572230de40b49247e`（在 `fdf0e001…` 那一版之上，一件事：**左列（对照的源码列）在别的控件拿着键盘时也能按下去了**。`src/configure/plain/apply.rs` 原来用 `egui_wants_keyboard_input()` 算「别处」，而它的实现就是「窗口里有没有任何控件持有焦点」，这道门把**指针**也一起关掉了：页面为 IME 保留的零尺寸输入框、刚关掉的配置浮窗里那个已经消失的控件，只要留下一点焦点，左列的 press 就没人接，`ui.interact` 不注册，于是它也永远拿不到焦点、再也回不来——能读不能改，而且改的地方永远不是点的地方（实测点一处、字落在别处的光标上）。现在「别处」是「别的控件持有焦点」（`memory.focused()` 与本面 `("view-click", id)` 比），键盘仍归持键者、指针不再归它管：按下正是把键盘要回来的手段。同一笔里左列的光标改由焦点决定（`compare_column` 先问 `memory.has_focus` 再决定 `caret`）——一个文件一个光标，两面不可能对不上位置，能对不上的只是「谁画它」，两面都画等于说有两处在等输入。`src/gui/gui_compare_tests.rs::a_press_in_the_source_column_takes_the_keyboard_from_a_field_elsewhere` 钉住它（先跑一遍不改的代码确认会红：光标停在 0）。实测：点配置浮窗再关掉、接着点左列，光标落在点的那一行，打的字就插在那里；反向（列里打字 → 点页面 → 再打字）页面对了同一道理）
- 上一版 release：`target/release/just-open.exe` 18,566,144 字节（2026-12-08 01:53），sha256 `fdf0e0016ba5bf6bd741bec21b9901f306ce538238c603014e9990931d80d95f`（在 `e1558afb…` 那一版之上，一件事：**按在工具栏上的那一下不再落到页面上**。页面是一整根高列，滚动区只是它的一扇窗，所以页面的矩形在窗口上下都伸出去了；工具栏、菜单和标题栏画在同一层、同一列，于是「在矩形里」和「看得见」是两个不同的问题，而此前只问了前一个。点配置浮窗、按 `B`、点 `≡`、点标题栏的最小化，都会被当成按在某条已经滚到窗口上方、根本看不见的行上：光标搬家到那里，页面随即滚过去把它顶到最上面，手感上就是「页面从手底下走掉了」（实测状态栏从 `1:1` 变成 `11:19`）。现在 `page::frame` 把取点区与 `ui.clip_rect()` 求交，press 只在看得见的地方算数（`src/configure/markdown/page.rs` 九行 + 注释）。`src/configure/markdown/page_press_tests.rs` 两条钉住两头：滚出窗口的那一行按下去什么都不发生，窗口里的那一行按下去光标照落在那个词上（先跑一遍不改的代码确认第一条会红：`Caret { at: 0 }`）。
- 上一版 release：`target/release/just-open.exe` 18,566,144 字节（2026-12-08 01:25），sha256 `e1558afbacf47b1039ffb3e4114cf6ae73948439abdd458dff44c2339657e12b`（在 `2D909299…` 那一版之上）。这一版把 SVG 的字节交给光栅器自己的解析器读，并把「源码栏第一行总被选中」的真正来源堵掉：`svg/scan.rs` 用手写的标签机器改成了 `resvg::usvg::roxmltree`（`usvg` 的 `pub use roxmltree;`），`node.attribute("id")` + `node.range()` 让「图片认识的那个元素」和「左列要带的字节」出自同一次读文件，手写扫描器 180 行删掉；两份逐字相同的 `line_of` 合并进 `src/configure/text_lines.rs`。色带的真凶不是 `marks` 而是 `viewer_selection::draw` 读全局那一份选区（`helix_state::selection`），于是一个没有光标的面照样把页面的选区画到自己字节上——现在 `!settings.caret` 时直接不画。同一笔里对照列也听 `wrap` 参数了（原来写死 `false`）。
- 上一版 release：`target/release/just-open.exe` 18,570,752 字节（2026-12-07 17:53），sha256 `2D90929991B3F96BC15749B387E3DF110688370BC394B709DE06205F932143E3`（在 `BB9E4E56…` 那一版之上）。这一版给对照列的源码补上语法着色：`configure::View` 多了 `grammar` 一个字段，由 `renderer.rs` 用 `active_highlight_suffix()` 填，`compare_column` 把它交给 `ViewSettings.highlight`，于是左列的 JSON/表格/Markdown 源码与单独打开时同色。同时去掉两件东西：一是不再拿页面递来的 `marks` 当查找命中画色带（那正是「源码栏第一行看起来总被选中」的来源，参数保留但不再绘制），二是不再画光标带——光标属于右边那一面，两边都画等于说有两处在等输入。
- 上一版 release：`target/release/just-open.exe` 18,569,216 字节（2026-12-07 15:42），sha256 `BB9E4E569EE523CD65EC55E9F945091F7B0C3B3C093A8C9F9F1DFCE15ED76AB5`（在 `6F3AEDCD…` 那一版之上，只有一件事：**只画窗口看得见的那些片段**——一页长文档会把自己所有片段一直留着，重画时又照着这张表把每一个都画一遍；`docs/handoff.md` 那样 178 KB 的文档是 7 606 个片段，其中 7 562 个在窗口下面，而它们就是一次滚动帧的全部代价（22–36 ms 的帧里占 16–20 ms）；裁剪发生在 egui 内部，代价早就付掉了。现在 `flow_draw::paint` 先取 `ui.clip_rect()` 外扩 4 点作为「画布」，与它不相交的片段直接跳过，于是半压着边缘的那一行仍然照画。同一份文档实测：重画从 16–20 ms 掉到 0.8–1.5 ms，整帧从 22–36 ms 掉到 8–10 ms；`flow_draw_tests` 新增 `a_repaint_leaves_out_what_the_window_cannot_show`，把窗口放在页面顶部数框与点在四千米处数框，后者必须为 0（先跑一遍不改的代码确认它会红：40 对 40））
- 上一版 release：`target/release/just-open.exe` 18,569,216 字节（2026-12-07 14:05），sha256 `6F3AEDCD302167508431EDE7C370CF9785951F1E571ACB09BE2FC06CDC2FCFEE`（在 `CB1874E9…` 那一版之上，三件事：**对照是每一页自己的开关**——它此前是窗口级的一个布尔（`settings.compare`），于是「看表格时开着、看文档时不想开」要来回拨同一个全局开关，而且这个开关挂在视图菜单里、离它作用的页面很远；现在它是每个页面配置自己声明的参数（`typography.rs::compare_parameter()`，Markdown/表格/JSON/SVG/图片五处 `parameters()` 各自 push 一个），于是自动获得同一套取值优先级（`App::active_value`：先每标签规则、再每配置的值）、同一套存盘（`typography.<配置> = compare=1`）与同一个入口（配置浮窗里的一行；`--cmd compare on` 仍可达）；**布尔参数改成打勾行**——配置浮窗原先把每个布尔画成 `egui::Checkbox`，而本主题把 `widgets.inactive.bg_fill` 与 `bg_stroke` 都设成透明，未勾选的方框什么都不画，于是「对照」只是一行没头没尾的字，既找不到也点不着；现在开/关参数走视图菜单同一种打勾行（`menu_row_icon` + `Glyph::Check`），数字参数仍走「− 值 +」步进器；**配置浮窗只剩它自己的东西**——删掉「跟随文件类型」整行（那一行用一句话重复了勾选已经说过的事，而且没有任何行被勾选时读起来像坏了；现在勾选永远落在本标签实际在的那个配置上）、删掉字号/字体/折行三个旋钮与「排版…（全部文件类型）」入口（那是窗口级的一个选择，视图 → 排版… 是它唯一的门）、「语法」只出现在真会用它的纯文本视图（`Configure::syntax_field()`；Markdown 与表格虽然可编辑却由自己的解析器上色，那条提示在那儿命名的是没有人读的语言）、弹窗宽度从被长说明撑开的约 445 逻辑点收到与文件/编辑/视图菜单一致的 200 点；**视图菜单不再兼管窗口**——侧边栏（菜单栏「目录」已是它的门）、工具栏（工具栏自己就是它的门）、全屏（窗口标题栏的事）三行搬走，永远置顶留下。`src/gui/gui_menu_tests.rs` 的行位断言、`typography.rs` 的存盘往返四条、以及 `gui_compare_tests`/`gui_table_follow_tests` 等五个真帧用例钉住这些判据）
- 上一版 release：`target/release/just-open.exe` 18,603,008 字节（2026-12-07 08:58），sha256 `CB1874E9E8FFE684DF8A4ECC6424B8334A8985942A84234DEC5C02CA114A0420`（在 `B9EDE639…` 那一版之上：**Helix 的键位只归纯文本视图**——`d` `x` `c` 这些普通态按键是编辑**字节**的方式，压在页面上就是谎话：Markdown 页早有覆盖，表格/JSON/SVG/图片/十六进制却都沿用了读者设置，于是设成 Helix 后在这几页里按 `d` 会删掉一个看不见的字符。现在 `Configure::key_mode()` 的默认值改成 `Some(Normal)`（"编辑别的配置不受得住模式键"就是默认），只有 `DefaultConfigure` 与只读文本视图回答 `None`（"听读者的"），Markdown 那条覆盖因此删掉；外壳新增 `App::active_key_mode()`，把 `frame.rs`（是否画 prompt 行）、`overlays.rs`（快捷键表）、`status_place.rs`（hx 选区起点）、`plain/body.rs`（`helix_run::publish`）四处直接比较 `settings.key_mode` 的判据统一到它上面，于是提示行、快捷键表、状态栏与键位翻译器不会各说一套；`aspect_tests` 的用例换成遍历 `CONFIGURES` 钉住"只有默认与只读回答 `None`"，`gui_csv_tests` 两条用真帧钉住"设成 Helix 时表格仍走常规键、且 `helix_run` 没被点亮"与"回到默认配置又听读者设置"）
- 上一版 release：`target/release/just-open.exe` 18,603,008 字节（2026-12-07 07:52），sha256 `B9EDE6390EA0FDDAE559038D88EFDFB51815ECE4B7A2C21EB90D50CF3E76314E`（在 18,601,472 那一版之上：**一张表只按它自己的行算高**——`map.rs` 的 `row` 原先跨整份文件连续递增，`flow_table::laid` 又把所有 cell 塞进同一组列宽/行高，于是第一张表拿到了整份文件所有表的行高之和，`docs/handoff.md` 里「目录速览」表与它下面的「硬性规则」之间空出 362.8 点，第二张表更被推到两万点以外；现在 `map.rs` 在 `Tag::Table` 处把行号列号归零，`flow_table` 按「连续的 cell」切成一张张表各自量（`Grid`/`tables`），`Plan.height: f32` 换成逐块的 `heights: Vec<f32>` + `height_of(index)`，两个消费点（`flow.rs`、`flow_draw.rs`）都改用 `height_of(index)`；`page_rhythm_tests.rs` 的表后四块各上移 31.5 点（一行表格高），并新增 `a_second_table_does_not_bury_the_page_under_the_first` 钉住这件事）
- 上一版 release：`target/release/just-open.exe` 18,601,472 字节（2026-12-06 17:27），sha256 `15e00a2466873c4c0af4dabd0a1e69c3c30b3dc78ae33d74b086962aba653122`（在 18,593,280 那一版之上：**SVG 页的列跟着图形走**——画面的顶边压在哪条有名元素上，左边就把那条元素的源码行顶到最上面，并给它一条色带；`src/configure/svg/scan.rs` 手写扫描出每个 `id` 的字节区间与起始行（只认带 `id=` 的元素，不猜），`src/configure/svg/follow.rs` 的 `Anchors` 再用 `resvg::usvg` 走一遍树，拿到每个 `id` 在文件自身坐标里的盒子，按「画面宽 / 文件自身宽」的比例铺到光栅上，取顶边最小的那个；读者自己搬走的列被尊重，判据与 Markdown/表格/JSON 一致；**顺手修掉一个大图崩溃**——300×2000 的图按面板宽光栅成 2192×14613，超过 egui 的纹理上限（8192）会 panic，现在 `rasterize` 收一个 `max_side`，「要的宽度、竖着放得下、横着放得下」三者取最小，代价是高图此时 100% 不再是一点对一像素；`src/gui/gui_svg_follow_tests.rs` 与 `svg/follow.rs`、`svg/tests` 的单测钉住这两件事；`docs/companion-column.md` 新增阶段 9）
- 上一版 release：`target/release/just-open.exe` 18,593,280 字节（2026-12-06 16:24），sha256 `98477D654AB00E97529F62E65B3A284578D2D3B8918934857BCF81F94DFE079B`（在 18,580,992 那一版之上，两件事：**JSON 页的列跟着树走**——树顶那条节点就是左列的顶行，并给它一条色带（`src/configure/json/scan.rs` 的手写扫描器把树路径映回字节：`$`、`$.a`、`$.b.c[0]`；`json/tree.rs` 把每个节点画出的 `Response` 收进 `Seen`；`json/follow.rs` 的 `follow` 每帧回答「树顶是谁、它从哪一行开始」，容器节点只染第一行，否则整棵子树会把读能看见的每一行都点亮；读者自己搬走的列被尊重，判据与 Markdown 的 `compare_follow_offset` 同一个意思）；**行尾不再把偏移量错位**——源码栏画的是 `Doc`，而 `Doc` 把 `\r\n` 改写成 `\n`，表格与 JSON 却都在扫描原始字节，于是每过一行偏移就多一个字，二十行后色带整条偏两行；现在两页都在扫描前做同样的改写（`csv/follow.rs` 的 `text_of`、`json.rs` 的 `normalise_endings`），并各加一条带 `\r\n` 夹具的单测钉住它）
- 上一版 release：`target/release/just-open.exe` 18,580,992 字节（2026-12-06 12:40），sha256 `41637B1D6F7A6E1901EB06EECBFF40127EC9DE9C39A9B16121B37B8D1650F972`（在 18,579,456 那一版之上：**表格页的源码栏跟着网格走**——表格和源码栏的行高不同（网格每行 22 点，源码每行 18 点），两边没法同步滚动，但它们共享「记录」：网格顶边压在哪条记录上，左边就把那条记录所在的源码行顶到最上面，并给它一条色带（`src/configure/csv/follow.rs` 的 `followed`：记录号 → `csv_cells::field_span` 的字节区间 → 数 `\n` 定行号，因为引号单元格可以含换行、记录号不等于行号；`CsvRender.note` 记住上一帧网格画的第一行，`followed_line` 记住列被放在哪一行，只在换行时才搬，读者自己滚左栏不会���拽回）；排序后的网格不跟（行序变了，记录号不再指向它来自的那一行）；`src/gui/gui_table_follow_tests.rs` 用真帧钉住「起始在第一行、滚一下列跟着下去且只往下、滚到底列跟到一百多行」)
- 上一版 release：`target/release/just-open.exe` 18,579,456 字节（2026-12-06 11:11），sha256 `653BFA39FDEB04CDB0143A021309377141C6B736B1022AA0AE6F0B915E006A2C`（字节数与上一版恰好相同，内容不同；在 `AF45DCBE…` 那一版之上：**伴随列的收口**——`--cmd compare on` 不再只答 on/off，而是顺手说清这一页把什么放在页边（`compare on，左边那一列是这份文件的源码` / `…说的是这个文件` / `…这一页没有伴随列`），靠新默认方法 `Configure::companion()` 与 `companion::Companion` 的三个答案；视图 → 对照 的菜单也把同一句话写进状态栏；**窄窗不再挤**——总宽不足 1200 逻辑点时源码栏收到 260（`companion::NARROW`），且列宽不足 300 点时行号整列不画（`ViewSettings.gutter` + `gutter_width(font_size, lines, shown)`），宽度全给代码；`src/app/control/op_safety_tests.rs` 与 `src/app/view/companion.rs` 的测试钉住这两个判据）
- 上一版 release：`target/release/just-open.exe` 18,579,456 字节（2026-12-06 09:28），sha256 `AF45DCBED5267B4BE341ABC32B12B85CAA2F8BDB8F1205E5971CBE0657755BC9`（在 18,180,096 那一版之上，两件事：**图片的伴随列报位深与色彩空间**——尺寸只说一个像素占多大地方，不说里面装的是什么，所以从取尺寸的同一个文件头里读这两件事（PNG 的 IHDR、GIF 的调色板宽度、BMP 的每像素位数、WebP 的 VP8X/VP8L 布局、JPEG 走到 SOF 段），新文件 `src/configure/image_depth.rs`，列里多「位深」与「色彩空间」两行，`8 位 · RGB + 透明` 这类说法只在真有 alpha 时才提透明；**图片页真能解出这几种格式**——它此前把 jpg/gif/webp/bmp/ico/tif 都算自己管，可背后 `image` 只编进了 PNG 与 BMP，于是除 PNG 外全画成红三角；现在 `Cargo.toml` 里点名这些编解码器，并把 avif 从认领的后缀里去掉（它的解码器要拉进一整棵编码器量级的依赖树，宁可当字节页打开也不画破图）；`src/gui/gui_image_facts_tests.rs` 用真帧钉住「8 位 alpha png 说 RGB + 透明」「1 位扫描图不说透明」）
- 上一版 release：`target/release/just-open.exe` 18,180,096 字节（2026-12-06 08:15），sha256 `5e8adae3a97786fd80d76985f90f61120fd438f4cc5168f1bf7661eb681f0e5d`（在 18,179,584 那一版之上：**源码栏也能带着页面走**——此前只有「页面带动源码栏」（页面上沿压到哪一行，左边把那行顶到最上面），读者自己滚左边的源码栏时页面纹丝不动、还在显示旧画面；现在 `compare_column::column` 把查看器回来的偏移与交给它的那个比对，差超过半点才算「这一动不是页面干的」并交给 `MarkdownRender::compare_pull`，下一帧开头的滚动区用它（列画在页面之后，这一帧的滚动区早就建好了）；反方向也不会互推——页面每次移动都把列精确对齐到那一行（不只换行时），并记下「我把列放在这」（`compare_follow_offset`），`follow_row` 只在列离开这个值时才认作读者的手，于是页面上沿落在两行之间不再被误读成「读者滚了列」而把页面往回推几个点；另外撤掉了「只有这一栏变了才搬」那条旧规则，两表面因此不会再各偏半行。`Navigation::offset_of_byte` 回答「这个字节画在页面哪个高度」，`Navigation::wanted` 把三处「这一帧该去哪」（新搜索、查找步进、大纲跳转）收成一件事，同一帧不会有两个答案；`src/gui/gui_compare_tests.rs` 两条集成测试钉住双向（滚左栏 → 页面跟着、且只往下不回头，滚页面 → 页面前进后落定），`navigation_tests` 加一条 `offset_of_byte` 的换算）
- 上一版 release：`target/release/just-open.exe` 18,179,584 字节（2026-12-05 14:05），sha256 `0B19AB11C24FBF69EAAE4F7F50D3D2049940476DF4099F0F07AF12F4F8FB66CD`（在 `1A80D813…` 那一版之上：**十六进制页的复制跟栏走**——拖中（hex）栏复制的就是中间那串十六进制对（`41 42`），拖右（字符）栏复制的就是右栏显示的可读字符（不可打印仍是 `.`），左（offset）灰栏不再参与选择（此前一次按下落在灰栏上会把整行 16 个字节连成一条带，看上去就是「左中右三栏一起被选中」）；`src/configure/hex_select.rs` 新增 `Column`/`column_at`/`spelled`，`gui_hex_tests` 用真帧 + 真剪贴板钉住两条（拖字符栏 → 剪贴板拿到 `A`，拖 hex 栏 → 拿到 `41`））
- 上一版 release：`target/release/just-open.exe` 18,179,072 字节（2026-12-05 12:35），sha256 `1A80D81316B775E57133ADA1225B3FF3906E4E4D282C8E421CDE69AB9D188C75`（在 `9cf341b8…` 那一版之上：**查找卡片重新变成纯浮层**——`8db071e` 曾让页面在卡片打开时在顶部让出一行给卡片坐，读者当场否掉（「搜索这个浮窗是独立的，他要谁让呢」），而且那条让位本身制造了新毛病：开/关查找时整页文字跳 38 点；现在页面一行不让、正文从第一行最顶端开始，卡片浮在右上角且可拖动，被它压住的那一行靠拖开卡片或滚走读；`gui_find_card_tests` 钉住「卡片打开前后首行落在同一像素」）
- 上一版 release：`target/release/just-open.exe` 18,179,072 字节（2026-12-05 10:12），sha256 `9cf341b8…`（在 18,174,464 那一版之上：**图片也有伴随列了**——图片没有文字层可镜像（画出来是二进制头），所以那一列说的是「这个文件是什么」：文件名、格式、像素尺寸、磁盘大小、完整路径（`compare_column::info` + `image.rs` 的 `info_rows`/`readable_size`）；顺带修好图片在列里的排版：横向行里 `ui.available_size().y` 是 0，图片区被整块裁掉（现在显式给列的真实尺寸），居中改用可见视口宽度并把 `item_spacing.x` 归零）（上一版 18,174,464 字节（2026-12-05 02:20），sha256 `2bd75d70ed30549797217eb38c7402581eb9367c58c491e8bb1d60d7192d0848`（在 18,170,880 那一版之上：**那条源码栏现在四个页面共用一份**（`src/configure/compare_column.rs`，JSON、表格、SVG 各自的 `compare_width` 记住宽度），**只读标签也看得见源码**（`renderer.rs` 给 ≤4 MiB 的文本借一个只活一帧的 `Doc`，`editable` 参数决定能不能写）；修掉表格页在 `horizontal_top` 里「标题与表头并排、表体一行不画」的真 bug（`centred::column` 现在强制 top-down 布局），CSV 的拖动上限也不再被源码栏宽度吃掉）（在 `ED4CEA1D…` 那一版之上：**左边那一栏现在真能编**——它是同一个缓冲区上的第二个文本面（`src/app/edit/pane.rs` 的 `Pane` 存它自己的滚动、折行、折叠、语法行），在这一栏里打的字就是文件里的字，右边的页面当帧就跟着变；**页面带着源码栏走**：页面上沿压到哪一行，左边就把那一行顶到最上面，并给它一条对位色带（`compare_follow_row`，只在页面真的动了时才搬，读者自己滚左边不会被拽回去）；实机验过：滚动页面 → 左侧跟随并对位高亮；在源码栏打 `XY` → 页面标题立刻变成 `XY## 第 1 节的标题`、状态栏 `未保存`）
- 上一版 release：`target/release/just-open.exe` 18,170,880 字节（2026-12-04 22:58），sha256 `ED4CEA1DD18F72F0B16AA8BA7E4C58168C9BD9594636B82D714B45E7AAD7A1C0`（在 18,160,128 那一版之上：**Markdown 的「对照」打开后，源码条坐在页面左边**，中间一条 7 点宽的分隔线可以拖、按标签记住宽度；页面自己那条大纲列在对照打开时让位；点源码条把页面光标放到那一行。源码条现在还是**只读镜像**，可编辑在下一阶段）
- 现行 release：`target/release/just-open.exe` 18,160,128 字节（2026-12-04 20:00），sha256 `fd3902b575ea4b1557c548dba335ed5463c426bef23d05cd783f6398f953109d`（在 18,162,688 那一版之上：**`Ctrl-e`/`Ctrl-y` 撤掉了**——它们不是 hx 的键，官方 keymap 里 `C-e` 只在 Prompt 段；滚动改回 hx 的视图模式 `z j` / `z k`（`Pending::View` → `Step::ScrollView` → `viewer_scroll`），`z c/t/b/m` 这四个对齐键目前被吞掉不做；**`<n>G` 恢复了**——`G` 是 hx 的 `goto_line`，带计数才动、裸按什么都不做，`ge` 仍是末行）
- 上一版 release：`target/release/just-open.exe` 18,162,688 字节（2026-12-04 19:10），sha256 `A28ECC00E93B6E404CD90662CF880F3349F125608F46B730EA0DBAF7BCC382AA`（在 18,159,104 那一版之上：hx 的 `Ctrl-e` / `Ctrl-y` 现在真滚一行而不动光标（请求按行发给画正文的那一帧，那里才知道行高，`src/app/view/viewer_scroll.rs`），`g.` 也补上了——翻译器记住上次改动的起点（`Helix::last_change`），前缀挂着时 `.` 不再抢着当成「重复上次插入」，所以 `g.` 真的回到改动处；为了让四个文件留在 350 行预算内，`Pending` 搬进 `helix_pending.rs`、和弦的执行搬进 `helix_run_chords.rs`、两条新测试搬进 `gui_chord_tests.rs`）
- 现行 release：`target/release/just-open.exe` 18,159,104 字节（2026-12-04 17:53），sha256 `2c2cba958ebc4710faaaccbff43b1a5a704905451a84f7386db9da0de769b5b2`（在 18,157,056 那一版之上：helix 模式的 Ctrl 行整行归 hx，`C-z` 不再撤销、`C-w` 不再关标签、`C-o` 不再开文件，保存只剩 `:w`；`G` 不再跳末行（hx 里它是 Debug），末行是 `ge` 且落在最后一行有字的行首；`f/F/t/T` 不再受行尾限制；Space 与 `g` 两张卡按 hx 的行重排，卡片里不再有保存行；点鼠标时视觉光标的那个旧选区也跟着走（此前只动缓冲区的 caret，画面不动））
- 上一版 release：`target/release/just-open.exe` 18,157,056 字节（2026-12-04 15:45），sha256 `6390baa2d946ea897fdc0e1b540102d7aac3d2297ed63582082d4db6fe59049f`（把十六进制页的选区收回到字节：选中的那一栏才有色带，`C-c` 复制成对的十六进制）
- 现行 release：`target/release/just-open.exe` 18,153,984 字节（2026-12-04 14:22），sha256 `45F644E83BB7261AE8C54ABE6699DE388FB7C0AD8B6DA7BD2AAAF0E2251715A4`（在 18,151,936 那一版之上：插入符的节拍搬进 `src/app/view/caret_blink.rs` 一处，普通配置、Helix、表格、十六进制、图片等所有正文都按同一个 0.53 秒亮/暗节拍闪烁（此前只有 Markdown 页在闪，其余配置的插入符一直亮着，读者分不清哪根是插入符、哪根是竖线）；Markdown 页 `page/hit.rs` 的 `blink` 改为转调这同一份实现，两处常量不会再各自漂移；窗口失焦时插入符常亮且不再请求帧。上一版 18,151,936 字节（2026-12-04 13:16），sha256 `d285f53d44e033c87469c0e9a17958fcf8d7bafd92f72fd841b3c7f99d2c500c`（在 18,151,424 那一版之上：`rule.<扩展名>.<参数>`、`config_for.<扩展名>`、`syntax.<扩展名>` 不再接受带句点的扩展名——`rule.tar.gz.size` 曾能写进文件、读得回来、却永远匹配不到任何文件（标签的扩展名只取最后一段，`x.tar.gz` 是 `gz`）；现在当场拒绝并给出正确写法 `rule.gz.size`，界面与文档统一把「后缀」改称「扩展名」）；上一版 18,151,424 字节（2026-12-04 12:07），sha256 `a7fba212f4c404cd74fcc4a882c62826eb38395cc82662da383167a83eb92f70`（在 18,149,888 那一版之上：`settings set` 现在分得清「没有这个设置」与「这个值不能用」（前者是键，后者是值，后者还附范围），`font_file` 指向不存在的文件直接拒绝，`font_size` 在某配置自带字号时如实说明界面仍按哪个字号画；`本项目.md` 删掉从未实现的「外部程序接管」承诺，`docs/user-test-report.md` 末尾加「附录 E」把 65 条编号与最初规划逐条交代）；上一版 18,149,888 字节（2026-12-04 05:37），sha256 `2e0e451efc7414b83846f0646388bab9615e9dec5cd1e5664096d4975bef4ba2`（在 18,149,888 / `f1692880…` 那一版之上：排版面板的字号 `−`/`+` 换成和主题弹窗同一枚自绘步进器（24×22 目标、悬停色块、到头变灰、两侧不随数字位移），亮度补了 `−20–20` 刻度；另在 `docs/user-test-report.md` 末尾加了「附录 D」逐条复核表，把 §A/§B 的二十四条分「已修/已缓解/仍开着」写清并给出提交号）；上一版 18,149,888 字节（2026-12-04 05:00），sha256 `f1692880f31936352559136a0886190a235e931f7e473a87301585fb0a04717a`（在 18,142,720 那一版之上：控制通道不再说谎——`status` 变成制表符字段行并补 `磁盘 N B`，参数错改为「该怎么写」而不是「不认识这条命令」，`goto` 夹进真实行数并说明停在哪，`view` 对没有文本的标签报错而不再重复上一帧，空态改中文，`places.txt` 一个文件只留一种写法，`settings` 注明哪些值来自预设；MCP 侧补上 `settings_get`/`outline_on`/`outline_off`，可选参数不再被要求必填，退出码只看答复是不是 `error:`）；上一版 18,142,720 字节（2026-12-04 03:43），sha256 `18d615ff2b77ff3f207ffa918a4c16f1f7f1231c7c97f22f8032be21c7b9f7f2`（在 18,141,696 那一版之上：菜单里的开关只用一种写法——左边一枚勾，不再有「关闭自动换行」这种会变字，也不再有一列「开/关」；配置弹窗的「跟随文件类型」常驻并带勾，参数区抬头改成「只作用于「Markdown」」，底下多一个「排版…（全部文件类型）」的门；顺带修掉点「跟随文件类型」毫无反应的真 bug——标签自己的 `edit_config` 压过后缀映射，现在会把两者都清掉再重新解析）；上一版 18,141,696 字节（2026-12-04 02:54），sha256 `cdd0732dad2b6c51dd356cb12258a2325d7739ac2ba542be18f42dce4f2aec32`（在 18,122,752 那一版之上：侧栏搜索现在能跨文件替换——搜索框下方多一行替换框，「全部替换」先出计划卡片（几个文件、几处、逐文件计数，并写明写入不能整体撤销、有未保存改动的文件已跳过），确认后才写，且每个文件保持原编码；顺带修好 GBK 文件搜不到（`folder_search::visit` 原用 `str::from_utf8` 失败即 `return`）与 `Matcher::ranges` 在小写字形上切错偏移）；上一版 18,122,752 字节（2026-12-04 01:31），sha256 `08B08233AE635FCE60F79E6BA65B5950A98192E396231D7D785E72B34A1FE920`（在 18,103,808 那一版之上：普通键位也有了多光标——`Ctrl+D` 逐个选同词、`Ctrl+点击` 加一个光标，打字/Enter/Backspace/Delete 同时落在每个光标上，`Esc` 或普通点击收回一个；实现是新文件 `src/configure/plain/keys/multi.rs`，绘制复用 hx 那一份）；上一版 18,103,808 字节（2026-12-04 00:24），sha256 `66B954CF37A5020F32535F25B7F970AF48E7629BCECA5DB3F5338F338B29DFBF`（在 18,110,464 那一版之上：`--setup` 不再开第二个窗口，它和「文件 → 打开设置文件…」都只是把 `settings.conf` 交给编辑器打开，保存即 `reload_settings()` 立刻生效；同时修掉「外部改动」警告清不掉、第二次保存永远来不了的死锁）；上一版 18,110,464 字节（2026-12-03 23:13），sha256 `e8343e757d7226f2260315bf77344074e9400bdccf5646d4407fabdf991bffb3`（在 18,104,832 那一版之上：`--setup` 安装器窗口换成主窗口的语言——同一枚 J 标记、同一张纸、预设放在卡片里、主按钮用强调色、Enter/Esc 可用）；上一版 18,104,832 字节（2026-12-03 22:38），sha256 `3688abdbef733077825fa5e59cea30003ddfbe2035b9bb701f261304f6caf997`（在 18,101,760 那一版之上：关窗口的卡片列全每个标签与它的目录、写明关闭的代价，批量保存失败会报出文件名并留住窗口，没读进来的标签不再被写成空文件）；上一版 18,101,760 字节（2026-12-03 21:56），sha256 `e9ccd6ca37f97b6f7596549cdcf68ecc9890bd9492113a8a8a483835473131f9`（在 18,101,248 那一版之上：工具栏多了查找与自动折行，状态栏的长消息不再挤掉行/列）；上一版 18,101,248 字节（2026-12-03 21:20）sha256 `4AF63188E9AAD3AD83A30DB581F709F6DB1C014D9FEAC036D68B3D55668EF76C`（消息历史把等级写成字、整条可复制、卡片按窗口取高并真能滚，大纲长行悬停可读全）；上一版 18,065,920 字节（2026-12-03 20:14）sha256 `317779E33097EF77EBDBC7FE947C679084FB9B90D584F83DC54F8EF4B5889A38`（窗口关闭键与标签关闭键不再同形同色）；上一版 18,064,896 字节（2026-12-03 19:24）sha256 `8FD7D7752C692B85F511DBBDB7E21BDE0FA397AC0FA2DE62533B7C49116402565`（SVG 有了缩放条并按自身尺寸居中、图片状态栏报像素尺寸、暗色对比与行号竖线、表格自称表格）；上一版 18,064,384 字节（2026-12-03 19:01）sha256 `818E57A12DD11EF23D4A2EC7AA49FFDC2D8027F798B8EC6CE2022FE599B0506A`（同一批的第一次构建，缺 B31）；上一版 18,057,216 字节（2026-12-03 17:36）sha256 `1F0462ED84E34225B35709E9DDA40AA24C371CC3F6185C38D8873942CECF1206`（表格行号与更清楚的选中格、快速打开卡片的位置与父目录长度）；上一版 18,049,024 字节（2026-12-03 16:22）sha256 `DD0D737251570211020B9388A211839FB1A78D664E0B3043D139B457DE06AEE9`（Markdown 方言第一档）；再上一版 18,048,000 字节（2026-12-03 15:45）sha256 `1CE2C3A72942D0CF239A109C0B6D0FC2D6DDF096E2404F2023896C99DC15DC69`（表格单元格就地编辑、表格/十六进制/图片居中并留白）。

### 大纲是一栏，不是一张卡片（`e329ade`）

大纲曾经是浮在正文上的 `egui::Area`（`Order::Middle`）：它的边拖不动，被它盖住的字也还在——只是看不见；同一次点击还会既跳大纲行又移动页面光标。

现在它是右侧一栏：`frame.rs` 先把宽度从 `body` 里扣掉（`outline_width`，160..520，且不超过正文 60%），再画正文，最后才画这一栏——**后注册的控件赢得命中测试**，所以行点击不会再被下面的页面吃掉；分隔线左右 5 点是可以拖的把手（拖动改 `outline_width`）。宽度一变，`Page::fit(width)` 发现和上次排版用的宽度不同就重新投影，正文按剩下的宽度重排。

顺带修好两件事：① `outline_panel::panel` 那张卡上原本有一层 «挡住落到页面» 的 `ui.interact`，它注册在行之前，把每一行的点击全吞了——大纲行点击从来没生效过，现在删掉了（页面不再压在栏底下，不需要挡）；② `undo_in_model` 在撤销真的推动缓冲后调 `render.refreshed()`：撤销不是打字，不该等「刷新」，读者看到的应当是他已经见过的渲染态。

`outline_rect` / `View.blocked` / `Page.blocked` 这套「浮层遮住页面」的补丁随分栏一起删掉了——页面和栏不再重叠，就不需要躲。

### 斜体面（`c5d5c2a`）

`src/app/ui/fonts.rs` 的 emphasis 表里斜体路径写成了 `C:/Windows/Fonts/segoeuiit.ttf`——多了一个
`t`，磁盘上只有 `segoeuii.ttf`，所以 italic 面从未加载成功，`italic` 家族的链退化成
`cjk-bold → cjk → …`，于是"斜体"用粗体 CJK 面画出来，读者看到的就是粗体。

修法：路径改成 `segoeuii.ttf`；`emphasis` 由 `Vec<(&str, bool)>` 变成 `Vec<(&str, bool, bool)>`，
第三位说"这条链要不要 `cjk-bold`"——`bold`/`bolditalic` 要，`italic` 不要（正立读作强调，粗体读作粗体）。
`map::Style` 补 `BoldItalic`，`style_of` 由"取最内层一个方向"改成"栈里同时有 Bold 与 Italic →
`BoldItalic`"，`face_of` 相应多一条分支。

中文没有斜体字面（`msyh` 只有正体），所以中文的「斜体」由页面自己斜切：
`src/configure/markdown/skew.rs` 把这条 run 的 galley 顶点按 `(baseline - y) * tan(12°)` 平移成
一个 `epaint::Mesh` 再画，两条绘制路径（排版那一趟、把旧 galley 放回旧矩形的重绘）都要走它。
粗斜体是粗面加同样的斜切；拉丁字面有自己的真斜体，只在**没有斜体字面**的 run 上斜切。
矩形、光标、选区都不斜——斜的只有画出来的字形。

链接的命中范围后来也收紧过（`link_under`，见下「页面回答的几处命中」）；`page_link_tests.rs` 四条断言
（命中/两侧不算/隔几行不算/最后一像素仍算）。

工具栏：`chip` 的按钮是 `frame(false)`，egui 不再替它猜光标，所以显式
`.on_hover_cursor(PointingHand)`。

### 悬停时显示什么（`e06f06a`）

指针图标原来是在 `page_input` 里就地决定的，没法测，也没法读。现在它是一个函数
`cursor_at(drawn, shown, point) -> egui::CursorIcon`：任务框、图片、链接给出 `PointingHand`，
正文给出 `Text`，其它地方是箭头。`page_cursor_tests.rs` 四条测试钉住这四种情况，
`page_input` 只负责 `ui.ctx().set_cursor_icon(cursor_at(..))`。

### 标记与文本对齐、框先于光标（`a35f321`、`346bde3`）

有序项的 `1.` 与无序项的圆点、任务项的环，三者左缘齐平，文本同列：`flow::gutter` 给出标记列宽度，
`flow_draw` 用同一个起点画标记（`flow_marker` 的圆心是 `rect.left() + radius`），run 的矩形也用这个方框。

点任务环的任意位置都切换：`page_input` 先回答 `task_at`（`task_at` 把标记框左右各放宽 14 点、上下 5 点），
再考虑光标；之前它嵌在 `caret::near` 之后，而环比字形高，指针落在环上时 `near` 返回 None，于是永远走不到。

光标重新闪烁（`(time / 0.53).fract() < 0.5`，`typing_here` 时 `request_repaint_after(60ms)`），
选择的色带上下各多出 1 点并带 2 点圆角。

空行会把列表变成松散列表，解析器此时把每一项的文字包进自己的段落；`map.rs` 原来会剪掉那个空的
`Item` 块，标记随之消失。现在段落开块时若上一个块是空 `Item`，就让 `Item` 收下这些 run，标记与列位都还在
（`a_loose_item_keeps_its_marker_on_its_own_text` 钉住）。

### 打字写下的字节就是字面（`5984678`）

读者打下 `**a**` 时，这四个字节必须是四个字符。「刷新」才让它们变成粗体——这一条现在由
`literal_span` 保证：与这次编辑相交的 run **全部丢掉**，换成一条 `text = source[lit ∩ block]`、
`Style::Plain`、`url: None` 的 run。之前只是"在边界切开"，于是解析器已经解析出的 Bold run 仍留在
`lit` 里面，一打完就看见粗体。

同一个提交里删掉了 `MarkdownRender` 自己画的那一份 Contents 列（`configure/markdown_outline_panel.rs`
整份、`MarkdownRender.outline_width`、`mod.rs` 里推导 `column`/`pad` 的那段分支），以及只为它服务的
`Navigation::chapter`、`markdown_outline::chapter_index`、`Heading.level/text`：开着「目录」时界面上
曾有**两份大纲**，正文被挤窄、滚动与点击都乱。现在只有 shell 的「符号大纲」一栏。

页面还加了自己的左右留白（`MARGIN = 28`），字号列宽不再由「有没有滚动条」决定
（`Page::fit(column)` 用的是页面自己选定的列宽，不是 `ui.available_width()`）。

滚动（`0e84426`）：页面滚不动不是滚动视图没动，而是**页面画在了旧位置**——重绘那一帧
（`wants_layout() == false`）会把上一份投影的矩形原样重画，`ScrollArea` 的 offset 涨到 320 点，
屏幕却一直是第一屏。`Page::moved_to(origin)` 现在记住上一帧的绘图原点，原点动了就 `refresh()`，
于是滚动等于一次重投影。测试 `a_scrolled_page_lays_itself_out_again` 钉住这条。

### 字面化的是这一次的字节，不是整块（`575d396`）

只有**这一次编辑写下的字节**按字面画，周围已有的标记保持排版时的样子。`Page` 存
`lit: Option<Range<usize>>`：`typed(span)` 在 `lit.end == span.start` 时把新 span 并进同一段
（连着打字不留一串单字符字面），`refresh()` 清空；`overlays::run_command` 从
`Command::Edit { span, text }` 折出 `span.start .. span.start + text.len()` 交给 `render.typed`。

投影时 `src/configure/markdown/literal.rs::literal_span(blocks, source, lit)` 只切开与 `lit` 相交、
且不是任务/代码块的 run：`run.text == source[run.source]`（散文、代码）时按 `lit` 切成 head/lit/tail
三段，中间段 `Style::Plain`、`url: None`；解析器改写过的 run（例如链接文字）整条回退成它的源码，
保证刚写的字看得见。切点落在字符中间（`source.get` 取不出来）时这一条 run 整条保留——否则布局会
拿到空串，占去一行的高度却一个字也不画（`81c5a92`）。

「刷新」（`Command::Refresh`）只有一个意思：把新写的标记解析成排版。改结构的命令
（`Format`/`Task`/表格增删与对齐/`Save`）也当场重投影；其余帧是纯重绘，`flow_draw::paint` 把上一次
投影的 `Galley` 放回原矩形（`flow_picture::cached`、`flow_task`/`flow_marker` 重画笔与圆点）。
页面不再有「过期」这个状态，`Page::stale` 与「未刷新」牌子都已删除，`page_frame` 只剩
`allocate_exact_size`。

已知限制：在列表项末按 Enter，源里多了 `- ` 这一行，但页面对它没有 run 可画（`- ` 没有内容），
光标会停在下一项的行首；开始打第一个字，它立刻出现在正确的位置上。

一帧两件事（`4f59143`）：命令是在这一帧画完之后才跑的，所以投影发起的「下一帧再画」必须由 shell
兑现——`Render::wants_repaint` 返回真时 `src/app/view/render/renderer.rs` 调
`ui.ctx().request_repaint()`；否则窗口空闲，页面停在按键之前的画面。

### 页面自己回答的那几个键

- **Enter 续列表**（`4f59143`）：`page_keys::continuation` 看光标前那行的标记——`- ` / `* ` / `+ ` 原样续，
  `1. ` 递增，`- [x] ` 续成 `- [ ] `，缩进保留；行里只有标记时回车删掉它、结束列表。整件事是一次
  `Command::Edit`，一次撤销。
- **空列表项要自己合成一个块**（`4f59143`）：pulldown-cmark 丢掉空 bullet，`- ` 这样一行在块表里根本不存在；
  `page_keys::literal_block(&mut Vec<Block>, source, caret)` 在「没有块包含光标」时按光标所在行合成一个
  `Kind::Paragraph` 并插进按 `source.start` 排好序的位置。
- **Tab 缩进**（`0f2a6d2`）：`page_indent::indentation` 把光标所在行加/减两个空格，再用一个
  `Command::Caret` 把光标放回去。关键是**谁先拿到这个键**：`src/app/ui/tab_keys.rs` 的 `Mode::View` 分支
  会把 Tab 从 `input.events` 里删掉，而 Markdown 页的 aspect 是渲染型 → `mode = View`，于是页面根本收不到
  （日志 `keys: 0 events`）。修法是 `Mode::View if edits => {}`：可编辑的渲染型表面把 Tab 留下来，
  纯文本页仍走 `reindent`（4 空格）。
- **图片的说明与地址**（`ab1402f`）：块级图片在页面里是一条 run，`text` 是整个 `![说明](地址)`、
  `source` 是它占的字节——改图片就是换掉这一段。双击（`page::picture_ask` 只认 `galley.is_none()` 的 run）
  弹出 `picture.rs` 的卡片，说明由 `shown[span]` 里 `strip_prefix("![")` + `split_once("](")` 取
  （不能拿 `run.text`，那是整段），提交 → `host.format_picture` → `edit_span` 一次替换、一次撤销；
  卡片写的是文档不是命令，所以它自己 `set_refresh` + `request_repaint`。
- **表格单元格与渲染态替换**走的是同一条路，不需要新浮层：光标落在格子里那个字节上，打字就是替换那段
  区间（`| ab | cd |` 里点 ab 后打 X → `| abX | cd |`，表格仍是表格）；拖选再打字就是替换选中的字节。

### 页面回答的几处命中

- **点链接**（`c5d5c2a` 之后的形态）：`page::link_under(drawn, point)` 只认
  `run.url.is_some() && run.rect.expand2(vec2(1.0, 1.0)).contains(point)`——`run.rect` 是字形的紧框，
  指针高一点低一点就落到段落上，而 `caret::near` 有「取最近矩形」的兜底，早先它让链接上下几行同列都算链接。
  命中就 `ctx.open_url` 并 `return`，不移动光标。去向由 `src/app/view/links.rs::classify` 定：
  `http(s)`/`mailto` → 系统浏览器（Windows `explorer.exe`），`file:` → 本程序开一个标签，其余忽略。
- **空行隔开的任务项**（`0d180b2`）：一行空行把列表切成两个，pulldown-cmark 报第二项时不再报列表，
  而页面是从 `block.list.marker` 决定画不画方框的，于是字还在、框没了。`flow::marker` 在没有列表但
  `block.task` 有时按勾选状态给出 `☐ `/`☑ `（`a_task_item_keeps_its_box_across_a_blank_line` 钉住两种状态）。

### Markdown 编辑：页面和缓冲共用一个光标（`12c217a`）

- 症状（用户报的）：点击光标常常不生效、光标乱动、编辑完视觉光标跳回块首，并且「视觉光标与实际光标」是两个。
- 根因：页面自己养了一份光标。`src/configure/markdown/page.rs` 曾有 `caret: select::Selection`，而真正的光标在 `crate::app::doc::Doc`（`state.edit.editor`），状态栏、撤销、保存、其它配置全读后者。于是点击要先让隐藏 `TextEdit` 拿到焦点才「生效」（焦点下一帧才到 → 常常不生效）、`Page::new()` 从 0 开始、`refresh()` 把选区塌成 head。
- 修法：页面只**请求**移动，不自己存。
  - `src/configure/command.rs` 增 `Caret { at: usize, extend: bool }` 与 `Select { span: Range<usize> }`；
  - `src/configure/mod.rs` 的 `View` 增 `pub caret: usize` / `pub selection: Option<(usize, usize)>`，由 `src/app/view/render/renderer.rs` 在拆分借用前从 `state.edit.editor` 读出填进去；
  - `src/app/ui/overlays.rs` 的 `run_command` 分派到新文件 `src/app/ui/overlays_caret.rs` 的 `App::move_caret(at, extend)` / `App::select_span(span)`（拆文件是因为 `overlays.rs` 涨到 357 行触了 350 预算）；
  - `src/configure/markdown/side.rs::edit_span` 在 `replace_range` 之后 `doc.move_caret(span.start + text.len(), false)`——这一句修掉「编辑完光标跳回块首」；
  - `page.rs` 删掉 `caret`/`asked` 字段与 `stale`/`marker`/`settle`/`refresh`/`focused`，`frame(...)` 多收 `caret`/`selection`，所有手势（单击、拖拽、双击、三击、Shift、方向键、Home/End、Ctrl+A）都变成一条命令。
- 另一个必须一起改的地方：`frame` 现在**每帧都与文件同步重投影**。旧设计「打字时不重投影」会让新字节落不进旧矩形，于是光标被画回行首；代价是每次按键重排一遍页面（记事本也这样）。
- 新增测试：`gui_markdown_page_tests.rs` 的 `an_edit_leaves_the_caret_after_what_it_wrote`、`a_caret_command_moves_the_buffer_caret`。
- 光标是**常驻**的（`acb8be9`）：早先它按 0.53 秒闪，而且只在隐藏 `TextEdit` 拿着焦点时才画，于是点一下别处就消失、眨眼的那半秒也像消失。现在页面每帧都画（`caret::paint(..., true)`），不再有 `BLINK`/`blinked`/`caret_is_lit`，也不再为闪烁请求重绘。
- 用 Windows computer-use 插件做过实机验收（本机唯一可靠的键盘注入方式，见下）：单击落光标 → 打字（含中文剪贴板粘贴）→ 退格 → Shift+→ 扩选（色带在字下、光标在右缘）→ Ctrl+A 全选 → Ctrl+Z 撤销，状态栏 `3:11`/`3:13`/`3:15` 与页面一致。
- 页面自己收键（`f86f28f`）：早先键盘只在隐藏 `TextEdit` 拿着焦点时才进页面，而点击落在页面（不是 widget）上时 egui 会把焦点丢掉，于是「点一下、光标出来了、按字没反应」，只有先选中一段才像能编辑。现在 `Page` 有一个 `active` 闸门（打开即为真，点在页面外即假，别的控件拿到焦点也暂停），`page.rs::keystrokes` 直接从 `input.events` 里取 `Event::Text`/`Paste`/`Enter`/`Backspace`/`Delete`，每个都变成一次 `Command::Edit`；隐藏的 `TextEdit` 只留给 IME。**顺序很重要**：这些事件必须在 `typing.frame(ui)` **之前**取走，否则 `TextEdit` 与页面各插一次（实测出现过 `kxykk` 这种重复）。
- 回归测试：`page_tests.rs` 的 `a_press_then_a_key_types_where_the_press_landed`（按下 → 取到 `Command::Caret` → 按键 → `Edit` 的 span 就是那个光标）与 `a_keystroke_lands_in_the_file_once`。
- 键盘归属不再看「上次按在哪里」（`dbfff19`）：那个闸门让「点在页边空白」变成页面失聪，只有再点一次正文才恢复。现在只要没有别的控件拿走键盘，页面就收键；每帧还给隐藏输入框续焦点，只为 IME 有东西可组合。
- 页面收键的排错口子：凡是有按键进了事件流而页面没拿（读者会说「按了没反应」），就往 `%TEMP%\just-open-edit.log` 写一行 `frame:` 记录（`elsewhere`、焦点 id、`typing_here`、事件数、光标）。设 `JUST_OPEN_EDIT_LOG=1` 可记每帧。
- 一帧里可以有好几个键（实测 `keys=2`），早先只答第一个、其余随帧丢弃，所以「打快了掉字母」。`page_keys::keystrokes` 现在返回 `Vec<Command>`，按到达顺序逐个算 span（插入后光标顺延、删除后回到 span 起点），第一个 op 吃掉选区。
- 输入法：`egui-winit` 把组字送成 `Event::Ime(Preedit {..})`、上屏送成 `Event::Ime(Commit(text))`（不会再发 `Text`）。页面前先把 `Preedit` 丢掉、只收 `Commit`；若让底下那个 `TextEdit` 收着 Preedit，它每帧会把半成品交回来，中文就会变成「ccece'sce'sh…测试」。
- 卡顿的一个真原因（`2896c7f`）：页面每帧都向隐藏输入框**重新请求焦点**，这会让 egui 把窗口当脏的，于是空闲时也在满速重画。改成只在丢掉焦点时才请求，五秒空闲 CPU 从 156 ms 降到 31–47 ms（200% 缩放、3000×1964 物理像素的窗口）。页面一次绘制 3 ms 量级（`JUST_OPEN_TIMING=1` 会打印 `[markdown] draw=`），所以按键手感若仍发涩，下一次应从「每次按键重排整页」入手，而不是渲染后端。（这一条已在 `0742580` 那版做完：解析按文本摘要缓存、装饰按块索引、滚动只搬矩形，见第六节现行 release；那次报告也搬进 `page_frame::slow`，8 ms 以上的帧才打。）
- 环境坑（下次别再花时间）：本机的 `powershell -NoProfile -Command` 每次都是新进程，它自己的控制台会抢前台，所以 `SetForegroundWindow` 与 `keybd_event` 必须在**同一个** powershell 里连着做；`--cmd keys` 的注入要等窗口真的出帧。**可靠的做法是 Windows computer-use 插件**（`windows_computer_use_click` + `windows_computer_use_type_text` + `windows_computer_use_keypress`，按 `nativeWindowHandle` 定位窗口），它点得进去、也打得进去。
- 一个偶发：`gui_caret_tests::every_caret_sits_on_the_glyph_it_covers` 在全量并行跑时偶有一次失败，单跑与连续两次全量都通过；下次若再现，先查字体/主题的并行初始化，而不是断言本身。
- 复制与剪切（`79df3d8`）：egui 把 Ctrl+C / Ctrl+X 合成 `Event::Copy` / `Event::Cut`（**不是** `Key::C` 按下），而隐藏 `TextEdit` 会用它们复制自己那份空文本。所以 `page.rs` 在 `typing.frame(ui)` **之前**从 `input.events` 里取走这两个事件：复制把选中字节交给 `ui.ctx().copy_text(...)`，剪切再推一条 `Command::Edit { span, text: "" }`（一次替换 = 一次撤销）。粘贴不用自己写：`Event::Paste` 仍由隐藏 `TextEdit` 变成 `Action::Insert`，同样替换整个选区。

### 字号：页面用的是配置里的字号（`25be408`）

- 用户的判断是「这个大小绝对是偏大的」，并让去看 Helix 模式改造期间的提交。查下来确实是回归：`src/configure/markdown/mod.rs` 把配置参数 `size`（`src/configure/typography.rs:11`，默认 13，实际值来自 `src/app/view/render.rs:244` 的 `active_value("size")`）设进了 egui 的 `TextStyle::Body`，可 `flow::Shape::of` 自己**硬编码**了 16 / 30 / 24 / 20，与配置无关——正文比配置大 23%，标题大 30%。
- 旧页面的配方（`git show 767ce23:src/configure/markdown.rs`，配 `vendor/egui_commonmark_backend/src/misc.rs:176-199` 的 PATCH）：`Body` = 配置字号，标题用 Body 的 **1.75 / 1.40 / 1.20 / 1.00 / 0.875 / 0.85** 倍（注释说倍数量自 Zed 的预览与 macOS Quick Look）。配置 13 时旧页面是正文 13、H1 22.75、H2 18.2、H3 15.6。
- 现在 `Shape::of(block, body)` 只认 `body`：正文 = body，标题按上面六个倍数，Code/Item/默认都用 body；`flow::drawn(.., body)`、`flow::Sheet.body`、`page::Page::frame(.., body)`、`flow_table::{pad, gap, row_height}` 全部按 body 缩放（`pad = body*0.75`、`gap = body*0.625`、`row_height = body*1.5 + 12`），`mod.rs` 里 `unwrap_or(14.0)` 也改成与参数默认一致的 13.0。
- 表格后补了块间距（`y += body * 0.9`，`flow.rs` 与 `flow_draw.rs` 两处同改）：行高缩到 31.5 以后，表格最后一条横线会贴住下面的待办列表，读成列表的下划线。
- 实测（逻辑点，相对页面顶）：基线 H1 32..56、段落 84.8、H2 140.8、列表 188、引用 296、代码 348.8；现在 35、90、142.5、184、298.5、342.5，逐块差 ≤5 点。基线截图是 125% 缩放下抓的（同一套逻辑尺寸下标签栏 40、工具栏 36，与现在完全一致），所以**外壳没变，变的只有页面字号**。
- 两个新测试：`the_page_takes_its_sizes_from_the_configuration`、`a_table_cell_grows_with_the_text_it_holds`。

### 列表点（`37b574e`）

- 列表项目符号原先当文字画（`marker` 的 `• ` / `◦ `），字体回退的小点又小又淡；基线是页面自己画的圆点，顶层实心、嵌套空心。
- 新增 `src/configure/markdown/flow_marker.rs`：`shapes(rect, nested, palette)` 出 `Shape::circle_filled(centre, radius, palette.text)` 或 `circle_stroke(centre, radius*1.25, Stroke::new(1.1, palette.text))`，`radius = (rect.height()*0.19).max(2.0)`；`flow_draw::laid` 的 marker 分支按 `flow::marker(block)` 是 `"• "` / `"◦ "` 分别走实心/空心，数字编号仍画文字。
- 3 个测试：实心点用文字色且半径是行高的五分之一、嵌套是空心环、点随行高变大。

### 仍未对齐 / 下一步

- H2→列表的 5 点差距（见上）。
- `src/configure/markdown/mod.rs:37` 的 `MEASURE = 780.0`：**用户已裁决保持 780 居中**，不要再改。
- 页面文字颜色：基线接近黑、现在整页是主题的青（`src/theme/theme.rs:262` 的 `visuals.override_text_color = Some(p.text)`）。**用户已说颜色不重要、现在这颜色没问题**，不必动。
- ~~全部对齐后再按第五节「推荐顺序」第 4 条删 vendor 剩余整页辅助~~ **已做（`5e9243f` + `075fd87`）**：页面自己回答查找与大纲（`markdown/find.rs`、`markdown/navigation.rs`），`vendor/egui_commonmark{,_backend}`、`[patch.crates-io]`、`markdown_geometry.rs`、`markdown_layout_tests.rs` 全部删除。
- ~~剩下的收尾：观感基线测试、图片按源区间与真正贴图~~ **已做（`497504b` / `7378dc2` / `09eead9`，见下节）**。

### 2026-12-02 收尾的四件事（`d9cb613`、`7b7f9b8`、`f258bff`、`52a5d31`、`d1a356b`）

- **代码紧贴语言行**（`d9cb613`）：语言行量字号原来用 `Body - 1.0`（13→12），旧 vendor 页面用的是
  `TextStyle::Small`（13×0.85=11.05）；`flow_draw.rs` 的 Code 分支还多加了 8 点空气，旧页面没有。
  现在字号统一走 `flow_code::label_size(style)`，8 点去掉，`the_code_starts_where_the_language_row_ends`
  钉住「代码顶边 = 语言行底边 ±1 点」。
- **拖选走到边缘就翻页**（`7b7f9b8`）：`page_follow::{dragged, walk, remember, keep_walking}`。
  `dragged(pointer, clip)` 只在指针越过 `clip` 上下各 24 点的内边时给值，越远越快，最快每帧 24 点；
  `page_input` 在页面矩形判断**之前**调用 `keep_walking`（拖到窗口外时指针不在任何行上，正是页面
  必须动的时刻），`mod.rs` 在 ScrollArea 闭包第一行 `walk(ui)` 把请求花掉。5 条单测；实机把指针拖到
  窗口底边并按住，页面从第 1 段一路走到第 60 段，选区连续。
- **表格对齐按钮**（`f258bff`）：`table::is_align` 原来要求至少 3 个短横线，GFM 是 `:?-+:?`（1 个即可），
  于是手写 `| :-- | :-: | --: |` 整张表被判「不是表格」，`table_at` 返回 `None`，`align`/`row`/`column`
  全部静默失败。改成非空且全是 `-` 即可。「▦」菜单与「≡ → 表格」子菜单都补了左/中/右三个按钮
  （`Format::TableAlign` 之前只有命令、没有任何界面入口）。
- **浮层拥有指针**（`f258bff` 同批）：`page_input::point_and_select` 开头加
  `if ui.ctx().layer_id_at(point).is_some_and(|layer| layer != ui.layer_id()) { return; }`——
  菜单打开时点菜单项，页面若仍按那一下移动光标，读者点的是菜单、落下的却是光标。
- **删到刚打的字就把字面窗关掉**（`52a5d31`）：`Page::typed_window` 的删除分支原来让窗口随删除收缩，
  于是逐字打出 `**a**` 再退格，页面继续把 `**a*` 当字面画，看起来像「删了 b 却出现 `**ac**`」。
  现在删除落在窗口内部一律返回 `None`（关窗、重新按标记渲染），落在窗口之前整窗左移，之后不动。
- **语言条跟文档走**（`52a5d31`）：`flow_code_row` 加 `seen_id`，文档里的 info 串变了就把字段 buffer
  拉回 `current`。此前焦点在字段里按 Ctrl+Z，文件回到 `rust`、字段仍显示 `js`，失焦时又把 `js` 写回去。
- **空列表项留住标记**（`d1a356b`）：`map::blocks` 的 retain 原来把 `runs` 为空的块（`Rule` 除外）全删，
  而 pulldown-cmark 对 `- [ ] ` 这种空项**根本不产生 `Item`**（只给一个文本是 `-[ ]` 的 `Paragraph`）。
  现在空的 `Kind::Item` 保留（marker 由 `list::metadata` 照常写，`flow_draw` 的 `runs.is_empty()` 分支
  画圆环），空项的可点 run 也从整行改成 `content..content`（标记之后），否则光标落在行首、在那里打字
  会把 `- [ ] ` 变成文本前缀。空项上按 Backspace 现在**整个标记一起删**（`prefix::degrade` 的
  `rest.trim().is_empty()` 分支），不再是 `\- [ ]`。

### 图片与观感基线（`497504b`、`7378dc2`、`09eead9`）

- 行内图片：`![pic](src)` 出现在句子里时不再由 alt 文字顶替，`flow_picture::inline` 在行内给它自己的位置
  （`room = (block_width - list_indent - indent).max(40.0)`），`flow_draw::laid` 命中后 `Drawn.galley` 为
  `None` —— 点击因此仍然选中整个 `![alt](src)` 并由 `apply.rs` 一次替换。
- **删库留下的两个空洞**（都已补）：① 图片加载器的 `egui_extras` 的 `image`/`file` 特性原先由
  `egui_commonmark` 的 `load-images` 带进来，删库后页面所有图片变成红三角 —— `Cargo.toml` 改成显式
  `features = ["image", "file"]`；② `data:` 图片的解码器随 vendor 一起没了，新增
  `src/text/data_images.rs`（`BytesLoader`，base64 或明文 + mime）并在 `src/text/renderer.rs` 注册。
- 观感基线：`tests/fixtures/markdown-page.md` 是被认可的那张页面，`src/configure/markdown/page_rhythm_tests.rs`
  用 `flow::drawn`（列宽 780、正文 13）量出每块的位置并逐条断言，容差 1 点：`the_page_keeps_the_rhythm_it_was_approved_with`、
  `a_heading_keeps_the_air_it_was_given`（H1→段落 52.5、段落→H2 48.5、H2→列表 40.0）、
  `list_items_keep_a_line_between_them`（19.75）、`a_table_row_keeps_its_height`（31.5）、
  `the_furniture_stands_on_its_text`（引用条、代码面、横线）。
  - 与基线截图的对应：页面自己还有顶部留白，所以测试里的是内容坐标（H1 在 24.0），比截图里的墨迹位置
    （32.0）高十几个点；**块与块之间的距离**与截图一致，实测逐块差 ≤6.2 点（页面相对墨迹：+4.0、+6.2、+2.7、
    −3.0、−2.6、−0.9、−2.1、−0.4、+3.5、−5.3）。
  - 图片这一块没法在无头里钉：headless 不解码纹理，fixture 里的图片画的是 alt 文字；尺寸靠实机截图验。

### 渲染库删除（`075fd87`）

- 前置：页面从 2026-11-26 起就由 `flow_draw::laid` 绘制，`egui_commonmark` 只剩两个测试在用
  （几何 dump、列表标记补丁）。
- 一起改的地方：`src/configure/markdown/mod.rs` 不再持有 `CommonMarkCache`；查找/大纲/跳转/正文色带
  都由 `markdown::find`（字节区间 → run 矩形并集）与 `markdown::navigation`（标题 y、当前章节、
  当前匹配、跳转偏移）回答；`src/app/view/render/renderer.rs` 把 `find.query` 真的交给 `View`。
- 删除：`vendor/egui_commonmark`、`vendor/egui_commonmark_backend`、`[patch.crates-io]`、
  `Cargo.toml` 里的 `egui_commonmark`、`src/configure/markdown_geometry.rs`、
  `src/configure/markdown_layout_tests.rs`（29 文件、-7283 行）。`egui_extras`（图片加载与 CSV 表）
  和 `two-face`/`syntect`（代码高亮）留在依赖里。
- 教训：删除依赖后第一次不能带 `--locked`（`Cargo.lock` 要重写），之后恢复 `--locked` 门禁。

### Markdown 编辑：光标与选择（`a512b35`）

用户的要求是「如记事本般的体感」：可见的光标、鼠标反馈、能选、选中要有底纹。现在都走一条路——
**点击落到文件的一个字节上，再把那个字节画回覆盖它的 run**。

- `src/configure/markdown/caret.rs`（292 行）只做几何，不持有状态：`near`（点 → 最近 run 的最近字符）、
  `caret`/`at_char`（字节 → 屏幕矩形）、`left/right/above/below/line_start/line_end`、
  `word_at`（双击）、`run_at`（三击）、`bands`（选区分成每行一块）、`underlay`/`paint`。
- `src/configure/markdown/page.rs` 每一个输入都在这里落下：`button_pressed`（落光标，Shift 用
  `stretched_to`）、拖动中 `stretched_to`、`button_double_clicked`/`button_triple_clicked`
  （只在 **Released** 帧为真）、方向键/Home/End/Ctrl+A。悬停的光标由 `page_input` 的 `cursor_at`
  决定（`e06f06a`）。
- **两个坑**：① `Galley::pos_from_cursor` 返回的是**零宽矩形**，照抄画不出光标，得自己补 1.5 点宽；
  ② 按下时只 `typing.focus()` 不够——焦点要下一帧才到，没有下一帧就永远不画光标，必须在按下的那一帧
  `ui.ctx().request_repaint()`。0.53 秒闪烁与 `blinked` 后来都删了，光标常驻（`acb8be9`）。
- **底纹要画在字下面**：`caret::paint` 一开始把色带画在 run 之后，结果选中的正是被挡住的那几行字。
  现在 `caret::underlay` 在 `flow_draw::laid` **之前**用上一帧的矩形铺色带（`mod.rs` 里调用），
  文字随后画在上面；图片是 widget，色带在它下面看不见，所以选中的图片改用描边（`rect_stroke`）。
- 打字时的投影契约后来改过两次，现行的是 `575d396`：**打字立刻重排，但只有这一次写下的字节
  按字面画**（`Page.lit`），其余块保持渲染态；点「刷新」才把这一块也解析成排版。`Page.marker` 的
  「画面落后于文件」标牌与「离开页面才重投影」都已删除（见上「字面化的是这一次的字节」）。
- 验证手法：`target/drag-just-open.ps1`（`-FromX/-FromY/-ToX/-ToY/-Double/-Triple`，`SetCursorPos` +
  `mouse_event`）与 `target/keys-just-open.ps1`（`-Key/-Shift/-Ctrl/-Times`，`keybd_event`）。
  `--cmd keys` 原先发不了方向键（`control_keys::named()` 只认单字符与 Enter/Esc/Tab/Backspace/
  Delete/Space，`S-Right` 报 `unknown key`）；已补 `Left/Right/Up/Down/Home/End/PageUp/PageDown`
  与 `ArrowLeft` 这类长名（`8f1d96e`），现在 `--cmd keys S-Right S-Right` 就能驱动光标。

## 七、2026-11-30 ～ 12-01 编辑体感第二轮（已提交）

用户一口气列了十一条「页面与文件对不上」的地方，逐条落地，每条都有实机截图。提交链：
`4df9de8`（闪烁与光标高度）→ `b6b404f`（删除后的字面窗）→ `6e20944`（行内标记不可删）→
`2250f66`（可编辑语言条）→ `735c593`（三种硬换行）→ `bbaf046`（Enter/Shift+Enter 全套）→
`e41d488`（代码软折行）→ `aef1767`（跟随滚动）→ `17b7ac3`（删四个工具栏按钮）→ `bc3088e`（字号 13/12/13）。

- **光标**：`caret::at_char` 的高度从 `rect.height().max(run.rect.height())` 改成 `rect.height()`——代码块是一个
  run 跨多行，旧写法让光标整块高。闪烁回来了：`Page.woken`/`woken_at` 记「上次被打断的时刻」，
  `page::hit::blink(since) -> (bool, f64)` 给出「这一刻亮不亮」与「还有多久换」，`request_repaint_after` 只等那点时间；
  打字与移动光标都强制点亮。
- **删除的字面窗**：`overlays.rs` 把 `Command::Edit` 折算成 `span.start..span.start + text.len()`，删除时是零宽区间，
  而 `literal::literal_span` 见到空区间直接 return——于是退格让整块重新排版（`**ab**` 变成斜体）。现在空区间取
  **该字节所在的块**再递归（曾取整行，见第八节：整行窗会跨过换行把下面的标题画成 `##`，空块还会无限递归）；
  `Page::typed` 另外记住「删除落在上次输入窗里时窗不缩」。
- **行内标记不可删**（`marks.rs`）：`**`/`*`/`***`/`~~`/`` ` `` 这些不占字形的字节不能被退格/Delete 吃掉。光标在标记前按
  退格 → 删**前一个可见字符**；那个字符是这个词唯一的可见字时连整对标记一起删（`construct` 向两侧吞相邻非空白标记字节）；
  选区删除只删可见字符，标记按视觉保留，失去全部字母的词的标记一并消失；链接与图片例外，必须显形（`\[a](b)`）。
- **可编辑语言条**（`flow_code_row.rs`）：围栏的语言行是真正的单行 `TextEdit`，无语言也画（灰占位「语言」），
  回车提交只替换信息串（空串 = 去掉语言），Esc 放弃；右边的 `🗐` 复制代码正文。两个坑：① 页面在字段之后跑
  `point_and_select`，会 `typing.focus()` 把焦点抢回隐形 field（`hit()` 先判），② 提交那一帧字段已交还焦点，
  同一个 Enter 会被当成对文档的编辑（`busy()` 记住这一帧）。
- **三种硬换行**（`breaks.rs`）：`\`+换行、两空格+换行、`<br>`/`<br/>` 都产生一个 `"\n"` run（`Style::Plain`、宽 0、
  `galley: None`），排版路径 `ui.end_row()`、估算器用 `breaks::place`/`below`（**必须取该块最大 `rect.bottom()`**，
  否则 CJK 行高大于字号时下一行压上一行）。裸换行（`SoftBreak`）也当换行。写侧统一写 `\`。
- **Enter/Shift+Enter**（`page_enter.rs`）：段落行末写 `\`+换行、行中拆行、块首在上方开行（段落插裸 `\n`、列表/引用插同标记空项）、
  标题下必为正文、列表续标记（`1.` 递增、任务框复原、缩进保留）、引用续 `>`、列表/引用内 Shift+Enter 是段内换行（带缩进 +
  `\`）、连按两次 Enter 把上一行的 `\`+`\n` 换成 `\n\n`（一次撤销）、表格与语言条不响应。字面态里行尾 `\` 不画
  （`literal::hide_breaks` 把含换行的 run 逐字符切开）。
- **代码软折行**：`flow_code::body` 先造 job 再设 `job.wrap.max_width = area.width()` 与 `break_anywhere = true`，
  `Label::new(galley)` 走 `WidgetText::Galley` 分支原样用这份 galley（不会被 label 重排），标识符没有空格也能断。
- **跟随滚动**（`page_follow.rs`）：光标出可视区（上下各留一行的余量，余量不超过可用空间的一半）就滚，且**只在光标移动过时**
  滚（否则滚轮滚走后下一帧被拽回）。`ui.scroll_to_rect` 默认带动画，动画只在持续重绘时推进，安静下来就停在半路——必须用
  `scroll_to_rect_animation(..., ScrollAnimation::none())` 一次到位。
- **工具栏**：保存/撤销/回滚/查找四个按钮删掉（快捷键都在），`settings::tools::default_tools()` 返回空表；每个图标是一句承诺，
  说它值这份宽度。
- **字号**：代码正文与行内代码都是正文号（13），语言条比正文小一号（12）；原来代码是 `size - 1.0`、语言条 `size * 0.85`。
- **实机教训**：`/tmp/click2.ps1 x y` 的坐标是**物理像素**，且要先 `SetProcessDpiAwarenessContext(-4)`，
  否则 `SetCursorPos` 与窗口坐标不在一个尺度上（本机 DPI 192，错一倍就点空）；窗口用 `SetWindowPos(..., 0,0,1400,900)` 就够看，
  不要撑满屏。`--cmd keys` 里大写字母不作文本输入。改源码前必须 `Stop-Process just-open`（否则 `cargo build` 报 `os error 5`）。
  `Start-Process -ArgumentList '"%TEMP%\x.md"'` 的 `%TEMP%` 不展开，要写绝对路径。

## 八、2026-12-01 用户实测六条（已提交）

用户拿真实键盘用了半小时，列出六条「手感不对」的地方，逐条定位并修掉，每条都有实机证据。提交链：
`cac3ab4`（编辑守住页面的承诺）→ `722b1a0`（光标落在换行开出的那行）→ `0fc228c`（一个退格吃掉写下的换行）→
`fc230ae`（光标落在 Enter 刚开出的行）→ `900d4d0`（状态栏数缓冲的字节）→ `e60f52b`（列表标记自己回答那个键）。

- **卡死（②）**：`literal_span` 的空区间分支原来取「该字节所在整行」再递归。删掉文档最后一行的唯一字符后该块变空
  （`block.source.start == block.source.end`），整行窗仍落在同一块上——**无限递归**，主线程 100%，窗口再也不响应。
  现在取「该字节所在的块」，并且空块直接 return。复现夹具 `abc\nx` + 光标 5 + 退格：修前 `--cmd status` 报
  `error: the window did not answer`、CPU 3 秒涨 3.08，修后正常 5 B。
- **行首开行（⑤）**：在行首按 Enter 时 `page_enter::above()` 返回 `Edit(start..start, "- \n")`，而 `Command::Edit`
  把光标放在插入文本**之后**——也就是被下推那一行的行首，于是接着打的字跑到 `- 2无序` 前面，屏幕上就成了
  「多出来一个 `-`」。`Answer` 因此加了第三个变体 `Open(span, text, caret)`：一次编辑，光标落在 `caret`，
  `page_keys` 在 `Edit` 之后再补一个 `Command::Caret`。
- **换行后的光标（③）**：`flow_draw` 的 break 分支原来先取 `next_widget_position()` 再 `ui.end_row()`，那个宽 0 的矩形
  落在**旧行末**，光标就画在旧行。现在先 `end_row()` 再取位置；`flow::drawn` 的估算器同步改成「先 `below()` 下移、再放矩形」。
  两遍必须一致，否则命中与绘制会错开一行。
- **退格吃掉硬换行（④）**：上一行写了 `\`+换行 / 两空格 / `<br>` 时，在下一行行首退格应当撤掉这个换行，而不是把两行
  并起来留下一个孤零零的 `\`。`prefix::backspace` 里新增 `written_break(source, at)`，命中就删掉那段标记本身。
  另外 `marks::backspace` 原来在列表标记后的空格上先答 `Nothing`，`prefix::degrade` 永远轮不到，`- abc` 退格毫无反应；
  现在先问 `degrade`。修后 `- abc` → `-abc`。
- **字面态退格（⑥）**：`**a**` 被解析成 `Bold` run、`run.text == "a"`，`sole_letter` 一命中就把整对标记连字母一起删。
  可当标记正显示在屏幕上（字面态）时，读者看见的是 `**a**` 四个字符，一个退格只该吃掉一个。`keystrokes` 因此多接一个
  `literal: Option<Range<usize>>`：落在字面窗里的退格/Delete 跳过 `marks::`，逐字节删。整行窗改成整块窗之后，
  删字面态的一行也不会再把下面的二级标题拉成 `##`。
- **语言条（①）**：`flow_code_row::row` 原来 `else if !focused { text = current.clone() }`——光标一离开字段就把刚打的字
  丢掉，表现是「改完挪开就还原」。现在失焦时若缓冲与源文本不同就**提交**（等同 Enter）。页面也不再在字段获焦时画自己的
  光标（`page.rs` 末尾 `lit_again && !in_field`），两个光标不会同时出现。
- **状态栏**：`facts_text()` 原来用 `doc.size()`（磁盘长度），打字后一直显示旧字节数；改用 `editor.len()`。
- **实机教训**：`mcp__wincu__windows_computer_use_type_text` 走剪贴板粘贴，egui 的 `TextEdit` 收不到（日志 `keys=1 typed=0`），
  必须用 `keypress` 逐键输入；`--cmd read` 用 1 基行号，`--cmd select` 是字节偏移且会被 clamp 到已投影的 run；
  多个 `just-open.exe` 并存时 `--cmd` 会打错进程，先 `Get-Process just-open | Stop-Process -Force` 并确认计数 0。

## 九、2026-12-01 读者第二轮实测的四类问题（已提交）

提交 `77ce4a0 Keep an edit on the line it touches`。四条都出自同一句判断：**屏幕上看得见什么，键盘就只该动什么。**

- **字面窗是一行，不是一个块**（`literal.rs`）：`literal_span` 的空区间分支原来取「该字节所在整块」。可
  `段落……。\` + 换行 + `1` 在 Markdown 里是**一个段落**（`\` 是块内的 break run），于是删掉第二行那个 `1`
  时整段都散成源码，读者看到粗体、斜体一起变回 `**粗体**`。现在先找块、再在块里取「该字节所在的那一行」
  （`line_at`），只让这一行散开。同时保住「空块直接 return」——那是上一轮修掉 100% CPU 卡死的那一刀。
- **空任务项不再画框**（`prefix::surface_item`）：`- [ ] ` 内容被删光后 `map.rs` 会把块改成 `Kind::Paragraph`
  并塞一条 `-[ ]` 的字面 run，但 `block.task` 没清掉，`flow::marker()` 仍返回 `"☐ "`——圆圈和 `-[ ]` 同屏。
  现在 `surface_item` 顺手 `block.task = None`。
- **语言条不再把撤销覆盖回去**（`flow_code_row::row`）：上一版为了「挪开不丢字」改成「失焦且缓冲不同就提交」，
  于是**每一帧**失焦都会重新提交；`Ctrl+Z` 把文档改回去，下一帧缓冲又把旧值写回，表现是「语言条改不回去」。
  现在只在 `response.lost_focus()` 那一帧提交，其余失焦帧让缓冲跟随文档。
- **段落末尾的反斜杠**（`breaks::trailing`，上一轮已修，这里复核）：`abc\` 位于文件末或段落末（后接空行）时
  pulldown 不报 HardBreak，`\` 留在文本里被当字符画。`trailing` 在解析后扫一遍：最后一个 run 以 `\` 结尾、
  其后为空或 `\n`、且源字节里连续反斜杠为**奇数**时，把它从 text 与 source 上摘掉并补一条 break run；
  fence / 标题 / 单元格跳过。

**实机**（debug、880×620 窗口 topmost (120,80)、截图 1760×1240 即 2×）：`段落……。\` + `1` 删掉 `1` 后第一行仍是
渲染态（粗体、斜体在）；`- [ ] 待办一 / - [ ] / - [x] 已完成` 的第二行只有 `-[ ]`、没有圆圈；语言条改 `rust`→`ruast`、
点回页面后 `Ctrl+Z` 文档回到 `rust` 且**不再被写回**。

## 十、2026-12-01 读者第三轮实测：强调里的删除与输入（已提交 `6a38f39`）

- **问题**：`**abc**` 里删掉 `b`，屏上是 `**ac**`；在加粗的 `a` 后打 `1` 再退格，星号越积越多。斜体、删除线、
  行内代码同样。
- **根因一**：`src/app/ui/overlays.rs` 把 `Command::Edit { span, text }` 折算成 `span.start..span.start + text.len()`
  ——删除时 `text` 为空，窗口零宽；`Page::typed` 又把它当作「落在窗内」保留，`literal_span` 于是把整行切成字面态。
- **根因二**：`literal.rs::split` 用 `covered = source.get(span) == run.text` 判断，而加粗 run 的 `source` 含
  `**`、`text` 不含，`covered` 恒假，head/tail 全丢，只剩字面段。
- **修法**：
  - `Page::typed(span, len)` 走新的 `typed_window(previous, span, len)`：**删除不再打开字面窗**，只让已有的窗
    跟着移动、缩短，缩到空即关闭；插入仍按「窗内扩、窗前移、窗外新开」。
  - `literal.rs::split` 改为按 run 自己的可见文本切：`locate(source, &run)` 找出 `run.text` 在源里的起点
    （`bytes == run.text` 直接用 `source.start`，否则 `find`），再用 `sliced(run, text, part)` 保留 style/url。
- **实机**（release、880×620 窗口）：`**abc**` 删 `b` → 粗体 `ac`；`**a**` 后打 `1` → 加粗 `a` + 普通 `1`，
  退格回 `**a**`；`111` 再退格两次 → `**a11**` → `**a1**`。行内代码 `` `abc` `` 删 `b` → `` `ac` ``，
  删除线 `~~abc~~` 删 `b` → `~~ac~~`。
- **判据**：读者删的是屏幕上看得见的字母，不是标记；标记只在「它已经被显示出来」时才该被键盘动到。

## 十一、2026-12-02 工具栏居中、刷新图标、改名保留配置（已提交 `5c5042f`）

用户提的三件事，一个提交做完。

- **格式条按窗口中心居中**：新增 `src/app/ui/menu_strip.rs`（`middle_strip` / `strip_width` / `strip`），
  `menu.rs` 里原来的两段绘制收成一句 `self.middle_strip(ui, &mut action)`。居中按**窗口中心**算，
  不按「左菜单组与右状态组之间的空隙」——后者会因为左组更宽而视觉偏右。量宽用一次
  `ui.new_child(...).invisible()` 的空画（既不画像素也不吃命令），再 `add_space` 到该到的位置。
  实测截图（2×，逻辑 880×620）：菜单条非底色像素 x∈[614, 1154]，中心 884，窗口中心 880。
- **刷新是画的图标**：`src/app/ui/icons.rs` 的 `Glyph` 加 `Refresh`，`icons_ink.rs` 用一段 300° 圆弧
  （开口朝右上）加两根箭头须画成圆形箭头；`toolbar.rs` 的 `refresh_chip` 是 22×22 的 `allocate_exact_size`
  + hover chip，替代原来的文字「刷新」。
- **改名不退回默认配置**：新增 `src/app/control/rename.rs`（`kept(shown, before, after)`）与
  `App::keep_config`。规则：后缀没变 → 保留当前配置；后缀变了 → 在**同名**配置里找 `admits(new_suffix)`
  的那一个；找不到才退回默认解析。`rename_tests.rs` 四条钉住这四种情形。
  实机：`未命名` 打 `hello` 后改名 `note.md` 仍是 `默认`（不再跳 Markdown）；`.md` 改名 `.txt` → `默认`。

## 十二、2026-12-03 名词收口与只读开关合并

界面里曾有三样东西都叫「配置」，读者无从分辨。现在定名并落到每一处文案（代码、MCP 工具描述、文档）：

- **配置** = `src/configure/mod.rs:35` 的 `CONFIGURES: [&dyn Configure; 7]` 里登记的一份 trait 实现，
  即一种文件怎么被显示/编辑的引擎。数量编译期固定，加一种就是加一个 struct 再排进数组。每个配置
  自己声明覆盖哪些后缀（`默认`/`只读` 全收，`Markdown` 认 md/markdown/mdx，其余认自己的），
  后缀只是它默认认领的范围，不是配置的定义。
- **预设** = `profiles/*.conf` 与 exe 旁 `packs/*.conf`，靠设置文件里的 `mount` 叠加，是「取什么值」。
- **主题包** = `themes/*.conf`，只装调色板。
- **包** = `manifests/*.justopen-pack`，装「预设 + 语法」，用来分发。

只读那条的自相矛盾也一并拆掉：`ReadOnlyConfigure` 原先 `aspect()` 答 `Aspect::Edit`（我是编辑器）、
`read_only()` 答 `true`（别写）、`editable()` 默认 `false`（不可编辑），三个开关各说各话。
现在 `read_only()` 不再是可覆写的开关，而是 `Configure` 上的派生方法：
`self.aspect().edits() && !self.editable()`——「有编辑侧却不许写」就是只读，别的一律不是。
三个回答从此出自两个事实，无法再互相打架；`the_two_properties_cover_the_registry` 补上了
原先缺的反向断言。**没有**把只读配置改成 `Aspect::Render`：它是编辑器，要有光标、选区、查找与行数。

## 十三、2026-12-03 保存写回原编码、二进制页拒写、控制文件自愈

测试报告里最危险的一条是 `--cmd save` 把一个 12 B 的 PNG 写成 0 字节还回「已保存」。根因不是
`active_text()` 返回空串那么简单：二进制页在 `src/app/control/files.rs` 里只把文本窗口的 `eof`
置真，文档仍然是 `Data::Text`，于是 `active_text()` 照样给出 `Some((path, ""))`，`fs::write`
就把空串落了盘。现在 `src/app/edit/save.rs` 的 `save()` / `save_as_to()` 在
`state.file.binary == Some(true)` 时先答两行（`已保存` 的相反面：`error: 这个文件不是文本，没有可保存的内容`）
直接返回，一个字节都不写。

同一处还补上了编码：`crate::encoding::encode(text, label)` 与 `decode` 用同一张表（UTF-8 / UTF-8 BOM /
UTF-16 LE / UTF-16 BE / GBK），`saved_encoding()` 优先取模型记下的 label，其次取文本窗口的。
以前 GBK 文件读进来再存就变成 UTF-8 —— 再存一次每个中文字都翻倍。两条教训写进注释：
`encoding_rs` 的 UTF-16 只有解码没有编码（`output_encoding()` 会答 UTF-8），所以 UTF-16 是自己拼字节；
`encode_from_utf8` 吃 `&mut [u8]`，传 `&mut Vec<u8>` 会被强转成空 slice 而永远 `OutputFull`，
一路翻倍到 112 GB 后 abort —— 必须用 `encode_from_utf8_to_vec`。

控制文件那条（报告 B40）：第二个实例启动会把它自己的端口写进 `control.txt`，第一个实例从此永远
不可达；实例被杀掉时又留下一个死端口。现在 `src/control.rs`：`Drop` 只删除**仍然写着本实例**的那份
广告（按内容比对），`readvertise` 每 2 秒看一次文件，发现端口没人应答（`connect_timeout` 150 ms）
就把自己的写回去。于是被杀窗口的死端口两秒内被活着的那一个接管，而活着的窗口不会互相抢。

关于报告 B37「打开文件凭空多一个换行」：**它不是缺陷**。查到了物证——`%APPDATA%\just-open\backup`
里留着测试员自己 `--cmd insert` 留下的崩溃备份：`demo_fresh.md` 的备份正文在偏移 32 处多出字面量
`4CX`，`demo.md` 的备份在偏移 168 处多一个 `\n`（743→744 B，与他 `od -c` 看到的尾行换行一致）。
也就是说那是他早先测试插入时写脏的缓冲区，进程被结束后备份留了下来，下次打开按设计「从崩溃备份
恢复」并标为未保存。顺带修了一个真实的小毛病：备份正文与磁盘正文完全相同时直接丢弃（`take()` 里
比对），免得「什么都没改」也弹一个未保存的标签。

## 十四、2026-12-03 helix 模式下逐键让出 Ctrl 表

测试报告 B30「helix 模式下 Ctrl 全失效」是真的，但根因不是移植没做，而是 2026-11-19 的一次取舍
写反了：`28fd4a9` 为了「一按不能做两件事」，把整张经典 Ctrl 表在 helix 模式下关掉
（`let plain = !helix_run::enabled(ctx);`），于是保存、查找、快速打开、新建、关闭、撤销一起消失；
而 `src/settings/settings.rs` 的注释一直写着「saving, finding, the menus — stay what they always
were in both modes」。文档对了，代码错了。

现在改成**逐键让出**：新文件 `src/configure/plain/keys/helix_owns.rs` 回答「这个键此刻归谁」，
`actions.rs::handle_keys` 的 `classic(...)` 先问它。归 hx 的是 hx 自己表里真绑过的键——
`helix_chords::owns`（`C-a`/`C-x`/`C-c`/`C-o`/`C-i`）、`helix_page::owns`（`C-b`/`C-f`/`C-u`/`C-d`）、
插入态 `helix_insert_keys::owns`（`C-w`/`C-u`/`C-k`/`C-h`/`C-d`/`C-j`/`C-r`/`C-x`、`A-Backspace`、
`A-Delete`）；其余照常生效。

两个要点：

- **拥有权必须在动作之前问**，不能事后看「有没有动」：`C-f` 在最后一页不动，却仍不能落到经典表的
  find 上。三个 `owns` 函数都为此写在 `read`/`keys` 之前。
- **`Ctrl-S` 是刻意的例外**：hx 的 `save_selection` 仍然压跳转点，窗口的保存同时发生（一个只记
  位置、一个只写字节，互不破坏）。因此 `helix_chords::owns` 与 `helix_insert_keys::owns` 都不含
  `S`——否则经典表会让步，保存键又死。丢掉文件不能撤销，而 `save_selection` 只是便利。

测试：`src/configure/plain/keys/helix_owns_tests.rs`（三张表 + 关掉 helix 时一律不让）
与 `src/gui/gui_shortcut_tests.rs::control_s_still_saves_in_helix_mode`（整帧：helix 下 `C-s` 真写盘）。
同一个文件里的 `the_ctrl_table_does_not_shadow_hx` 继续钉住 `C-f` 在两种模式下的归属。

## 十五、2026-12-03 键盘与卡片的十七个提交（C 阶段前半）

这一批全部来自测试报告，按「先安全、再键盘、再观感」排。每条都说清根因，因为报告里好几条的
机制描述与代码不符，照抄会修错地方。

**控制通道不再默默丢东西。**

- `cc471ed` 脏标签：`--cmd close` 以前 `self.close(self.active)` 一关了之，未保存的修改就此消失。
  现在回 `error: 这个标签有未保存的修改；先 save 再关`。CLI 调用者无法回答 GUI 模态，所以不弹卡；
  GUI 的 `C-w` 本来就问（`request_close`）。
- `cc471ed` `--cmd syntax` 无参：以前静默 `settings.syntax.remove(&suffix)`——一次手误就把一个后缀的
  语言设置删掉，还不写盘、不回话。现在无参只报告（`{suffix} -> {当前}`，缺省「自动」），清除要显式
  `syntax clear`。
- `cc471ed` `--cmd keys` 无法表达减号：`named()` 只有字母数字名，`C--` 会被拆成空串报错。补
  `"Minus"`，并让空串在 chord 里当作减号。`Ctrl+Shift+Tab` 也补了 `previous_tab()`。

**三张卡片终于能只用键盘答。**

- `d9227db` 未保存模态：自绘窗口不取焦点，`Esc` 与字母全落进正文。新增
  `src/app/ui/pending_card.rs`：`Enter`/`S` 存、`D` 不存、`Esc`/`C` 取消，且把本帧的输入全部吞掉。
- `38820c1` 重命名：以前编辑框藏在标签 chip 里，没有框、没有底、没有自己的焦点——看不见自己打什么，
  每个键还漏进文档。改成 `egui::Modal` + 可见 `TextEdit`（id `rename-field`）+ 按钮。
- `328323c` 卡片自己的框必须收到字：第一版把本帧的 `Event::Text` 也吞了，于是「输入 n 回车」什么
  也没改（实机验收时才发现）。现在只在字段还没拿到焦点的帧里吞（那几帧的键会漏向文档），拿到焦点后
  交给字段，页面本身在「别的控件有焦点」时就不收键了。
- `2925a0f` 跳行：`egui::Window` 改 `egui::Modal`；`0` 或非数字给红字「请输入一个大于 0 的整数行号」。

**键盘归属。**

- `c6b73be` 快速打开：`all` 随 `quick` 一起存回，候选列表永不重算（新存的文件搜不到）；焦点只在
  首帧用掉一次（第二次打开打不进字）。现在每次打开重算列表，`field.has_focus()` 才清标志，并新增
  `quick_take_typing` 把首帧的 `Event::Text` 直接追加进查询串。
- `34d11f8` Markdown 的 `Ctrl+E` 既格式化又打进一个 `e`：`format_chords` 只用 `key_pressed` 看，
  从不 `consume_key`。新增 `src/configure/markdown/side_chords.rs`：`take()` 先 `consume_key`，
  命中后再把同字母的 `Event::Text` 摘掉；Shift 形式先问 `COMMAND|SHIFT`（`consume_key` 的
  `matches_logically` 会忽略多余的 Shift）。
- `9e5d6a0` 折叠：在已经折叠（看不见）的行上再折，会把外层折开。`toggle` 改为「行已被覆盖就什么
  也不做」；`op_fold(0)` 由下溢导致的「不认识这条命令」改成 `行号从 1 开始`。
- `8f04b24` Helix 卡片（`Space` 菜单）鼠标点不动：`Area` 是 `.interactable(false)`。现在每行
  `ui.interact(row_rect, …)` 命中后直接 `return Some(menu.action(index))`；卡片锚点也从前一版的右下
  改到**左下**（`screen.left() + 14.0`），因为右下会盖住状态条与提示行。

**只读页面不再无声。**

- `f7ec7ca` 只读视图里打字一片安静，读者以为程序坏了。现在 View 分支吞键时先记下「有没有真吞掉
  文本/退格/回车/Tab」，吞了且不可编辑就 `say_read_only()`：小文件说「这个视图是只读的」，过
  `READ_ONLY_BYTES` 的说「大文件以只读方式打开」，两句都带「要编辑请用左边的配置换成可编辑的」。
  同时状态栏只在真·大文件时写「只读 · 大文件（N MB）」，小文件的只读不再冒充大文件。

**标签与侧栏。**

- `cca6899` 图片标签被裁成一条色带：标题取 `Document::name()`，图片没有名字 → 空串，宽度掉到下限
  也只剩左边 8 像素。标题空时退回路径的文件名，宽度按真实文字宽度量（`layout_no_wrap`）再加余量，
  滚轮在标签条上改成横滚。
- `79b1387` 非文本页的状态只说「24 B」：新增 `page_name()`（压缩包 / 二进制 / 配置名 / 文本），
  状态栏与 `--cmd view` 的 `{"page":…}` 都用它；页面名一变就丢掉上一次的绘制快照，免得把表格的行
  当成文本的行报出去。顺带把会话恢复上限从 16 提到 200（shell 标签只花一个路径），并在少标签时说
  清少了几个、为什么。
- `72f1a58` 侧栏「在文件夹里找」搜不到文件名（只搜内容）。`folder_search` 现在先按文件名命中记一条
  `line == 0` 的命中，侧栏把它显示成不带行号的文件名；空态文案改「内容和文件名里都没有「…」」。
- `a770e2b` `--setup` 保存不写挂载：`save()` 只在 `mount` 变了才写，勾选框在暗色下也看不见。拆出
  `write()` 无条件写挂载并用自绘 `☑/☐`。
- `e44fe41` 排版面板没有退路：打开时留一份 `typography_backup`，「取消」放回去、「完成」丢弃；
  副标题也改成实情——「改这里会写入全部文件类型：渲染侧与编辑侧共用同一组值」（报告以为它只改
  当前配置，实际一直是全局，是文案在说谎，不是行为）。

**报告里不成立的三条**（都实测过，记下来免得以后重查）：B7 `u` 一次只退一键（一次就退完整段插入，
模型层测试早就钉住）、B10 普通模式按 `z` 进插入并打出 `z`（`--cmd keys z` 后正文与光标都不变）、
B23 折叠没有视觉标记（`src/app/edit/fold_gutter.rs::marker` 一直在画「⋯ N 行」和三角，报告用的是
旧二进制）。

## 十六、2026-12-03 替换全部重写、拖拽打开、查找卡（D 阶段）

**替换全部不再逐命中改一次模型**（这一条是测试报告里最贵的问题：2 万命中假死、内存涨到 3 GB）。

- `6fc5ba7` / `d203d55` 先把循环包进 `model.session(true)`…`model.session(false)`，让整次替换只留
  一个撤销步。撤销确实变成一步，但慢的问题一点没动。
- `scaling_probe` 量出来的曲线：1000 命中 130 ms、2000 398 ms、4000 **8.1 s**、8000 **273 s**。
  平方项不在撤销事务上，在 `Doc::replace_range` → `Editor::apply` → `buffer.edit(...)`：每次编辑
  的成本正比于文档长度，命中数翻倍 → 总时长翻四倍。
- `5eda66e` 改成「先拼好整篇，再写一次」：新增 `pub(crate) fn spliced(text: &str, hits: &[(usize, usize)],
  replacement: &str) -> String`（`src/app/find/find.rs:310`），整篇 `replace_range(0, len, &rebuilt)`
  一次落盘，外层仍是一个 session。测后 8000 命中 635 µs、20000 命中 0.69 s。
- `--cmd replace` 的 `op_replace`（`src/app/control/op_body.rs`）也走同一条路。
- 实机（1.8 MB / 20002 行）`replace fox cat`：**0.44 s、`replaced 20000`、RSS 264 → 271 MB**
  （此前 >5 分钟假死、5.7 GB）；`undo` 回到 `1:1 dirty`，`redo` 回到 `20002:1`。
- **B19（3.68 GB）不是内存模型的问题**：空窗口 265 MB、1 KB 文件 252 MB、1.8 MB 文件 264 MB——
  252 MB 是与内容无关的固定开销（字体、egui、wgpu 各自的一份）。测试员看到的几个 G 是上面那 2 万次
  事务的残留，修掉替换就不再出现。这条记为「已解释，不必改内存模型」。

**拖拽打开（B50）。**

- `442a3d5` 新文件 `src/app/ui/dropped.rs`：`take_dropped_files(&mut self, ctx) -> bool` 读
  `input.raw.dropped_files`（egui 0.37 里是 `Vec<Arc<dyn egui::DroppedFile + Send + Sync>>`，取路径用
  `file.path().to_path_buf()`），逐个 `self.open(path)`，`notice_info` 报数量并丢掉旧快照；另有
  `drop_hint`，拖到窗口上方时居中显示「松开即可打开这个文件」。
- 挂在 `src/app/ui/frame.rs` 的 `drain_control` 之后，`request_repaint()`。
- 测试 `src/app/ui/dropped_tests.rs` 自带 `struct Drop(PathBuf)` 实现 `egui::DroppedFile`（egui 没有
  公开的现成结构体），输入用 `egui::RawInput { dropped_files: vec![…], ..Default::default() }`
  ——clippy 的 `field_reassign_with_default` 不允许「先 `default()` 再赋值字段」。

**查找卡（A17 + 查询词残留）。**

- `ca5a739`：`⋯`/`↑`/`↓`/`×` 四个无框按钮的文字色改 `theme::text2()`；`close_find` 顺手清掉
  `query`/`replace`/`history_at`，下次 `Ctrl+F` 不再带着上一次的词。

**决定不做的一条。** B32（`rfd` 原生「打开」对话框弹着时 `--cmd` 不答）：把对话框搬到工作线程会失去
属主窗口、可能弹到主窗后面，收益远小于代价，记作已知限制，不修。

**测试写法。** 帧外调用卡片类函数（`rename_card` 等）会 panic 在 `egui::Context` 的 `context.rs:1387`，
必须放进 `crate::test_frame::run` 的闭包里。


## 十七、2026-12-03 不只是「二进制」：十六进制、按名字认文件、压缩包成员（F 阶段）

**A26 / B21 / B44 三条说的是同一件事：页面只会说「这个文件看起来是二进制文件」，然后没有下一步。**

- **十六进制就是一页文本**（`f6ff49d`）。新文件 `src/configure/hex.rs`：`HexRender` 用
  `ScrollArea::vertical().show_rows(...)`，只 `source.read_range` 屏幕上的那些行——一个 4 GB 的文件
  也只读一屏。每行 `偏移 / 16 组十六进制 / ASCII`，纯函数 `offset_digits(size)`（至少 8 位）、
  `row_parts(bytes) -> (String, String)`（第 8 组前多一个空格，短行补齐再 trim）、`printable(byte)`
  都有测试。它是 `renders_binary() = true`、`any_suffix()` 的只读配置，`parameters()` 直接复用
  `typography_parameters()`——面板的不变量是「有 size 就必须有 wrap 和 font」。
- **只读配置选不中**（`e7b3dde`）。`switch_config` 原来只在 `aspect.edits()` 时写
  `state.file.edit_config`；十六进制没有编辑侧，于是一个字段都没记，`resolved_config_for` 的
  `edit_config.or(view_config)` 全空 → 回退「默认」，点按钮像没反应。现在记 view 槽并清掉 edit 槽
  （否则旧配置继续胜出）。`src/gui/gui_choose_tests.rs` 两条钉住。
- **二进制页的两个入口**：`binary_body` 返回 `BinaryChoice { Nothing, Hex, Choose }`，正文给出
  「十六进制查看」和「选择配置…」；`plain/body.rs` 把前者接到 `chose_config(hex::index())`，后者
  打开配置菜单。
- **按名字认文件**（`ddc7e37`）。`control/files.rs` 原来只看内容嗅探：纯 ASCII 的 PDF 被当文本，
  zip 永远到不了容器页（`Document::open` 硬写 `Kind::Text`，`Data::Container` 成了死路）。现在
  `Kind::from(path)` 先定；容器走 `Document::new`，二进制名不解码。
- **压缩包成员单独开一个标签**（`8b33c9b`）。新文件 `src/app/edit/members.rs`（`documents.rs` 到
  350 行上限后拆出来的）。`open_selected` 按父源分派：目录 → `open(dir.join(name))`，压缩包 →
  `open_member`，成员源是 `Source::Indirect(parent, name)`，只读、`active_text()` 返 None、
  `save` 直接说「这是压缩包里的成员，不能单独保存」而不是静默成功；成员本身是压缩包时照常
  `load_container`，`Source::members` 本来就顺着父链走。列表支持光标、Space 和双击
  （`overlays.rs::folder_body` 的 `row.double_clicked()`）。
  **踩到的坑**：`Document::from_member(parent, member, size)` 收的是「父源」，我把已经拼好的成员源
  传了进去，于是路径成了 `pack.zip!/data.csv!/data.csv`，读的时候拿 12 字节的 CSV 当压缩包开，
  报 `invalid Zip archive: Could not find EOCD`。教训：这类错误先看 `Source::display()` 里出现了
  几次 `!/`，比读堆栈快。

## 十八、2026-12-03 表格能改字了，块内容不再贴着左上角（G 阶段）

**G 阶段主项：表格（CSV/TSV）就地编辑。**

- 双击一个单元格就在原地变成单行 `TextEdit`（不是浮层卡片），Enter 确认、Esc 取消、失焦也算
  放弃；写回的是**字节区间**，不是整段文本：`src/configure/csv_cells.rs::field_span(input, row,
  column, delimiter)` 按字节走、引号里的分隔符与换行不算断行、返回区间含引号；
  `encode_field(value, delimiter)` 只在含分隔符/引号/CR/LF 时才加引号并把 `"` 双写成 `""`。提交走
  `Command::Edit { span, text }`，所以一次修改一次撤销。
- **泛化的一步**：`Command::Edit` 原来只对 Markdown 生效（`side.rs::edit_span` 的门是
  `can_format()`）。新增 `can_write_through()` = `editable() && 编辑器已就绪`，`edit_span` 改用它——
  否则表格的提交会被静默丢掉，看得见改字但文件不变。
- 排序后的表格是只读的（行会移位，行号会指错）；`CsvConfigure` 现在 `aspect() = Edit`、
  `Configure::editable() = true`，所以它出现在编辑侧，`render()` 从缓冲区读文本（磁盘上的不是真相）。
- 测试：`csv_cells` 六条（普通格、带引号、跨行、末行末列、按需加引号、写回再解析一致）、
  `src/gui/gui_csv_tests.rs` 三条（是编辑型配置、提交只改那些字节、含逗号的值写回带引号）。

**观感：块内容居中，不再挤在左上角（用户 m27598）。**

- 新文件 `src/configure/centred.rs`：`fit(available, wanted)`、`left(available, width)`、
  `column(ui, wanted, air, add)`——把一块内容放进「自己宽度」的列，水平居中，上方留 `AIR`（18）。
  超过可用宽度的块不缩、直接占满（该滚就滚）。
- 表格（`csv.rs` + `csv/measure.rs`）：列宽由单元格文字量出来（`layout_no_wrap`，只量前
  `MEASURE_ROWS = 120` 行，按 `(fingerprint, size)` 缓存），列宽合计 + 内边距 + 拖拽柄就是
  `wanted`；**最后一列用 `Column::remainder()`** 吃掉剩余，于是表格正好填满居中列、左右留白相等。
  行数那句说明也搬进同一列，和表格左缘对齐。
- 十六进制（`hex.rs`）：用一行满宽度（偏移 + 16 组 + ASCII）量出 `wanted` 再居中。
- 图片（`image.rs`）：`ImageRender` 记住上一帧画出来的尺寸（首帧不知道，`request_repaint`
  补一帧），按尺寸水平、垂直都居中；缩放行也跟着图片左缘走，读起来是一块而不是「一句散行」。
- 教训：`ui.fonts(|f| f.layout_no_wrap(...))` 拿的是 `&Fonts`，要 `&mut`，编译不过；用
  `ui.painter().layout_no_wrap(...)` 即可（`csv/measure.rs`、`hex.rs`）。
- 350 行上限又把 `csv.rs` 顶到 417 行，拆成 `src/configure/csv/{measure,parse,tests}.rs`：
  量宽与那句说明在 `measure.rs`（`impl CsvRender { fn wanted_width }` 也能写在子模块里，字段私有但
  子模块看得见），解析与指纹在 `parse.rs`（**照抄原来的 `csv` crate 实现与 FNV-1a 指纹，不要
  手写解析器**）。

## 十九、2026-12-03 页面不再吞掉文件里有的东西（Markdown 方言第一档）

两处「页面说的和文件写的不一样」，一起修掉：

- **智能标点**：`Options::all()` 里含 `ENABLE_SMART_PUNCTUATION`，于是 `"hi"` 画成 “hi”、`--` 画成破折号，
  读者看到的不是文件里的字符（改起来还是对着这堆字符）。`map.rs::options()` 现在等于
  `Options::all() & !Options::ENABLE_SMART_PUNCTUATION`，一字节一字符重新对上。
- **开了却没人接的方言直接把内容吞掉**：行内公式、脚注引用与脚注定义、定义列表、wikilink、YAML front
  matter、原始 HTML —— 这些事件以前落到 `_ => {}`，**内容从页面上消失**。消失的 run 没有矩形，也就点不到、
  改不了，等于文件里有而页面没有，违反「页面就是文件」这条契约。

做法（`src/configure/markdown/map_raw.rs`）：把「名字认得出、样子还没有」的东西**按原文**画成普通 run，
连标记一起显示，并记下已画到哪个字节（`literal_until`），同一段字节里的 `Text` 事件不再重复画一遍。
- 公式 `$x^2$`、脚注引用 `[^1]`、行内 HTML、`<div>` 整块：整段原文一个 run；
- 脚注定义：`[^1]: ` 这个前缀自己画（`footnote_prefix` 找 `]:`），正文进同一个段落块（`nested_paragraph`
  不再另建块）；
- 定义列表：`Term` 一段、`: Definition` 一段（`definition_prefix` 取 `: `）；
- front matter：整块走 `Kind::Code`（就是等宽的一块文字，不假装是 YAML 高亮）；
- wikilink：`[[a]]` 原样画，不再只剩中间那截、也不再是一个点不动的链接。

`src/configure/markdown/map_emit.rs` 把 `alignment`/`push`/`rule`/`style_of`/`trim_ticks` 从 `map.rs` 搬出来
（`map.rs` 已经 350 行，一滴都加不进去）。新块类型全部复用现有 `Kind`，没有新增几何，`flow*` 一行没动。

八条测试在 `map_raw.rs` 末尾：公式、脚注（引用与定义两半）、定义列表、front matter、wikilink、原始 HTML、
直引号不被卷曲、普通段落一字不差。

代价说清楚：这些地方**看到的是源码**（`$x^2$` 就是 `$x^2$`），不排版。第二档（真脚注区、公式底色、
定义列表缩进）记在 `docs/roadmap.md` 6.3，等有人抱怨再上。

## 二十、2026-12-03 表格说得清自己在第几行，选择看得见，快速打开落在眼睛上

三件都是测试报告里的观感问题（`docs/user-test-report.md` A24/A27/A28），一次改完：

- **表格有行号了**（A27）：`src/configure/csv/draw.rs` 在表头左边加一列 `Column::exact(ROW_NUMBER_WIDTH)`
  （36 点，`src/configure/csv.rs`），数据行画 1、2、3…，表头那格空着。摘要也从「4 行 × 4 列」改成
  「3 行 × 4 列」——**表头不是一条记录**，读者数的是记录。
- **选中的格子看得见**（A28）：原来用 `ui.selectable_label`，egui 的选中色是极淡的一层，暗色主题下
  几乎看不出选了哪格。现在自己画：`painter.rect_filled(rect, 2.0, palette.selection)` + 一圈
  `palette.accent` 的描边（`StrokeKind::Inside`），任何亮度下都是一格。
- **快速打开的卡片坐到眼睛的位置**（A24）：卡片从 460×380 贴顶（y=96）改成宽 560（窗口更窄时按
  `窗口宽 - 80` 收），纵向落在内容区 22% 处、并至少让开菜单栏 78 点；父目录不再右对齐推到卡片最右，
  而是紧跟在文件名后面，只留末尾两级（`tail_of`：`C:\Users\someone\notes` → `someone\notes`），
  扫读不再横跨整张卡；底部常驻一行「↑↓ 选择 · Enter 打开 · Esc 关闭」，空态写「没有匹配的文件 · Esc 关闭」。

顺带修掉一个一直存在的裁切：`src/configure/csv/measure.rs` 的 `wanted_width` 现在把行号列宽
（`ROW_NUMBER_WIDTH`）、每格的 `item_spacing` 和一点余量（`SLACK = 14.0`）算进去。以前它只量文字加
`CELL_AIR`，最后一列总被居中列的边界切掉半个字（改成居中的那一刻起就存在，只是没人量过）。

`csv.rs` 因为这一列涨到 385 行，把整个 `impl Render for CsvRender` 搬进 `src/configure/csv/draw.rs`
（子模块能看见父模块的私有字段，状态还在 `CsvRender` 身上），`csv.rs` 回到 100 行。

验证：debug 与 release 都看过三份夹具——表格四列全显示、行号 1–3、摘要「3 行 × 4 列」；Ctrl+P 卡片
让开菜单栏、父目录紧跟文件名、底部有键位提示。测试 +4 条（`tail_of` 一条、其余走既有断言），门禁
`8 lib + 1308 bin`。

## 二十一、2026-12-03 一张图能说出自己多大，暗色看得清，SVG 与照片一个习惯（`fb87f17`）

用户交的是「报告里剩下的观感问题」，五项（A5/A29/A13/A15/A16）其实是同一件事的三个面：**同一个"看图"，png 与 svg 不是同一个程序**；**静音色的层级在暗底上塌了**；**没人量过行的边界**。

**缩放条不再是图片的私产。** 原来那行 `100% − ＋ 原始大小` 写死在 `src/configure/image.rs` 里，SVG 只能去排版面板改 `zoom` 参数——一个看图的动作藏在排字的地方。现在它是 `src/configure/zoom_row.rs::row(ui, view, percent, left_air)`，两个看图配置都调它；每个控件都有 hover 说清自己做什么（`−`：每次四分之一，最小 10%；`原始大小`：一个图像像素对一个点），于是「`1:1` 与 `100%` 含义重叠」这个问题不存在了——标签是**现在的比例**，按钮是**要去的比例**。

**SVG 的 100% 曾经是"和面板一样宽"。** `target_width` 一直是 `view.width * zoom`，所以 100% 只是"铺满"，`原始大小` 是句空话。现在 `rasterize` 除了画好的位图，还把 `tree.size()`（文件自己的尺寸）交出来，`SvgRender.natural` 记住它并按 `natural * zoom` 请求光栅；第一帧还不知道尺寸时先按面板宽画一帧（`request_repaint` 立刻补第二帧）。同一处顺手把图放到窗口中间——照片早就是居中的（`air = (space - size) * 0.5`），SVG 却贴着左上角。

**"图多大"要能回答。** `src/configure/image_size.rs` 把这个问题交给格式自己的解码器：`ImageReader::open(path)?.with_guessed_format()?.into_dimensions()`，每个编解码器都在文件头里回答，一个像素都不读，于是 TIFF 与 ICO 也说得出来（此前五个手写解析器一个都不认它们）。`RenderConfigure::pixel_size` 默认 `None`，只有图片配置覆盖它，于是状态栏写成 `图片 · 200 × 120 · 939 B`——`939 B` 单独站着时，读者分不出这是图标还是 600 dpi 的扫描。**解码整张图去量尺寸是浪费**，头里就有。

**非文本的标签不该谈行尾。** PNG 的标签其实是 `Data::Text` + `state.file.binary == Some(true)`（字节被当成"文本"读进来了一点点），所以三处都要看这个标志：`facts_text` 的二进制早退分支、`position_text` 的同等分支、以及 `App::active_has_text()`（`status.rs`）——最后这个决定 EOL 药丸出不出，`strip.rs` 只问它。

**暗色对比：三条都是"没人量过"。** `Palette::dark().text3` 从 `122` 到 `138`（3.6:1 → 4.9:1，仍明显比 `text2` 安静）；标签页的类型色不再直接用 `type_colour`（`#8b5cf6` 在 `#161b1f` 上像荧光），而是经 `theme::tab_colour` 向 `158,164,174` 混 42%；状态栏左段（行列位置）从 `text3` 提到 `text2`，把「层级」还给右段；行号列与正文之间的那条竖线以前**根本没有画**（不是"暗色下消失"），现在 `viewer_rows.rs` 在 `canvas.gutter - 4.0` 画一条 `palette.border`。

**渲染型配置没有光标，就别报行列。** `position_text` 加了「配置不能编辑就返回空」——`1:1 · 4 行` 出现在一张图上，是在报一个屏幕上没有的文本光标。

**这一轮的踩坑**：① `rasterize` 返回的是**光栅**尺寸，第一次改动把它当"文件尺寸"存下来，于是 100% 永远等于面板宽，改了等于没改——必须专门把 `tree.size()` 带出来；② `SvgRender` 是 unit struct，要记住尺寸就得变成带字段的结构，`render()` 里要写 `SvgRender { natural: None }`；③ 暗色验证要在 `%APPDATA%\just-open\settings.conf` 里**删掉 `theme_name`** 才生效——留着 `theme_name = Material Sky Blue`（亮色包）会把 `theme = dark` 盖掉，这一条值得记进测试手册；④ `cargo build` 前必须先 `Stop-Process -Name just-open`，否则 `failed to remove file target\debug\just-open.exe`（`拒绝访问 (os error 5)`）。

**顺手补上 B31（`6346673`）**：`--cmd status` 对表格回 `1:1 · 4 行`（屏幕上没有的光标），`--cmd view` 直接回 `error: no frame has been drawn yet`。原因是 `page_name()` 只在「开启在只读侧的配置」或 `renders_binary()` 时给配置名，而表格**就在编辑侧就地改**，于是掉到 `"文本"`。新加的 `RenderConfigure::is_page()` 标记「自己画一页」的配置（现在只有表格），`position_text`、`page_name`、`view_snapshot::note_page` 三处都用它：现在 `--cmd status` 回 `表格\tUTF-8  ·  43 B`，`--cmd view` 回 `{"page":"表格","rows":[]}`（表格的行不是文本行，rows 空着比给一份别的文档的旧帧诚实）。测试 `src/gui/gui_csv_tests.rs::a_table_says_it_is_a_table_not_a_line_and_column`。

## 二十二、2026-12-03 报告的旧账先对一遍，再让两个叉不再像（`9c0116e`）

用户这一轮没有报新 bug，问的是「报告里那些旧问题还在不在」。先把最容易误导人的四条（B30、B37、B40、B41）逐条对照当前代码**并实机复验**，结论是三条早已修好、一条不再复现，全部写回 `docs/user-test-report.md`（每段末尾加一个引用块，标注「已修 / 不再复现」与证据，汇总表同步加注）。

**B30（Helix 下 Ctrl 全失效）**：`src/app/ui/actions.rs:141-146` 已经是逐键共享的写法 —— `let classic = |key| command && pressed(key) && !(helix && super::helix_owns::owns(ctx, key));`，`helix_owns::owns` 只认 hx 真正绑定的键（普通模式 `A/X/C/O/I`，插入模式 `W/U/K/H/D/J/R/X`）。实机把 `key.mode` 设成 helix 后，`C-p` 弹出快速打开卡片、`C-s` 真的写盘（39 → 40 B）。`C-r`（插入模式=寄存器）、`C-o`（jumplist）仍是 hx 独占，是设计不是失效。

**B40（第二实例抢 `control.txt` 后幸存者失联）**：`src/control.rs:60-84` 的 `readvertise()` 每 2 秒（`RECHECK`）重读文件，写的若是别人的端口就探一下（`PROBE = 150 ms`，`advertised_port_answers`），**只有对方端口死了才抢回来**；`Drop` 也只删仍写着自己的那份。实机：起两个实例（pid 10220 / 30604）→ 杀掉后起的 30604 → 4 秒内 `control.txt` 回到幸存者名下，`--cmd status` / `--cmd tabs` 立刻正常。

**B41（会话恢复静默截断 16 个标签）**：`src/app/edit/session.rs:8` 现在是 `const MAX_RESTORED: usize = 200;`，且 `restore_session` 会报「上次的会话少了 N 个标签：… 个标签超出 200 的上限，… 个标签的文件已经不在了」。

**B37（打开即补尾换行）不再复现**：四条路径实测都不多字节 —— ① 直接打开结尾无换行的 37 B 文件（`1:1 · 2 行 UTF-8 · 37 B`、clean）；② 编辑一个字符再 `save`（38 B，无尾换行）；③ 编辑后 `quit`（写崩溃备份）再带文件重启（`已从崩溃备份恢复`，`save` 后 39 B）；④ 不带参数重启走会话恢复（同上）。`Doc::new` → `Editor::from_text` → `crate::encoding::normalise_endings`（`src/encoding.rs:64-69`）只把 CRLF 换成 LF；`src/app/control/backup.rs::write` 原样写 `doc.text()`，`take` 还会把「与磁盘逐字节相同」的备份直接丢掉。

**顺手把 A6 做了（`9c0116e`）**：标签的 `×` 与窗口的 `×` 原来同样 13 px、同样灰、只差 90 点距离，而代价是「关一个文件」对「关掉所有文件」。现在 `src/app/ui/tabs.rs:36-78` 把窗口三键收成独立一组：左侧一条 `theme::border()` 细竖线把它们与标签分开，图标放大到 **15 px**，关闭键常驻用最亮的 `theme::text()`，悬停底色是圆角 6 的块；标签的 `×` 反向收到 **11.5 px** 并留在 `text3()`。三键各带 hover 说明（「关闭程序（所有标签都会关闭）」/「最大化 / 还原」/「最小化」），标签 `×` 带「关闭这个标签」。

**A17 是上一批就修好的**：查找卡右侧 `⋯ ↑ ↓ ×` 四个图标早已是 `theme::text2()`（`ca5a739`，注释写明原先是 egui 无框按钮的 widget grey，在暗色卡片上等于底色）。

**验证**：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked`（**8 lib + 1316 bin / 2 ignored**）全过；debug 实机截图确认标题栏三个键明显大于、深于标签的叉。release 重建：18,065,920 字节，sha256 `317779E33097EF77EBDBC7FE947C679084FB9B90D584F83DC54F8EF4B5889A38`（2026-12-03 20:14:42）。

## 二十三、2026-12-03 消息说出来是什么级别，也让人把它带走（`bce766f`）

报告 A20 说「消息历史只显示约 8 条、无滚动、路径硬截断不可复制、级别不区分」。前三条是同一个毛病：`src/app/ui/notice_log.rs` 的卡片高度取的是**正文**的高度（`body.height()`），算出来只有三行，于是既挤又不可滚——改成按窗口量（`ui.ctx().content_rect()`，宽 `480.min(窗口宽 × 0.7)`，从 `body.top() + 8` 一直到底部留 48），现在一屏 13 行、右侧能滚。

「级别不区分」是真问题，而且不只是颜色淡：红与灰对分不清两种灰的读者就是同一件事，而「保存失败」最不该和「已保存」长得一样。每一行开头现在是一个 34×14 的圆角小牌子，**写「错误」或「提示」**（`theme::error()` / `theme::text2()` 底 30% 透明度），再是正文——色盲、暗色、贴很近看都分得开。

「不可复制」查下去还有一层：原来那行是 `egui::Label::new(...).truncate().selectable(true)`。`selectable` 让 label 自己吃掉左键与右键，于是**双击只能选中一个词、右键菜单根本打不开**——不是文字画得太长，是那行上没有菜单。现在文字用 `ui.painter().with_clip_rect(room).text(...)` 直接画（与工具栏其它列表行一致），右键菜单挂在这行的 `Response` 上：上面显全文，下面「复制这一条」写进剪贴板（写法照 `src/configure/json.rs` 的 `copy_menu`），点完再报一句「已复制这一条消息」。路径过长时悬停显全文，行高不变。

**A19 的另一半**也在同一次里补上：大纲与其它列表行的长文本原来硬截断、没有下半句，现在 `src/app/ui/outline_panel.rs::row` 用 `layout_no_wrap` 量出宽度，超出就 `on_hover_text(text)`——行高仍是一行，但声明写得再长也能读完。（A19 的「固定 320 px 不可拖」早前已修：`frame.rs` 的 `outline_width.clamp(160.0, 520.0)` + 5 点拖拽柄。）

**验证**：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked`（**8 lib + 1316 bin / 2 ignored**）全过；debug 实机在 `1000×700` 窗口里造了 15 条消息，确认一屏 13 行、可滚、`错误` 与 `提示` 两行一眼分开、右键「复制这一条」后 `Get-Clipboard` 拿到的正是完整那句 `C:\Users\someone\AppData\Local\Temp\f9\nope.md: 系统找不到指定的文件。 (os error 2)`。release 重建：18,101,248 字节，sha256 `4AF63188E9AAD3AD83A30DB581F709F6DB1C014D9FEAC036D68B3D55668EF76C`（2026-12-03 21:20）。

## 二十四、2026-12-03 一根只有一个按钮的栏不叫栏，长路也不该挤走位置（`c1c84b9`、`ba2ed0e`）

报告 A33 说「视图 → 工具栏」子菜单只有 `跳行` 一项加「全部隐藏」，名不副实。查下去不是菜单画错了：`src/app/ui/toolbar.rs` 的 `Tool::ALL` 真的只有一个元素 `[Goto]`，所以那个「工具栏」菜单是在问「你想把哪几个工具放进栏里」，而答案永远只有一个。`查找` 与 `自动折行` 补进来——两者都已经有 `Action`（`Action::Find`、`Action::Wrap`），都带着键（`Ctrl+F`、`Alt+Z`），并且按钮的 hover 直接写菜单里的那个键，栏与菜单不可能各说各话。模块头注释里「find 是键不是按钮」那段也改成说清为什么让 find 例外：一根只有一个按钮的栏不叫栏。

**A4 是另一处同类的错位**：保存成功会把整条路径写进状态栏，而这条消息和「行/列」共用一行左段，路径一长，位置就只剩开头几个字。消息本来就有自己的槽位（`status_text()` 返回三元组，位置永远在第一个），真正的问题是那条 label 会换行、会撑宽。现在 `src/configure/plain/strip.rs` 的消息用 `egui::Label::new(...).truncate()`，超宽以省略号收尾，全文进 tooltip；位置文字在它之前画，不再被推。消息自己会走（`notice::life`：Info 8 秒、Error 15 秒），日志里留全文。

**验证**：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked`（**8 lib + 1316 bin / 2 ignored**）全过；`src/gui/gui_toolbar_tests.rs::every_configured_tool_draws_a_button` 原来断言 `find` 不画东西，改成「save/undo/redo 不画、find 与 goto 同宽、wrap 也是按钮」。实机（debug，`1000×700`，`tools = goto,find,wrap`）：菜单栏中间出现三个图标（跳行、查找、折行）；`C-s` 之后状态栏是 `1:1 · 6 行　已保存 C:\\Users\\someone\\AppData\\Local\\Temp\\f9\\a.md`，位置在最左没有被挤；再打开一条 110 字符长路径的文件保存，整行仍是一行、右侧 `默认 LF` 与 `UTF-8` 不受影响。release 重建：18,101,760 字节，sha256 `e9ccd6ca37f97b6f7596549cdcf68ecc9890bd9492113a8a8a483835473131f9`（2026-12-03 21:56）。

## 二十五、2026-12-03 那张问「要不要保存」的卡片，现在说清楚会丢什么（`9e8b5e6`）

报告 A36 说关窗口时那张卡片只列文件名，12.5px 的灰字，没有分组、没有图标，标题只有「有未保存的修改」——**一句「关掉窗口会丢掉这几个文件的修改」都没有**。更糟的是它的「保存」：批量保存里只要有一个失败（只读文件、压缩包成员、不是文本），`save_all_dirty` 立刻返回，卡片把窗口关掉，那一个文件的修改就这么没了，而读者不知道是哪一个。

三处一起改：

1. `src/app/ui/unsaved_card.rs`（从 `src/app/ui/overlays.rs` 搬出来的一整块，`overlays.rs` 375 → 309 行）：每行是「圆点 + 名字 + 目录」（`Source::Direct` 取 `path.parent().file_name()`，压缩包成员写「压缩包内」），列表进 `ScrollArea::max_height(260)`，标签多的时候不会把卡片撑出屏幕；关窗口时多一行代价说明「关闭窗口会丢掉这 N 个文件的修改。」，单标签时是「关闭这个标签会丢掉它的修改。」；按钮在窗口态写「全部保存 (S)」而不是「保存」。
2. `src/app/control/save_all.rs`（从 `src/app/control/files.rs` 搬出，`files.rs` 354 → 319 行）：每存完一个就回看 `state.edit.dirty`，还脏就把 `name` 与 `notice_text()` 里的原因拼成「`<名字>` 没有保存：`<原因>`；窗口没有关闭」，以 `notice_error` 报出并返回 `false`。这样失败的文件名一定在屏幕上，窗口也不会自己走掉。
3. `src/app/edit/save.rs` 补一道同类的守卫：`Document::open` 并不读文本，一个还没载入的标签（例如会话恢复后还在等 `pending_load`）模型是空的，此时保存会把真实文件写成 0 字节——和「二进制页保存」是同一种事故。现在 `Data::Text` 为空、`!eof`、磁盘上又有字节、且没有编辑器模型时，拒绝保存并说「这个文件还没读进来，等它载入后再保存」。注意「有编辑器模型」要算已读进来，`Doc::new` 的模型就是全文，否则 `:w` 与 Helix 下 `Ctrl-s` 的既有测试会跟着一起失败（这一版就是这样被测试逮到的）。

**验证**：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked`（**8 lib + 1319 bin / 2 ignored**）全过；新增 `src/gui/gui_unsaved_tests.rs` 三条：批量里有一个写不了的文件时返回 `false`、报 `Error`、报出文件名与「窗口没有关闭」、该标签仍脏、另一个文件内容不动；全都写得进去时返回 `true` 且脏点清掉；没读进来的标签不被写成空文件。实机（debug，`1000×700`，两个不同目录的脏标签）点窗口的 ×：卡片写「关闭窗口会丢掉这 2 个文件的修改。」，下面「• a.md  f9」「• long_file_name_here_for_truncation.md  with_a_long_name」，按钮是「全部保存 (S) 不保存 (D) 取消 (Esc)」。

**同批的门禁记录**：改这个守卫时 `gui_shortcut_tests::control_s_still_saves_in_helix_mode` 与 `gui_tutor_a_tests::chapter_one_saves_the_file_it_came_from` 先红了一次——它们用 `state.edit.editor` 直接摆模型、从不 `load_text_window`，正好是「空窗口但有模型」；把「有模型算已读」补进条件后全绿。这也说明守卫的边界只有一条：**没有模型、窗口又空、磁盘又不是空文件**才是「没读进来」。

**同次的补充（`0adcf35`）**：报告里那种「一个只读文件」与「二进制标签」是两条不同的路，前者 `save` 写盘失败、后者程序自己先拒，各自都要能停住整批并报名字。`src/gui/gui_unsaved_tests.rs` 为此再加一条 `a_read_only_file_stops_the_batch_and_is_named`：夹具 `set_readonly(true)`，`save_all_dirty()` 必须返回 `false`、脏点仍在、notice 里有 `notes.txt`，测完把属性还原（`#[allow(clippy::permissions_set_readonly_false)]` 加注释说明是还原夹具自己的属性，不是给用户文件解锁）。release 内容不变（测试不进二进制），仍是 18,104,832 字节、sha256 `3688abdbef733077825fa5e59cea30003ddfbe2035b9bb701f261304f6caf997`。

## 二十六、2026-12-03 安装器也是这个程序（`c61f2f0`）

报告 A35：`--setup` 那个「安装器」窗口无图标、无卡片、按钮是 egui 默认样式，内容挤在左上角五分之一，**像是另一个程序**。它做的事很小——把 `mount` 列表写进设置文件——但这不构成把它画成别的样子：读者是从主窗口点进来改预设的。

现在的窗口用主窗口那一套：`header` 里用 `theme::paint_chip` 画同一枚 J 标记（34 点、强调色、圆角、`card()` 色的字），标题「预设」17 点、副标题说明「打勾的预设会挂载，取消打勾就卸下；它们不会被复制进程序目录。」；`offers_card` 把预设放进一张 `theme::card()` + `theme::border()` 的卡片（`radius_md` 圆角、14/11 内边距），每行是自绘的 `☑/☐` + 名字 13 点 + 「随程序提供/自己写的」10.5 点 + 说明 11.5 点，行间用 `separator`；`primary` 画一枚 76×26 的强调色按钮（悬停换成 `accent_soft` 底 + `text()` 字），旁边是普通「取消」，右下角小字「写进设置文件的 mount 列表，下次启动生效」。Enter 保存、Esc 取消。整列 520 点宽、水平居中，不再贴左上角。**没有预设时**那张卡片里写「旁边没有预设。把 .conf 放进 exe 旁边的 packs 目录，就会出现在这里。」——空状态也要留在卡片里，而不是让窗口空着。

`src/settings/setup.rs` 145 → 236 行（`use crate::theme;` 要显式加，`crate::*` 不覆盖 `theme`，第一遍就是这样编译失败的）。

**验证**：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked`（**8 lib + 1320 bin / 2 ignored**）全过；debug 起 `--setup` 截图（窗口 1146×911 物理、1:1）确认标记、卡片、强调色按钮、右下小字都在，位置居中；release 重建 18,110,464 字节 sha256 `e8343e757d7226f2260315bf77344074e9400bdccf5646d4407fabdf991bffb3`（2026-12-03 23:13）。

**下一手**：A1（打开文件夹时侧栏两栏压正文）与 A31（最大化/还原漂移 196 px）要先复现再决定改不改；此后是 goal 里 C⑨ 普通模式多光标、D⑪ 跨文件替换。

## 二十七、2026-12-04 设置文件就是设置界面（`b4b6b8f`）

读者两次问「预设这部分为什么还要一个额外界面」「VSCode、Zed 的配置不就是一个能直接改的文件吗，改完立刻生效」。第一次我把机制讲了一遍（packs、profiles、挂载顺序），第二次才意识到问题不在机制：**对一个文本编辑器来说，配置本身就是文本，界面就是它自己的编辑器**。所以不是把那个窗口做漂亮，而是把它删掉。

改法只有三处：

1. **删掉窗口。** `src/settings/setup.rs`（236 行）与 `src/settings/setup_tests.rs` 整个 `git rm`，`src/settings/mod.rs` 去掉 `pub(crate) mod setup;`；`src/main.rs` 里 `--setup` → `setup::run()` 的分支删掉，连带那句因此不再被用到的 `pub(crate) use self::settings::*;`。挂载能力一个字没少：它就是 `settings.conf` 里的一行 `mount = a, b`，脚本走 `--cmd profiles/attach/detach`。
2. **`--setup` 改成打开那个文件。** `src/app/control/startup.rs::startup_path` 里，参数里有 `--setup` 就返回 `crate::settings::path()`，于是它和打开普通文件走同一条路；同时「文件」菜单在「打开文件夹…」下面多一行「打开设置文件…」（`Action::OpenSettings` → `src/app/ui/layers_cmd.rs::open_settings`）。
3. **保存即生效。** `src/app/edit/save.rs` 加 `fn is_settings(path) -> bool`（和 `crate::settings::path()` 比，`save_tests` 有断言）；写盘成功、更新完脏点与 mtime 之后，若写的是这个文件就 `self.reload_settings()` + 状态栏「设置已重新载入」。`reload_settings()`（`layers_cmd.rs`）本来就齐全：重读 `Settings::load()`、重算 `config_values`、`fonts_dirty`/`theme_pending`、`render = None`、逐个标签重算 rule values 与 fold rule，所以字号、主题、挂载、键位全在下一帧生效。

**顺手修掉一个死锁（同一提交）**：实机第一次验证就卡住了——保存设置时报「文件在磁盘上被修改过；再按一次保存将覆盖外部改动」，而**按多少次都还是这一句**。原因是 `save()` 只在警告分支里 `conflicts.remove(&active)`，却不更新 `state.file.mtime`；`watch_external_changes()` 每 500 ms 比一次 `mtime`，一看还是旧的就把标记放回去。于是「第二次保存」永远轮不到——而唯一能刷新 `mtime` 的动作正是被它挡住的那次保存。修法：警告分支把那一次看到的 `modified`/`len` 收进 `state.file`，同一件事实只说一次。回归测试 `src/app/edit/save_tests.rs::a_warning_about_an_outside_change_lets_the_next_save_through`（第一次保存只警告、盘上仍是别人的内容；睡 520 ms 让 watch 再跑一次；第二次保存必须真的写下去）——把修复拿掉这条测试就红，已对过。

**验证**：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked`（**8 lib + 1316 bin / 2 ignored**）全过。实机（debug 与 release 各一遍，`1100×760`）：`--setup` 打开的就是 `%APPDATA%\just-open\settings.conf`（`--cmd tabs` 显示 `*0 clean 默认 C:\\Users\\…\\settings.conf`）；在编辑器里把 `font_size = 13` 改成 20、`Ctrl+S` → 状态栏「设置已重新载入」，窗口里的字随即变大（截图里 25 行、字明显变大）；release 下再改成 21 保存，文件里确为 `font_size = 21` 与 `typography.默认 = 0,21,1`。设置文件测完已用 `%TEMP%\settings.conf.bak`（666 字节）还原。

**文档跟着改**：`docs/architecture.md` 那段「需要一个让人挑的地方」改成「设置是一个文件，不是一个窗口」（并保留挂载的三条语义：不复制文件、顺序有含义、消失的包静默退场）；`docs/invariants.md` 第二十四条从「安装器 —— 真相源：`setup::mount_list`」改成「挂载 —— 真相源：`settings.conf` 的 `mount` 行」。

**教训**：读者说「为什么要额外搞那么多东西」时，先问「这个东西能不能不存在」，而不是「怎么把它做得更好看」。上一版刚花了一小时把这个窗口画成主窗口的样子（`c61f2f0`），下一版就把它删了——那一个小时不是白花的，它证明了这件事只有「不要」这一个正确答案。

## 二十八、2026-12-04 普通键位也能在多处打字（`19de134`）

多光标过去是 hx 的私产：`helix.rs` 的 `Helix::others`，`helix_insert.rs` 的逐光标编辑，`viewer_caret.rs`
与 `viewer_selection.rs` 的绘制，而 `configure/plain/body.rs` 那句
`helix_run::publish(ui.ctx(), key_mode == KeyMode::Helix)` 就是闸门——默认键位一次也没用上那张画好的图。

现在 `src/configure/plain/keys/multi.rs` 把「普通键位的额外光标」存进帧自己的临时数据
（`Id::unique("just-open/multi-cursors")`；`extras` / `write` / `clear` / `publish`），
`helix_run::others` 改成两边合流，于是**绘制零改动**：

- `Ctrl+D`：先选中光标下的词，再一次一个同词（`Doc::word_at`、`Doc::find_within`，预算 8 MB）。
- `Ctrl+点击`：在按下那一帧、`response.contains_pointer()` 时加一个光标；同一点再来一次就取消。
- 打字 / Enter / Backspace / Delete：`each` 把每个光标与主光标一起**自底向上**改，再按「上面改了多长」把落点逐个算回来；主光标用 `Doc::move_caret`，其余写回 `Range::point`。
- `Esc` 或普通点击（`PointerMove::Anchor`）：收回一个光标，和别的编辑器一致。

两个坑值得记：**`Ctrl+D` 必须读每个键自带的 `spelled.command`**，不能只读 `input.modifiers`——测试的
`RawInput` 没有 `ModifiersChanged`，读全局修饰键的话测试里按什么都像没按；而 `input.rs` 的 `Ctrl+A` 那条
用的正是全局修饰键，两边不一致时先怀疑这个。另一处是 350 行预算：`input.rs` 涨到 394 行，把点击那一块
搬进新文件 `configure/plain/pointer.rs`（`PointerMove` 与 `pointer_move` 留在原处，改成 `pub(super)`）。

实机（debug，1000×700）：点击 `two`、`Ctrl+D` 两次 → 三个光标；按 `x` → 三处同时变成 `one x` / `three x` /
`four x` 里的前两处（第二、三行各一个光标），`Ctrl+S` 落盘 23 字节；`Esc` 后按 `y` 只落在主光标处。
门禁：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked` = **8 lib + 1326 bin / 2 ignored**。

**已知遗留**：粘贴仍只走单光标路径；多光标粘贴要按光标切分文本，留给以后。

## 二十九、2026-12-04 跨文件替换：先出计划，再问要不要写（`22b53e3`）

侧栏搜索过去只能找。`src/app/control/folder_search.rs` 走 `Walk::step(6ms)` 分片，`MAX_DEPTH = 12`、
`MAX_FILE_BYTES = 1 MB`、`MAX_HITS = 200`，命中只是 `SearchHit { path, line, text }`——写不回任何文件。

现在搜索框下面多一行替换框（`src/app/ui/sidebar_replace.rs` 的 `sidebar_replace_ui`，仅在 `query` 非空时画，
占 `search_rect.bottom() + 4`、高 26），点「全部替换」**不直接写**：

1. `sidebar_replace::plan_replace` 从 `sidebar.results` 里取 `hit.line > 0` 的路径（文件名命中不算），
   `Matcher::new(&query, self.find_options())` 失败就 `notice_error("搜索式有误：{error}")`；
   脏标签集合来自 `self.state[i].edit.dirty` 与 `doc.source()` 的 `Source::Direct(path)`。
2. `folder_replace::plan(paths, matcher, with, busy) -> Plan` 只读数：按序去重、`busy` 命中推
   `skipped.push((path, "有未保存的改动"))`、`binary` 跳过、`MAX_FILES = 200` 越界置 `truncated`；
   `Plan::files()` / `places()` / `sample()`（前 4 个 `(&Path, usize)`）供卡片用。
3. `replace_card`（`egui::Modal`，`Id::unique("replace-modal")`）把「N 个文件里的 M 处」与逐文件计数摊开，
   超过 200 文件报红字，跳过的文件点名，下注**「写入后不能整体撤销；打开着且有未保存改动的文件已跳过」**。
   确认才 `Pending::plan.commit() -> (usize, Vec<(PathBuf, String)>)`，成功后重开这次搜索
   （`sidebar.set_options(...)` + `sidebar.restart_search()`），否则结果会陈旧。

三条当初列在 `docs/roadmap.md` 的难点，答案分别是：确认靠这张卡片；撤销做不到（undo 仍是单文档 `Doc`
会话），所以明说不做并把脏文件跳过；编码靠 `crate::encoding::decode` / `encode(&text, label)` 逐个保原样。

顺带补的两个洞：

- `folder_search::visit` 原来 `str::from_utf8(&bytes)` 失败就 `return`，于是**页面上看得见的 GBK 文件搜不到、
  替换也够不着**；改成 `crate::encoding::decode` 后看 `binary` 才跳过。测试
  `a_gbk_file_is_searched_and_a_binary_file_is_not`（GBK 命中、4 KB 全零 `blob.bin` 不算文本）。
- `Matcher::ranges` 原来是「整段小写再 `find`」，返回的是**小写副本**的偏移，`İ` 这类会切进字符中间；
  现在敏感走 `text[from..].starts_with(&self.needle)`，不敏感走 `ends_ignoring_case`（逐字符 `to_lowercase`
  比对、`at += character.len_utf8()`），步进一字符用 `char::len_utf8`。测试
  `ranges_point_into_the_text_that_was_searched`。

实机（debug，`%TEMP%\f13` 三个文件：UTF-8 `a.txt`、GBK `c.txt`、4 KB 全零 `blob.bin`）：搜 `needle` 报
「2 处匹配 · 2 个文件」并列出 `c.txt:1 中文 needle 结尾`（GBK 修复前这一条根本不出现）；替换成 `pin` 的卡片写
「把 2 个文件里的 2 处「needle」换成「pin」· a.txt：1 处 · c.txt：1 处」；确认后盘上 `a.txt` 变
`pin one\nkeep this\n`，`c.txt` 仍是 **GBK 字节** `b'\xd6\xd0\xce\xc4 pin \xbd\xe1\xce\xb2\n'`，`blob.bin` 一字未动。
门禁：`cargo fmt --check`、clippy `-D warnings`、`cargo test --locked` = **8 lib + 1333 bin / 2 ignored**。

**已知遗留**：替换不可整体撤销（卡片已声明）；一次最多 200 个文件；替换只按字面匹配，没有正则。

## 三十、2026-12-04 一个开关只有一种写法，一个弹窗说清它是谁的（`0ce9071`）

报告 §A 里三条是同一类毛病：读者要在一个菜单里重新学习同一种状态怎么写，以及两块都像「设置」的界面
谁管谁。

**一、开关只用一种写法（A9）。** `src/app/ui/menu_view.rs` 原来三种：`自动换行` 把标签改成
「关闭自动换行」；`大文件自动载入`、`全屏`、`永远置顶` 在右列写「开/关」；`侧边栏` 什么都不写。现在统一为
`fn tick(glyph: Glyph, on: bool) -> Glyph`——左槽一枚 `Glyph::Check`，右列留空，标签永不改字。
互斥选择（主题、键位）仍是右列 `●`：那是「选一个」，不是「开/关」，两件事不该长得一样。

**二、`跟随文件类型` 原来永远勾不上，点了也没反应（A22/A23）。** 两个成因叠在一起：

- 判定「是否跟随」原来看**本标签有没有 stored pick**。但 `switch_config` 每次落地都写
  `state.file.edit_config`（`src/app/ui/status.rs:120`），于是每个标签看起来都是手选的，那一行永远不出现。
  现在的口径是**这个后缀有没有记住的选择**：`suffix.as_deref().and_then(|s| self.settings.config_for.get(s))`，
  `following = remembered.is_none()`。
- 点它原来只 `settings.config_for.remove(suffix)`，而标签自己的 `edit_config` 仍压过映射，所以点了毫无变化。
  现在 `None` 分支把 `edit_config` / `view_config` 都清成 `None`，再 `self.resolved_config()` 重新解析一次。

那一行改成常驻：勾上时提示「「{kept}」是这个后缀记住的选择；点这一行交还给它」，否则
「按后缀自动选，现在是「{name}」；点上面任一行改为手选」——两句话就是在说谁盖过谁。

**三、两屏都说自己是谁。** 参数区抬头 `配置参数` → `只作用于「{name}」`，并在网格下面加一行
`排版…（全部文件类型）`：家族、字号、折行、亮度只在那一个面板里改，而且写全部文件类型。读者不用再猜
「弹窗里的字号」和「视图→排版…」是不是同一个值。（**已作废**：那个面板与这一行入口后来一起删了，
字号/字体/折行搬去视图菜单三行、亮度进配置浮窗，见上面「现行 release」里 `8b83b35` 那条。）

**四、排版面板曾被还开着的菜单压住。** 门刚接上时点「排版…」只看见一张空页面：菜单的 `show_config` 这一帧
仍是 true，`egui` 的 `Area` 画在 `Modal` 之上。加 `opened_sheet` 标志，收尾改
`pick.is_none() && !opened_sheet && !escaped && !clicked_out`。

门禁：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked`
= 8 lib + 1334 bin / 2 ignored。测试 `the_view_menu_states_a_toggle_one_way` 断言
`"关闭自动换行"` / `"开"` / `"关"` 不再作为行标签出现。

实机四条（debug，夹具 `# 一 / 正文 / ## 二 / 更多`）：视图菜单里四行各带勾且无开/关字；弹窗显示
`✓ 跟随文件类型` 与「按后缀自动选，现在是「Markdown」」；点 `只读` 后徽标变「只读 编辑」、
`settings.conf` 多出 `config_for.md = 只读`；再点那一行，徽标回 `Markdown`、`config_for.md` 消失。

### 控制通道不再说谎（`009a75b` + `41341f8`）

测试报告里「能跑但说谎」这一簇（§N 六条、§C 二十一条）都是同一个形状：命令做了事、答复却描述成另一件事。
两笔提交把它们按源头分开修：`009a75b` 管"宿主拿不到"的部分，`41341f8` 管"答复在骗人"的部分。

**宿主那一半。** `src/mcp/mcp.rs` 的 `tool_specs()` 以前把所有参数名都塞进 `required`，于是 `read 10` 这种合法调用会被按 schema 校验的宿主拒掉；现在 `OPTIONAL`（`to`/`count`/`key`/`value`）只进描述不进 `required`。`--cmd` 早就有、MCP 却没有的三条命令补成工具：`settings_get`、`outline_on`、`outline_off`；`typography` 从"一个字符串参数"改成 `key` + `value` 两个可省参数。`justopen://tabs` 返回 `{"tabs":[…]}`（与 `matches` 一致）。`open` 不存在的路径以前报成功并开一个空标签，现在先查存在性、报「没有这个文件：path」。退出码以前取决于最新一条通知的级别（`history` 里最新是 `error` 就 exit 1），现在抽成 `src/control.rs::exit_code(answer)`：只有答复以 `error:` 开头才算失败——`history` 行里的 `error` 是数据，不是运行结果。

**答复那一半。** 三个新做法：

1. `Command::Usage(String)`。以前"动词对、参数错"一律落进 `Unknown`，答复是「不认识这条命令：read 0」，把人指向拼写；现在每个臂自己给出该怎么写：`error: read 的行号从 1 起：read 10 20`、`error: typography 需要一个键和一个数字：typography body 14`。`config` 不带参数也从 `Unknown` 变成**查询**（返回当前配置名），和 `syntax` 早就有的做法一致。
2. `status` 变成制表符字段行。以前是一条混着字面 TAB 与 ` · ` 的句子，且不报换行符；现在 `src/app/ui/status_place.rs::status_row()` 先拼 `status`、位置、`N 行`、`LF|CRLF`、编码、`N B`，再在**模型字节与磁盘字节不同**时补一个 `磁盘 N B`（`disk_bytes_differ()`）——GBK 文件读成 `31 B 磁盘 24 B`，CRLF 文件 `4 B 磁盘 6 B`，同一个字段不再有两个含义。拆段靠 `push_parts()`：先按 `"  ·  "` 再按 `" · "` 切，所以原来的排版不必重写。
3. `goto` 夹到真实行数里并说出来：`goto 99` → `line 3（99 超出 1–3 行）`；`view` 在非文本标签上不再重复上一帧，而是 `error: 这个标签不是文本，view 没有内容；用 tabs 或 status 看它是什么`（`active_has_text()` 守卫）。空态也一并说中文：`0\t没有预设`、`0\t没有语法包`、`0\t没有导入的包`；`packs` 的每行改成 `<名字>\t<路径>\tN 个预设，M 个语法` 并补上尾换行。

**`places.txt` 三条**（`src/app/view/places.rs::one_spelling`）：同一个文件从对话框来是 `C:\a.txt`、从命令行来是 `D:/a.txt`，以前记两条；现在 Windows 一律 `\`，`get`/`folds`/`record` 三个入口都先归一，同一文件只留一条，光标在起点且没有折叠的条目**不写**（那条 `0\t0` 记录什么也没说）。

另外 `settings` 现在会附一段 `# 来自预设：` 注释，逐行写 `<键> 来自 <预设>`——挂载层给的值以前只有 `settings get` 才说得清来自哪里。

门禁：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked`
= 8 lib + 1344 bin / 2 ignored。新测试：`only_a_refusal_is_a_failed_run`、
`an_optional_argument_is_described_but_not_demanded`、`the_channel_commands_only_mcp_knew_are_now_tools`、
`opening_a_missing_path_is_refused_and_opens_nothing`、`a_bad_argument_says_how_the_verb_is_spelled`、
`status_is_fields_a_script_can_split`、`a_goto_past_the_end_says_where_it_stopped`、
`a_view_of_a_tab_with_no_text_is_a_refusal`、`one_file_spelled_two_ways_is_one_entry`、
`a_place_at_the_start_is_not_written_down`。

实机（debug，夹具是一份 GBK 文本、一个 4 KB 全零的 `blob.bin`、一份 CRLF 文本）：

| 命令 | 答复 |
|---|---|
| `status`（GBK 文本） | `status	1:1	3 行	LF	GBK	31 B	磁盘 24 B` |
| `status`（二进制标签） | `status	二进制	标签 2	4096 B` |
| `view`（二进制标签） | `error: 这个标签不是文本，view 没有内容；用 tabs 或 status 看它是什么` |
| `goto 99` | `line 3（99 超出 1–3 行）` |
| `goto 0` | `line 1（0 超出 1–3 行）` |
| `typography body` | `error: typography 需要一个键和一个数字：typography body 14` |
| `config` | `默认` |
| `packs` | `0	没有导入的包` |
| `read 2 2` | `第二行`（带尾换行，与文档一致） |

**顺带一条构建教训**：`%TEMP%\jo-build` 被中断过一次之后会出现
`couldn't find file ...\jo-build\release\build\serde_core-*\out\private.rs` 这类错误——增量目录里的 build script 产物没了，
重跑也不会补。整目录删掉重编即可（`rm -rf "$TEMP/jo-build"` 后约 5 分钟）。

### 排版面板的两枚按钮，和一份逐条复核（`75e1083`）

测试报告里 §A 的十一条观感与 §B 的八条功能，多数写在一个更早的构建上；它们其后被别的修复合上了，
但报告没有跟着动，读起来像是「还坏着」。这一轮做了两件事。

**改的。** 排版面板的字号 `−`/`+` 原来是 `ui.button("−")` —— 目标就是那 12 点字形，而且两个按钮会随
中间的两位数变宽而左右挪。现在改用 `src/app/ui/menu_syntax.rs::step_button`（顺手把它从 `fn` 提成
`pub(crate) fn`）：24×22 的目标、悬停铺一块色底、到 10/28 时那一端变灰不再响应；数字单独占 18 点宽，
所以按钮不动。亮度那一行也在 `−` `+` 之后补了 `−20–20`，一个没有刻度的步进器说不出"两下是多少"。
实机截图（`%TEMP%\f17\doc.md`，含链接、图片、两级标题）确认：链接是蓝字带下划线（A2）、图片块正常
渲染（B5 说的是标签条上那条紫色小条，此处是正文里的图），排版面板的四个角都在（A11/A12）。

**复核的。** `docs/user-test-report.md` 末尾加了一张「附录 D」表，逐条写现状与证据，只在有证据时才说
「已修」，并给出提交号或代码位置：A2/A3 `8db071e`、A6 `9c0116e`、A10/A24 `68c2cbb`、A17 `ca5a739`、
A25 `5fa1673`、B5 `cca6899`、B14 `e44fe41`、B45 `d9227db`、B50 `442a3d5`、A11/A12 `75e1083`；
A9/A22/A23 是 `0ce9071`，A34 的命名早已落地（预设 / 主题包 / 包）。仍开着、且这一轮不动的三条写在表末：
**A26**（二进制页没有"换到十六进制"的入口）、**A31**（最大化后漂移 196 px，本轮未复现）、**A13/A15/A16**
（暗色层级，属配色，需要逐处看截图）。

优先级表（9.2 节）里那几条也直接在格子里追上了一句「已修 + 提交号」，省得读者再翻代码确认。

门禁：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked`
= 8 lib + 1344 bin / 2 ignored。

### 归档与十六进制：两条老清单项的实机收口

主线清单的 ⑭（容器列表双击进成员）与 ⑮（二进制/十六进制）在代码里其实已经落地，但一直是"测试绿、没人看过"。
这一轮用 release 二进制（`2e0e451e…`）核了一遍：

- `pack.zip`（内含 `inner.txt` 与 `data.csv`）打开后列 `data.csv · 8 B`、`inner.txt · 20 B`，状态栏「压缩包 · 2 项 · 236 B」；
  双击 `inner.txt` 进成员标签，徽标 `只读`，正文 `第一行 / 第二行`，状态栏 `只读 · 标签 2 · UTF-8 · 20 B 只读 LF`。
  成员是 `Source::Indirect`，所以永远只读、`save` 拒绝——这是设计，不是缺陷。
- `blob.bin`（4 KB 全零）是二进制页：「这个文件看起来是二进制文件」+ 大小 + 两扇门。
  点「十六进制查看」后立刻换成十六进制配置：偏移 / 十六进制 / ASCII 三列，徽标 `十六进制 只读`。

同时 `本项目.md` 的两处产品声明改了：`不是什么` 表里删掉「二进制 / 十六进制视图」与「Office / PDF / 图片 / 归档浏览」
两行（改成「Office / PDF 编辑」与「在应用内解压、改写归档」两条仍是真的边界），`八、明确不做` 的第 1、2 条同步改写，
开头那句"注"补上二进制、图片、zip 的现状。`docs/user-test-report.md` 附录 D 里 A26 从「未做」改成 `f6ff49d`。

## 三十一、2026-12-04 控制表与解析器互相钉住（`d877e88`）

`docs/control.md` 是脚本作者唯一会读的东西，而它此前没有任何东西钉住：动词改名、文档漏改，
都要等别人踩到 `error: 不认识这条命令` 才发现。这一轮加了一条测试，把表钉在解析器上。

- `src/control_tests.rs::every_documented_command_is_one_the_parser_knows`：读 `docs/control.md`
  的「命令」表，逐行取第一个反引号里的动词，要求 `Command::parse` 认识它——`Usage` 也算认识，
  那是「词对、写法不对」；再读「实测输出」区里每条 `$ just-open --cmd …`，要求同样解析得了。
  动词是否被认识，用「裸动词 + 一到三个参数」去试，任一形态不像 `Unknown` 就算认识，所以
  不需要在测试里再抄一份动词表。
- **验证它不是空测试**：往表里临时塞一行 `| \`nonsense\` | … |`，测试红在
  `control.md documents \`nonsense\`, which the parser rejects`；删掉即绿。
- 答复*格式*没有在这里重复钉，它由旁边的行为测试守着（`status` 的字段行、`goto` 的夹行文案、
  无文本标签拒绝 `view`、只有 `error:` 才是失败退出码）。
- `docs/control.md` 在命令表末尾加了一段话，把这个契约写给读者看。
- 只动测试与文档，**release 未变**（仍是 18,149,888 字节 / `2e0e451e…`）；门禁 8 lib + 1345 bin、2 ignored。

## 三十二、2026-12-04 最终核对：报告 65 条与最初规划逐条交代（`385b553` + `fe6e857`）

读者问「确保该完成的已完成」。这一轮不新增发现，只把当初每一条的状态钉死，判据是源码与提交，
不认记忆。完整表在 `docs/user-test-report.md` 的**附录 E**，这里只记工程上改变的东西。

- **`Settings::set` 从 `bool` 改成 `Result<(), Unset>`**（`src/settings/settings_keys.rs`）：
  `Unset::Unknown` 是「这个 build 没有这个键」，`Unset::Value` 是「键在、值不能用」。设置文件
  的加载器（`src/text/layers.rs`，profile 挂载）仍然两种情况都忽略——文件可能来自别的版本；
  `op_setting` 则分开作答，并给四个键补范围提示（`brightness` -20..20、`font_size` 6..96、
  `tab_width` 1..16、`renderer` auto/glow/wgpu/software）。`font_size` 顺带加了范围检查。
- **两处相邻的沉默一并堵上**：`font_file` 指向不存在的文件时 `error: 没有这个字体文件：…`，
  不再写进一个永远用不上的路径；`font_size` 在某配置自带 `typography.*` 字号时，答复改写成
  「font_size = 20（这个配置自己的字号是 13，界面仍按它画；改字号请用 typography <配置> size <数>）」
  —— 这正是 B47 抱怨的那种「报了成功而画面没变」。
- 测试：`a_refusal_says_whether_the_key_or_the_value_was_wrong`（settings）、
  `a_bad_value_is_not_reported_as_a_missing_setting`、`a_shadowed_font_size_says_what_still_draws`
  （控制层）。实机复核（release）：四条命令依次回 `这个值不能用：brightness = 50（-20 到 20）`
  / `没有这个设置：no_such_key` / `没有这个字体文件：C:/no/such.ttf` /
  `font_size = 20（这个配置自己的字号是 13，…）`，退出码 1/1/1/0。
- **`本项目.md` 的欠账**：`:161` 曾承诺「可以为某类文件配置外部程序」，从未实现，而
  `docs/roadmap.md` 七早已写明那句应当删掉。现改成「二进制与归档（只读）」一节（写实际的
  图片/zip/pdf-hex 行为），并明确「不做外部接管」；八、明确不做新增「分屏 / 双栏」与
  「外部程序接管」两条。
- **报告的结论**：65 条里 61 条已修（各有提交号或判据），2 条按设计如此（B9 选区保留、B12 卡片
  不可点，都对齐 hx），2 条留待下一轮并写明理由（**B32** 原生对话框阻塞控制通道、**B10** 缺
  `z` 折叠前缀）。规划里除「Markdown 方言二/三档（有意停在一档）」外全部完成。
- 门禁 8 lib + 1348 bin、2 ignored；release 重建后核过 sha256（见上）。

## 三十三、2026-12-04 「后缀」其实是「扩展名」，而且只取最后一段（`d39c84f`）

这一节只为一件小事：`config_for.<x>` / `syntax.<x>` / `rule.<x>.<参数>` 里的 `<x>` 到底是什么。

- **它是文件名的最后一段扩展名，小写，且文件必须有扩展名**。`src/types/document.rs:77-80` 是
  `path.extension().and_then(to_str).map(|ext| Ty::Suffix(ext.to_ascii_lowercase()))`，没有扩展名
  就落回 `Ty::from(kind)`，于是 `src/app/view/render.rs:151` 的 `suffix_of()` 返回 `None`——三个键
  都够不着 `Makefile`、`.gitignore` 这类文件。
- **曾经的谎言**：`rule.` 分支用 `rsplit_once('.')`，所以 `rule.tar.gz.size` 写得进去
  （`settings_tests.rs` 里还专门有一条测试说「带点的后缀保留点」），可 `x.tar.gz` 的扩展名是 `gz`，
  这条记录存着、读得回来、永不生效，也不报错。`config_for.tar.gz`、`syntax.min.js` 同理。
- **现在的答案**：`Settings::set` 新增 `Unset::Dotted`，这三种键一旦扩展名带句点就拒绝，命令通道
  回 `扩展名里不能再有句点：rule.tar.gz.size（这里说「扩展名」指文件名的最后一段，x.tar.gz 是 gz）；想给这种文件用就写 rule.gz.size`
  ——拒绝也要给出口，因为键没拼错，它只是指了一个不存在的东西。
- **措辞统一**：菜单提示「这个扩展名记住的选择」「按扩展名自动选」、语法卡的「留空：按扩展名自动识别」、
  `syntax` 命令的「这个标签没有扩展名，无法指定语法」、`docs/control.md` 的 `syntax` 行与
  `rule.<扩展名>.<参数>` 段落，全部改用「扩展名」。
- **测试**：`a_key_may_not_spell_a_suffix_with_a_dot_in_it`（三种键都拒绝、什么都没写进去、单段写法
  照样能写、`typography.默认` 不受影响）；原来那条「带点的后缀保留点」的断言删掉。
- 门禁 8 lib + 1349 bin / 2 ignored；实机（release）四条：`rule.tar.gz.size` 与 `config_for.tar.gz`
  与 `syntax.min.js` 都被拒并给出建议，`rule.gz.size = 11` 正常写入。

### 一个插入符，一套节拍（`6741f4b`）

- **症状**：同一个窗口里，Markdown 文件的插入符按半秒亮、半秒暗地闪，`note.txt` 这类普通配置的插入符
  却一直亮着。用户 (m32564)：「Markdown 配置的你修了，别的配置的都要啊，我刚才就默认配置怎么没有闪烁呢」。
- **根因**：节拍只写在 `configure/markdown/page.rs` 的 `Page.woken` 里；`app/view/viewer_caret.rs` 画插入符时
  没有时间概念，画一次就一直亮。
- **做法**：新文件 `src/app/view/caret_blink.rs` 收起唯一的一份——`BEAT = 0.53`、`blink(since) -> (bool, f64)`、
  `Woken { at: Cell<usize>, time: Cell<Option<f64>> }`（用 `Cell` 是因为插入符是在 `&ViewSettings` 上画的，
  画的那一帧还要有权记下「我刚把插入符叫醒」）、`Woken::beat(now, at, typed) -> (bool, Duration)`。
  每个标签自带一枚 `Woken`（`TabView.caret_woken`），所以一个标签的按键不会叫醒另一个标签的插入符。
  `ViewSettings` 多一个 `woken: Option<&Woken>`；`configure/plain/body.rs` 传 `Some(&state.view.caret_woken)`；
  `viewer_caret.rs` 只在 `settings.caret && lit` 时画，并按 `left` 请求下一帧。
  Markdown 页保留自己的 `woken`（它的插入符贴在自己的投影上），只把 `blink` 改成转调
  `crate::app::view::caret_blink::blink`——一份常量，两处调用，不会再各自漂移。
- **失焦**：`ui.input(|i| i.focused)` 为假时常亮且不请求帧，空闲时 CPU 不会被节拍拉起。
- **验证**：release 二进制、`note.txt` 点进正文后连拍两帧差分，`x 74–78, y 90–111` 共 105 px 变化（插入符在闪）；
  Markdown 页另用临时 `eprintln` 确认 `shown` 逐帧 true/false 交替、`rect = [306,106.1]–[307.5,136.6]`，
  连续四张截图里两张该列 34 行深色像素、两张 0 行。截图采样本身很慢（两次间隔 17–50 秒），
  碰巧同相会看不出差别，判定要靠「同一列有没有像素」而不是「一次差分」。
- **门禁**：8 lib + 1352 bin / 2 ignored；`cargo fmt --check`、`clippy -D warnings` 干净。

## 三十四、2026-12-04 十六进制页按字节选（`8242615`）

- 症状：在一排 dump 上按下拖动，偏移列、十六进制列、字符列**一起**变成选区。根因不是本页的代码：
  一行是三段 `egui::Label`，而 egui 0.37 的标签默认可选（`selectable_labels`），一次拖动把三段当成
  同一段文本的选区。单元选错了——这里的一行是十六个字节，不是一个字符串。
- 做法：`src/configure/hex.rs` 的 `draw` 先 `ui.style_mut().interaction.selectable_labels = false`，
  改为一整块 `allocate_exact_size(...).Sense::click_and_drag()` 自己画文本：
  按下定锚点、拖动移远端、单击选一个字节；`C-c` 把选中的字节按 dump 的写法（`7f 01 af`）复制走。
- 一处算术两处用：`src/configure/hex_select.rs` 的 `Metrics`（`hex_start`/`ascii_start`/`hex_cell`/
  `ascii_cell`，字符宽由 `layout_no_wrap("0000")/4` 得）与 `byte_at` 同时给色带和命中测试；色带只画在
  十六进制对和它对应的那个字符格上，偏移列永不着色。`offset_digits`/`row_parts`/`printable` 也搬进这个
  新文件（原 `hex.rs` 415 → 257 行，`hex_select.rs` 187 行，都在 350 以内）。
- 测试：`a_hex_cell_steps_three_characters_and_jumps_the_half_gap`、
  `a_press_lands_on_the_byte_under_it_in_either_column`（十六进制格→字节 5、字符格→字节 35、偏移列→该行首字节 16）、
  `a_press_past_the_last_byte_stays_on_it`（20 字节时第 2 行远端仍是 19，不是 31）。
- 实机：`%TEMP%\f18\blob.bin`（64 字节）切到十六进制配置后从字节 2 拖到 9，色带只覆盖
  `11 18 1f 26 2d 34 3b` 与字符列的 `. . . & - 4 ;`，偏移列 `00000000` 干净。
- 门禁：8 lib + 1356 bin / 2 ignored；`cargo fmt --check`、`clippy -D warnings` 干净。

### 顺带钉住一条搜索：正则可以跨行
`src/configure/plain/keys/helix_search_tests.rs` 新增 `a_pattern_may_match_across_a_line_break`：`aa\nbb\n`
里 `a\nb` 命中 `(1,4)`（光标的一字符选区到 1 为止，所以从 2 起扫、这次靠回绕拿到），`b\n` 从选区外
直接命中 `(4,6)`。即 `/` 搜的是整个缓冲区而不是一行——「跨行查找」在实现层面是好的（`8242615` 之后
的另一提交 `test:` 只加了这个测试）。

### helix 模式的键位不再漏进窗口快捷键（`c1c2259`）
读者在 helix 模式下按 `C-z` 撤销、`C-w` 关标签、`C-o` 弹打开文件，并说"helix 键位就是相比常规键位
所有的都是自己定义"。根因是 `src/app/ui/actions.rs` 把窗口的整行 Ctrl 键接在 hx 后面，再用
`helix_owns` 名单去挖洞；名单不全会漏。现在 helix 模式下那条闭包整行关掉，`helix_owns.{rs,_tests.rs}`
删除，hx 自己的 Ctrl 键由 `helix_chords.rs`（`C-a/C-x` 加减、`C-o/C-i` 跳转、`C-s` 存位置、`C-c` 注释）
与 `helix_page.rs`（`C-b/C-f/C-u/C-d`）各自实现，本来就不经过那条闭包。
顺带两处对照 hx 的偏离：`G` 在 hx 里是实验性的 `Debug`、什么都不做，末行是 `ge`，且 `ge` 落在
"最后一行有字的行"的行首（`helix_motion.rs::last_line_start`）；`f/F/t/T` 不受行尾限制（`find`
里原来有一句 `if is_eol(ch) { break; }`，删掉）。Space 与 `g` 两张前缀卡也按 hx 的行重排：没有保存行
（hx 的 `Space w` 是窗口菜单），`g` 卡把 `G` 换成 `e`。
另修"视觉与实际分家"：鼠标按下只动缓冲区 caret、页面仍画旧选区，于是点完看不到光标动。
`src/configure/plain/pointer.rs` 三处入口改走 `helix_state::place_pointer`/`place_span`，
用例 `src/gui/gui_pointer_truth_tests.rs`。门禁 8 lib + 1359 bin / 2 ignored。

## 三十五、2026-12-04 再补两枚 hx 的键：滚一行、回到上次改动（`a9831f5`）

用户点名「继续推进 helix」，我挑了两处 hx 有、这里没有、又不依赖语言服务器与分屏的键，先做掉：

- `Ctrl-e` / `Ctrl-y`（hx 的 `scroll_down` / `scroll_up`）：滚一行，光标不动。它不能像指针拖动那样
  自己算偏移——只有画正文的那一帧知道行高。所以 `helix_chords.rs` 只记「要滚几行」（`Chords::scroll`），
  `helix_run.rs` 把它交给 `viewer_scroll::ask`，`viewer.rs` 在输入那一遍之后
  `scroll = outcome.applied.scroll + viewer_scroll::take(ui.ctx(), row_h)`。第一次写错在滚轮之前
  取请求，于是同一帧里请求还没被写下（测试 `0 -> 0` 抓住）；挪到输入之后才对。
- `g.`（hx 的 `goto_last_modification`）：塌到上次改动的起点。翻译器记 `Helix::last_change`——
  `Step::Insert` 记插入点、普通模式下任何改动的步进记 `before`；`Pending::Goto` 的 `'.'` 分支给出
  `Step::LastChange`。这里有个真冲突：`. ` 本来是「重复上次插入」，前缀还挂着时它会抢先，
  于是 `g.` 变成了再插一遍。修法是那条分支加 `&& state.pending_text().is_none()`——hx 里前缀优先。

同批改的两处口径（`docs/helix-parity.md` 已同步）：Ctrl 行对照表补 `C-e`/`C-y` 一行；「`g.` 要
线性撤销记不住」那句删掉，换成已实现的说明。

门禁 8 lib + 1361 bin / 2 ignored。行数预算踩了四个文件（`viewer.rs` 352、`helix.rs` 355、
`helix_run.rs` 359、`gui_helix_tests.rs` 371），按接缝拆成 `helix_pending.rs`（`Pending` 枚举）与
`helix_run_chords.rs`（bump/jump/save_selection/comment/scroll 的执行），两条新测试挪进
`gui_chord_tests.rs`；`viewer.rs` 把行高换算并进 `viewer_scroll::take(ctx, row_h)`。

## 三十六、2026-12-04 滚动在视图模式里，`G` 要带计数（`7bc7c34`）

上一版把 `Ctrl-e` / `Ctrl-y` 接成 `scroll_down` / `scroll_up`，这是错的：hx 的官方 keymap
里 `C-e` 只出现在 Prompt 段（移到提示行尾），正常模式的滚动归**视图模式** `z`（粘住的一版是
`Z`）。同一份 keymap 还说明 `G` 是 `goto_line`，**前面必须有计数**——裸 `G` 什么都不做（实测
在 hx 25.07.1 上确实无动作），所以上一版把 `G` 整条删掉时连带废掉了 `<n>G`，也废错了。

现在的样子：

- `z j` / `z k` → `Pending::View` → `Step::ScrollView(±1)`，在 `helix_run.rs` 的分派处直接
  交给 `viewer_scroll::ask`，不进 `apply`（文档不动，只有窗口动）；`z c/t/b/m` 是 hx 的四个
  对齐命令，目前吞掉不做，绝不落到某个移动键上。
- `2G` 跳第 2 行，裸 `G` 停在原地。
- `Chords::scroll` 字段与 `Key::E`/`Key::Y` 两行一并删除，`helix_run_chords.rs` 里那段执行也删了。

测试：`helix_tests.rs::ge_is_the_last_line_and_g_needs_its_count`（`2G` → 第 2 行、裸 `G` 不动）、
`gui_chord_tests.rs::view_mode_scrolls_a_row_and_leaves_the_caret`（`z j` 让 `edit_offset` 变大、
`caret == 0`，`z k` 回到原位）。门禁 8 lib + 1361 bin / 2 ignored。

## 三十七、源码条坐在页面左边，中间那条线能拖（`2214fc4`）

「对照」原来只把源码贴在右边，页面自己还占满宽；这一版按用户的话改成「左文字右渲染，中间分界线可拖」。

- `src/app/view/companion.rs`：`SHARE = 0.42` / `MIN_WIDTH = 260` / `MAX_WIDTH = 520` / `MAX_LINES = 4000`，
  `width_from(total, picked)` 让读者拖出来的宽度说了算（但仍夹在 260..=min(520, total*0.7)），
  `line_starts` 与 `show` 负责行号槽、等宽文本、`ScrollArea::id_salt("source-companion")`、超 4000 行时的截断说明，
  以及「点在哪一行就返回哪一行的首字节」。
- `src/configure/markdown_compare.rs`：`DIVIDER = 7.0`；`source_column` 先用
  `ui.allocate_exact_size(vec2(width, avail_h.max(400.0)), Sense::hover())` 占位再 `new_child`
  （不占位页面会压在源码上，这是踩过的坑）；`draw_divider` 把句柄放进
  `egui::Area::new(...).order(egui::Order::Foreground)`，拖动改 `compare_width`。
- `src/configure/markdown/mod.rs` 到 363 行超了预算，把「取本帧要画的字节」抽成
  `src/configure/markdown/source_text.rs::page_text(view, ui)`，模组回到 344 行。
- 实机口径（这台机器 DPI 2）：`物理 = 逻辑 × 2`、`截图图像 = 物理 × imageScale(0.6364)`，
  于是 `逻辑 = 图像 / 0.6364 / 2`。我先按 `origin + 图像/0.6364` 算，落点偏右 36 点，
  每次都点进页面而不是分隔线——**这是「分隔条拖不动」的真正原因，不是代码没生效**。
  用逐帧日志打出 `rect=[[466.9 82.0] - [473.9 660.0]]` 才对上。
- 顺带一条工具教训：python 改文件时 `str.replace` 不匹配也会「成功」，**必须先 `assert` 再替换**。

## 三十八、源码栏能写，页面跟着走（2026-12-05）

`45a299f feat: follow the page with the source column`（在 `950214d` 之上）。

- **跟随与对位**：`markdown_compare::follow_row(editor, edge)` 在页面画完之后（`source_column`
  是在页面之前画的，所以用的是**上一帧**的 `self.page.rects()`）找出第一个 `rect.bottom() > 条目顶边`
  的 `Drawn`，取 `drawn.run.source.start` → `editor.line_col(..).0` 得行号，把 `side.offset`
  设成 `row as f32 * text_util::row_height(12.0)`，并把该行的 `index_of(row,0)..index_of(row+1,0)`
  作为**单元素 `matches`** 传给 `ViewSettings`——于是那一行被画成「当前命中」的色带。
- **只在页面动了才搬**：`MarkdownRender::compare_follow_row: Option<usize>` 记住上次对到哪一行，
  行号没变就不动 `side.offset`，所以读者自己用滚轮滚左边时不会被下一帧拽回原位。
- **可编辑（`950214d`）**：`src/app/edit/pane.rs` 的 `Pane` 就是「第二个文本面的全部缓存」——
  `offset`/`x_offset`/`rows`/`wrap_cache`/`wrap_width`/`wrap_pin`/`folds`/`syntax`/`row_width`/`brackets`/`followed`。
  `TabView.side: Option<Box<Pane>>` 在第一次打开对照时建；`configure::View` 多 `editor`（本标签的活缓冲）
  与 `side` 两个字段，`renderer.rs` 用一次 `state.get_mut(index)` 拆出 `edit.editor` 与 `view.side`
  交给渲染器（两个 `&mut` 都从同一个 `state` 里拿，不然借用冲突）。`source_column` 用共享的
  `viewer::view(&mut side_ui, editor, SOURCE_SURFACE, &mut settings)` 画，`editable: true` 收键，
  `outcome.changed` 时置 `view.edited = true`——页面读的是同一份 `Doc`，所以不会出现两份文本。
- **实测**（release，`%TEMP%\f30\doc.md` 80 行）：开对照后左源码 1–32 行 + 右渲染页 + 中间竖线；
  在页面上滚一轮，页面从「第 1 节 第 1 段」滚到「第 1 节 第 4 段」，左侧同时把第 9 行顶上来并
  给那条色带；点进源码第 1 行打 `XY`，右侧标题当帧变成 `XY## 第 1 节的标题`，状态栏转 `未保存`。
- **代价与已知限制**：源码栏现在是**只读语义之外的普通文本面**，用的是普通键位（helix 键只在页面那侧）；
  没有对位双向联动（页面 → 源码单向）；debug 构建里页面左上角会出现 egui 自己的 `Unaligned` 提示
  （`Ui::new_child` 的调试绘制，release 不画，已确认）。

## 三十九、源码栏跟着走遍四个页面（2026-12-05）

`5cbdebc refactor: share the source column between pages`、`0db1bef feat: put a source column beside three more pages`、
`aec3529 feat: lend the source column to read-only pages`。

- **一条列，四个页面**：`src/configure/compare_column.rs` 收下整条源码栏——`width`（按标签记忆的宽度，
  夹在 200 与总宽的 70% 之间）、`column`（画 `viewer::view` 并回写 offset）、`divider_space`/`draw_divider`
  （7 点阔的拖动条，注册在 `Order::Foreground` 的 `Area` 里，否则每次按下都落进正文）。Markdown 原来自带的
  `source_strip`/`compare_divider`/`source_width` 全删，`markdown_compare.rs` 只剩「跟随 + 对位」那部分（101 行）。
  JSON、CSV、SVG 三个页面各自的 `compare_width: Option<f32>`，`draw` 里先扣宽度、再 `horizontal_top` 摆列、
  最后画分隔条。
- **只读标签也借得到文字**：JSON/表格/SVG 是渲染型只读配置，`edit.editor` 是 `None`，源码栏原本只能写
  「（这份文档没有可编辑的文本）」。`renderer.rs` 现在在该条件下（`Data::Text` 且 ≤ 4 MiB）**借一个只活一帧的
  `Doc`**（`Doc::new(text.clone())`，不落盘）给源码栏画；`compare_column::column` 因此多一个 `editable`
  参数——Markdown 传 `true`（页在只读态也收键），另外三个传 `view.editable`（只在「编辑」态可写）。
- **表格的坑（真 bug，已修）**：`centred::column` 的 `new_child` 继承调用方的布局，页面一旦被塞进
  `horizontal_top`，标题就和表头并排、表体一行都不画（`TableBody::rows` 按 `y_range` 算可见行，横向布局下算成 0 行）。
  修法是让 `centred::column` 显式 `Layout::top_down(Align::Min)`；顺带 CSV 的 `draw_divider` 改成传扣宽度**之前**
  的 `full`（原来传的是已经减过源码栏的宽度，拖动上限跟着缩水）。
- **门禁与会话**：`cargo fmt --check`、`clippy --all-targets -- -D warnings` 0 条、`cargo test --locked`
  = 8 lib + 1362 bin / 2 ignored；`markdown_compare` 101 行、`compare_column` 144、`csv/draw` 320、`json` 307、`svg` 301、
  `configure/mod` 350（`limits_tests` 全过）。
- **实测**（debug + release，`%TEMP%\f32\{data.json,table.csv,pic.svg}`）：JSON 左栏 6 行源码 + 右树；
  表格左栏 3 行 + 右表「name/count」表头与两行中文、标题居中在表格一列上；SVG 左栏源码 + 右图（蓝底黄圆）
  与缩放条 `100% − + 原始大小`。

## 四十、2026-12-11 字体图集压测（P2）：没有可调的东西，以及它撞出的一个真缺陷

**问题**：20 万字中文连续滚动时，`egui` 的字形图集（0.8 版起 `TextOptions.max_texture_side` 默认 2048）
会不会反复清空重排？若会，就调大侧边。

**量法**：`%TEMP%\cjk200k.md`，200,018 字符 / 4,082 行 / 591,889 字节；`JUST_OPEN_FRAMES=<日志>` 每
120 帧写一行 p50/p95/max；release 版连按 300 次 `Down`（**不是 PageDown**，见下）。状态从 `1:1` 到 `302:1`，
共 1,200 帧。

**结论**：不需要调。

- 稳态 **p50 2.9–3.5 ms、p95 ≈4.1 ms、最慢 6.7 ms**（`--cmd keys "Down"` 路径，含每次按键后的重绘）；
  启动后第一帧 3,474.6 ms 一次性，那是打开 592 KB 文件与建图集，之后不再出现。
- 落点 `302:1` 的屏幕截图里中文清晰、无缺字方块——图集若有驱逐，最直接的迹象就是豆腐块或字重跳变，没有。
- 与 `egui_extras::install_image_loaders` 无关：它只注册图片加载器，与字形图集不相交（`P2` 里担心的相互挤压不存在）。

**撞出来的真缺陷**：压测第一次是连按 `PageDown`，光标一动不动，我差点把它当成「Markdown 页滚动慢」的
证据。其实 `src/configure/markdown/page_input.rs` 从没绑过 `PageUp`/`PageDown`（纯文本页在
`src/configure/plain/input.rs:221` 有），所以那批「PageDown ×300」的数字量的全是空转帧——上面这条已改为
用 `Down` 重测，旧数字在第六节那一行里也已标注更正。修好后：`29:44 → PageDown → 64:44 → PageUp → 29:44`。

**教训**：压测的数字必须先证明「输入真的发生了」。`--cmd status` 的 `行:列` 是现成的判据，按键之后先看一眼
它有没有动，再相信计时。

## 四十一、2026-12-11 段落级 RTL 的第二次尝试：代码点反转对阿拉伯文是错的

**做了什么**：把双向引擎接进绘制。`viewer_rtl` 提供 `drawn`（反转码点）、`mirror`/`caret_x`（以右缘镜像
屏幕 x）、`band`（镜像选区）；`Canvas` 加 `flips`；绘制改走 `RowCache`（同族、同 `line_height`）；四处右缘
统一为 `clip.max.x - x_offset - EDGE_MARGIN(8.0)`。

**真机结果**（`%TEMP%\rtl.txt`，5 行）：

- 希伯来 `שלום עולם`：右对齐、字形正确。希伯来文没有连写，码点反转恰好就是它的视觉顺序。
- 阿拉伯 `مرحبا بالعالم`：右对齐，但**字母不连写**——显示成孤立形（ا ب ح ر م）。阿拉伯文的连接形取决于相邻
  字符，把码点整体反转后整形器拿到的是倒序邻居，接不上。
- 拉丁 + 希伯来混排：该行的希伯来单词出现一个方框（这一行不走反转分支，仍是单 galley 的普通路径）。

**结论**：码点反转只适用于「无连写」的 RTL 文字；对阿拉伯文是错的。段落级 RTL 必须走 **run 重排**：
按 UAX#9 求视觉 run，每个 run 用**逻辑序子串**整形（保住连接形），再按视觉序摆放。这就是原计划的
`unicode-bidi::visual_runs` 方案，也一并解决混排行。

**下一步（已定的实现形态）**：

1. `src/text/bidi.rs`：`visual_runs(text) -> Vec<Run { range, level }>`，来自
   `BidiInfo::new(text, None)` + `bidi.visual_runs(&para, 0..len)`；`Run::rtl()` 即 `level.is_rtl()`。
2. 绘制：一行 = 若干 run。全偶数级走今天的单 galley 路径；否则逐 run 取逻辑子串整形（`RowCache` 以
   「行 + run 起点」为键），随后按视觉序摆放：RTL 基从右缘往左、LTR 基从左缘往右。
3. 光标 / 命中 / 选区：建立 `Vec<(逻辑区间, 屏幕起点, 宽度)>`，按逻辑下标求 x、按 x 反查下标；RTL run 内
   下标递增而 x 递减。
4. 验收：希伯来、阿拉伯（连接形正确）、混排三张截图，加「点哪落哪」用例。

**状态**：本轮改动全部撤回，工作树停在 `d11792e`；release 仍为 18,733,568 字节 sha256 `509f2513…`。

## 四十二、2026-12-11 RTL 卡在 epaint 的私有内部：run 表已就绪，绘制要等 vendor

**已完成（提交 `f1d889d`）**：`src/text/bidi.rs::visual_runs(text) -> Vec<Run{range, level}>`，来自
`BidiInfo::new(text, None)` + `info.visual_runs(&para, line)`，返回**视觉序**的 run，每个 run 记录**逻辑**字节区间
与层级；配 5 个用例（拉丁单 run、希伯来单 run、阿拉伯单 run、希伯来行里的拉丁词排第一、数字保持 `123` 不倒）。

**卡点（实测，非推测）**：要把阿拉伯文画对，必须先按**逻辑序**整形（连接形才正确），再**反转字形顺序**。但
`epaint 0.37` 的 `Galley` 结构里有 `pub(crate) intrinsic_size`，外部**无法构造**；`PlacedRow { pos, row: Arc<Row>, .. }`
里的 `Row` 也没有公开构造器。所以「拿到一个整形好的 galley，把每行字形倒过来」在 crate 外部做不到——
`painter.galley()` 只能画它给的 galley。之前两次失败（码点反转导致阿拉伯文孤立形、混排行方框）都源于此。

**结论**：`unicode-bidi` 的 run 表是正确的一半，另一半必须动 epaint。两条路：

1. **vendor epaint**（P3 本来就计划 vendor，为的是 `hdrshot-egui-backend` 与 `TextEdit` 垂直居中）——在
   `text_layout_types.rs` 给 `Galley` 加一个 `pub fn mirror_rows(&mut self)`（每行 `glyphs` 反序并把 `pos.x`
   关于行宽镜像）。风险：`Galley::pos_from_cursor` 对 RTL 行会给出错误 x，需要在同一处同时提供
   `visual_x(index)`，光标/命中一律走它，不再用 `pos_from_cursor`。
2. 若不 vendor：阿拉伯文只能停在「连接形正确但整词镜像」或「位置正确但孤立形」二选一，两者都不合格。

**下一步**：把 P3 的 vendor 步骤提前，做 `mirror_rows` + `visual_x`，再接 `viewer_rtl`（放置表：RTL 基从右缘往左、
LTR 基从左缘往右；光标/命中/选区共用 `Vec<(逻辑区间, 屏幕起点, 宽度)>`）。

**状态**：门禁 8 lib + 1437 bin + 2 ignored 全绿，clippy 干净；release 18,733,568 字节 sha256 `509f2513…`
（引擎改动只加代码路径，二进制未重建，见下一条 release 行）。

## 四十三、2026-12-11 vendor epaint：`mirror_rows`，让字形在整形之后才换位置

**为什么必须动 epaint**：`Galley` 里有 `pub(crate) intrinsic_size`，crate 外部无法构造；`Row` 无公开构造器；
而 tessellation 用的是 `row.visuals.mesh`（已经切好的网格），不是当场的 glyphs。所以「逻辑序整形、之后再把字形排成
视觉序」在外部做不到。`vendor/epaint` 是本地 0.37.0 副本 + `Cargo.toml` 的 `[patch.crates-io] epaint = { path = "vendor/epaint" }`。

**加的 API**：`Galley::mirror_rows()`——逐行把每个字形挪到镜像槽位（`w - 2*pos.x - advance`），并把该字形
那四个网格顶点同样平移；没有像素的字形（空格）只挪位置；`mesh_bounds` 同时镜像。**glyph 向量顺序不动**——每个
字形自带坐标，tessellation 只看坐标，所以画出来的顺序就是新的位置顺序，而字形位图一个都没被翻转。

**证据**（`src/text/bidi_galley_tests.rs`，2 例）：

- 逐字形断言落点等于 `w - (pos.x + advance)`，且 `abc` 反转后首字母在最右。
- 阿拉伯 `مرحبا` 在 mirror 前后**图集矩形多重集完全相同**——说明没有重新整形，连接形得以保留；这正是之前
  码点反转做不到的。

（测试里 `Context` 需要先 `run_ui` 一次才有字体，`FullOutput.textures_delta` 要清空，否则 drop 时 panic。）

**下一步（接绘制）**：`viewer_rtl` 建放置表——`visual_runs` 给出视觉序；每个 run 用**逻辑子串**整形（`RowCache`
以「行 + run 起点」为键），只有 RTL run 才 `mirror_rows` 一份用于**绘制副本**；测量仍用未镜像的 galley：
RTL run 内 `x = run_x + (run_width - pos_from_cursor(offset))`，命中反过来查。

## 四十四、2026-12-11 单 run 右到左的行从右缘画起

`src/app/view/viewer_rtl.rs`：`pure(text)` 只认「整行就是一个 RTL run」（先用 `text::bidi::may_be_rtl` 按字符类
快速排除，避免每行都跑 `BidiInfo`）；`shown(galley)` 克隆后 `mirror_rows()`。`viewer_rows` 里命中时改画
`right - shown.size().x`（`right = canvas.clip.max.x - EDGE_MARGIN`，8px 不贴边）。

**实机**（`%TEMP%\rtl.txt`：希伯来 / 阿拉伯 / 英文各一段）：希伯来与阿拉伯两行靠右且**字母连写保持**，
英文行仍在左。状态栏显示 `RTL · UTF-8`。

**排查教训**（重要，别再踩）：先前几轮判「整行空白」全是我截图的错——`GetWindowRect` 在 DPI 虚拟化下给出
1100×720，而窗口实际是 2200×1440（scale 0.6364），`CopyFromScreen` 只抓到了左上四分之一，右缘的 RTL 文字
根本不在图里。判定位置类问题一律用 wincu 的 `screenshot`（返回 `bounds`/`imageScale`）或应用自己打印的坐标，
不要用 PowerShell 抓屏后肉眼估裁剪带。

**光标与命中**（`b62ed64`）：`viewer_cues::caret_x` 对纯 RTL 行返回 `right - (x - 行起点)`；`viewer_hit::index_at`
把点击换算成 `行宽 - (right - x)` 再查列。实机 `1:1` 时行 1 左侧已不再有光标（此前总停在 x=gutter）。

**选区**：`viewer_selection::bands_one` 对纯 RTL 行改为从右缘量 `(right - hi_w, right - lo_w)`——选中逻辑前 3 个字
得到的是最右侧那 3 个（实机 `1:4` 截图可见）。P1.5a 的单 run 部分到此闭合。

### 混排（P1.5b）接下来要接的四处，一处都不能少

顺序写在下面，是因为四处必须同一个提交：只接绘制会「画得对、点不准」，只接光标会「点得对、画不准」。

1. **绘制**：`src/app/view/viewer_rows.rs` 的行绘制现在对整行 `viewer_rtl::shown(galley)` 调 `mirror_rows`。
   混排行改为按 `viewer_mixed::layout` 的 `Placed` 逐个形状化（每个 run 单独 `fonts.layout` 自己的逻辑切片），
   只有 `rtl` 的 run 走 `mirror_rows`，再按 `start` 依次 `galley` 落位；`gutter` 偏移照旧。
2. **光标 x**：`viewer_rtl::caret_x`（vendor 侧在 `vendor/epaint/src/viewer_rs_rtl.rs`）现在假设「整行一个 run」。
   混排要改成：先按逻辑光标字节找它落在哪个 `Placed`（`range.contains`），行内 x = `start + 行内偏移`，
   `rtl` 的 run 用 `width - 行内偏移`。
3. **命中**：`viewer_plain::index_at` 同一件事反过来——按屏幕 x 找 `Placed`，再在 run 内二分。
4. **跨向选区带**：`viewer_selection::bands_one` 每个 run 各出一条带，LTR 用 `start..start+width`，RTL 用镜像；
   一个选区跨过方向边界时就自然撕成两条（这正是「撕裂」）。

**这四处的确切位置**（`grep -rn "viewer_rtl::pure\|viewer_rtl::shown" src/`）：
`src/app/view/viewer_rows.rs:201,203`（绘制）、`src/app/view/viewer_cues.rs:267`（光标 x）、
`src/app/view/viewer_hit.rs:146`（命中）、`src/app/view/viewer_selection.rs:151`（选区带）。
现在混排行就是在这四处都走「不镜像」的一致分支，所以**只改其中一处必然造成画与点的分歧**，
这也是它必须一个提交做完的原因。

**接线时优先用「视觉串 + 置换表」，而不是逐 run 各建一个 galley。** 每行只形状化一次：
把 `visual_runs` 的 run 按视觉序拼成一个串（rtl 的 run 在串内按字符反转、数字组再反转回reading order），
同时留下「逻辑字符下标 ↔ 视觉字符下标」的置换数组。于是：
绘制 = 照常画这一个 galley（不再需要 `mirror_rows`）；光标 = 逻辑下标经置换取视觉下标再 `pos_from_cursor`；
命中 = 视觉下标经逆置换回逻辑下标；选区 = 两个视觉下标之间的矩形，跨方向时自然分成两段。
逐 run 建 galley 只在「形状化必须在 run 边界断开」时才必要，而阿拉伯文的连接形只取决于 run 内部，这里不需要。
这一步的纯函数已经写好（`viewer_mixed::visual(text) -> Option<Visual>`，`Visual { text, logical }`，
`logical[i]` 是第 i 个绘制字符对应的逻辑字符下标；数字组在反转的 run 内再翻回 reading order）。
8 条单测钉住：全 LTR 返回 `None`、`"שלום abc"` → `"abc םולש"` 且映射 `[5,6,7,4,3,2,1,0]`（空格随拉丁 run 走）、
映射是逻辑字符的置换、`"שלום 123"` 里 `123` 保持 reading order。提交 `54c0167`。

**四处已接线（提交 `b997791`、`a30be3b`）**：`visual_prefix(text, column)` / `logical_column(text, prefix)`
互为逆映射；绘制（`viewer_rows.rs`：混排行用 `visual().text` 建 galley，不再镜像）、光标
（`viewer_cues.rs`：逻辑列 → 视觉前缀再量 galley）、命中（`viewer_hit.rs`：视觉列 → 逻辑列）、
选区（`viewer_selection.rs`：带宽按视觉前缀量）。纯 RTL 仍走原有 `viewer_rtl` 镜像路径，
`visual()` 对全 LTR 行返回 `None`，两条快路径都未改变。**折行也逐行右对齐（本提交）**：`viewer_rows.rs` 原来的 `let rtl = chunk == 0 && viewer_rtl::pure(...)` 只把一条逻辑行的**第一个视觉行**镜像并右对齐，第二条起又按左对齐画；去掉 `chunk == 0` 后每条视觉行各自镜像、各自贴右边——光标、命中、选区三处本来就没有这个门（都只判 `pure`），所以只有绘制这一处要改。实机用一条长希伯来文（`wrap 1`）验证：两行折行后每行都从右缘起排。

实机三行混排（`שלום`/`abc`/`123` 交叉）显示正确，
其中 `123` 落在希伯来词左侧符合 UAX#9 对 AL 后 EN 的层级规则。

`viewer_mixed::layout` 的 `measure` 回调就是第 1 步的形状化函数，测试里用「一字一点」的假 measure——
接线时换成 `fonts.glyph_width`/`galley.size()`，所以布局逻辑本身不必改。

**仍未做**：P1.5b 的多 run 混排。第一步已落地（`src/app/view/viewer_mixed.rs`：`layout(text, measure) -> Vec<Placed>`
按 `bidi::visual_runs` 的视觉序逐 run 累加 x，4 条单测钉住顺序与无缝；尚未接线到绘制/光标/命中/选区，提交 `d1eba3b`）。

## 四十五、P3：egui/eframe 0.37 → 0.38

`eframe`/`egui`/`egui_extras`/`egui-winit` 一同升到 `0.38`；`vendor/epaint` 换成 0.38 源码，
`mirror_rows`（37 行）原样贴回——0.38 的 `Row{glyphs, visuals}` 与
`Glyph{pos, advance_width, uv_rect, first_vertex}` 与 0.37 一致，函数体一行未改。

**真正的坑是 `hdrshot-egui-backend`**：它是软件渲染（`software_shell.rs` → `softbuffer`）的实现，
最新版 0.2.0 自述「ported to egui 0.37」，把 `egui` 钉在 0.37，于是依赖图里同时存在 epaint 0.37 与
0.38；egui 0.38 交出的图元是 0.38 的类型，CPU 画布要的是 0.37 的，边界上必然错。
feature-gate 掉它等于删掉软件渲染这条路，所以按计划 **vendor 进来移植**：
`vendor/hdrshot-egui-backend`，`[patch.crates-io]` 指向它，其 `egui` 依赖改 `0.38.0`。
移植只动了四处（共 4,023 行，其余是 `math/`、`raster/` 与 egui 无关）：

| 位置 | 0.38 的变化 | 处理 |
| --- | --- | --- |
| `lib.rs` ×2 | `ColorImage::pixels` 字段私有化 | 改用方法 `pixels()` |
| `lib.rs` ×2 | `Primitive` 新增 `Clear(_)`，match 非穷尽 | 跳过（该后端每帧自己清整块缓冲） |
| `lib.rs` | `ImageData::size` 改名 | `resolution()` |

我们自己的改动只有五处：`rainbow.rs` 两处 `LayoutSection` 补 `wrap_indent: 0.0`；
`markdown/skew.rs` 的 `font_image_size()` → `font_image_resolution()`；
`svg.rs` 的 `TextureHandle::size_vec2()` → `resolution_vec2()`；
`highlight_overlay.rs` 去掉 `TextWrapping` 上多余的 `clone`。

**验证**：`cargo fmt --check`、`clippy --all-targets -D warnings`、`test` 全绿——
**8 lib + 1450 bin + 2 ignored**，一个测试都没有改。这一点比截图更有说服力：
`src/gui/` 里的几何测试用真实字体量位置并断言具体坐标，它们在 0.38 下全部通过，
说明排版没有位移。release **18,473,984 字节 sha256 `d6432c679482e0dec8f7badfb6b7dc6ff9ef8451d719a6eb4c3e4b4eb90e36b2`**。
实机用 `docs/handoff.md`（1,617 行、含行号、反引号着色、标题层级）看过一页，版面正常。

**六页比对的数字**（同一台机器、同一份设置、窗口 1100×720 逻辑点／2200×1440 像素；0.37 基线由
`git worktree` 在旧提交上单独构建）：

| 页面 | 不同像素 | 占比 | 墨迹 IoU（0,0） | 最佳对齐位移 |
| --- | --- | --- | --- | --- |
| Markdown | 16,323 | 0.515% | 0.946 | (0,0) |
| CSV | 33,185 | 1.048% | 0.762 | (0,0) |
| JSON | 15,921 | 0.503% | 0.908 | (0,0) |
| SVG | 15,038 | 0.475% | 0.916 | (0,0) |
| 图片 | 15,835 | 0.500% | 0.949 | (0,0) |
| 十六进制 | 32,110 | 1.014% | 0.812 | (0,0) |

**每页的最佳对齐都是 (0,0)**——把每页的墨迹掩膜在 ±2 像素内平移找最大重叠，最优点全在原位，
所以没有位移；剩下的差异是字形边缘的抗锯齿。CSV 的 IoU 最低（0.762），肉眼比对发现是
**表格列宽变了**：0.38 把 `cell_margin` 从 `egui_extras` 的隐式 `item_spacing` 收进
`TableStyle`（默认 `Margin::symmetric(4, 2)`），`Column::auto()` 按新口径算宽，最后一列被截成
`not`/`sec`/`thir`。按计划把它钉死为 `egui::Margin::ZERO`（`csv/draw.rs`），改后墨迹总量
21,948 → 22,015（差 0.3%，即截断消失）、IoU 0.762 → 0.792。

**单行输入框的垂直居中**：0.38 给 `TextEdit` 加了 `fn default_align(multiline)`，单行取
`Align2::LEFT_CENTER`（`builder.rs:100`），`vertical_align` 同时被标为 deprecated 改叫 `align`。
0.37 的 `align` 默认 `None`，落回 `LEFT_TOP`——0.37 自己的注释写着「The default `align` is
`LEFT_TOP`, which keeps multi line text edits unchanged」。所以这会让单行输入框里的字整体下移
约半个内边距。项目里单行输入框 15 处（改名/替换、查找栏、跳到行、快速打开、侧栏查找与替换、
语法表、图片替换、CSV 单元格编辑、外观里的字体搜索、代码行内编辑），全部显式
`.align(egui::Align2::LEFT_TOP)`，回到 0.37 的落点。

### 四十六、字体发现（P4）

字体的路径原先是写死的：`C:/Windows/Fonts/segoeui.ttf`、`…/msyh.ttc`、`…/consola.ttf` 十几条。
两件事因此不成立——Windows 装在 D: 时一条都读不到；设置文件里存的小写文件名（`consola.ttf`）
与磁盘上的 `Consola.ttf` 只是大小写不同，`exists()` 便失败。

现在拆成 `src/app/ui/font_files.rs`（172 行，只管「文件在哪」）：
- `system_font_dir()` 取 `%WINDIR%`（缺省再退 `%SystemRoot%`，再缺省才用旧常量）再拼 `Fonts`；
  纯函数 `system_font_dir_of(Option<OsString>)` 让「D:\Win → D:\Win\Fonts」可测。
- `face_file(name)` 按 `font_folders()`（系统目录 + `%LOCALAPPDATA%\Microsoft\Windows\Fonts`）
  逐个列目录、按 `eq_ignore_ascii_case` 找回真实文件名，`read_face(name)` 再读字节。
- `font_path()` 走同一条查找，找不到时才回落到 `system_font_dir()/name`。
`install_fonts` 里十四处字面量因此全部变成 `read_face("segoeui.ttf")` 这样的名字，链不变：
`segoe → cjk → segoe → symbol → NotoEmoji`（egui 自带的单色 emoji 仍挂在 Proportional 与
Monospace 两条链尾）。三个新测试：目录随 `%WINDIR%`、名字大小写无关、`font_path` 回来的文件真实存在。
实机（`%TEMP%\p4.md`，中文标题/正文/列表）字形正常，无豆腐。


### 四十七、无障碍（P5）

四类控件现在都会把自己的身份报给屏幕阅读器：菜单行、Markdown 页里的链接与图片、工具栏与
刷新图标、JSON 树的每一行。做法都是同一个 `Response::widget_info`，难的是几处细节：

- 「菜单行」是自绘的 `ui.painter()` 矩形，必须先用 `Sense::click()` 建出 `Response`，再挂
  `WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label)`。`Sense::empty()` 的节点
  不会进树。
- `on_hover_text` 会吃掉 `Response`，所以 `let response = response.on_hover_text(..);` 之后
  再写 `widget_info`。
- 0.38 里 `ui.id()` 已弃用，改成 `ui.scope_id()`；`WidgetInfo::labeled` 要 `String`，闭包里
  直接 move 会报 E0507，传 `&str`。
- 链接与图片的节点必须盖在 run 自己的矩形上（`ui.interact(item.rect, ..)`），否则讲述人
  读到的是空白。

enable 只需要在 `Cargo.toml` 的 eframe features 里加 `"accesskit"`；egui 0.38 本身把 accesskit
当必选依赖。**加 feature 后必须 `cargo build --offline` 重新生成 `Cargo.lock`**（多出
`accesskit_windows` 等），`--locked` 会直接报「cannot update the lock file」。

实机以 UI Automation 复查（`RawViewWalker` 递归，`%TEMP%\uia2.ps1`）：Markdown 页 39 个节点，
含 `Hyperlink | 链接: https://example.com` 与逐 run 的 `Text`；JSON 页 30 个节点，含
`Button | 列表: [3 项]`、`Text | [0]: 1`；菜单为 `Button | 目录/文件/编辑/视图`。

**补上的缺口**：纯文本查看器整块没有可访问节点，正文本身讲述人读不到——这一条不在原计划的
四类里，是复查时发现的。现在 `src/configure/plain/document_node.rs` 给正文区一个
`Role::Document` 节点，名字是「文件名 · 第 N 行：该行前 80 字」，实机树里表现为
`Document | p5b.md · 第 1 行：# 标题`。**Sense 必须是 `hover`**：查看器自己做命中判定，
一个 `Sense::click()` 的整块方块会把右键菜单的点击抢走（三条右键测试因此红过）。节点抽成
独立文件也是为了让 `body.rs` 留在 350 行预算内（它当时已经 352 行）。

release：18,696,704 字节，sha256
`fcc7ae7753664a52faff3c2ff9ada94ea8ccebe453c45e8c1bc4d7d8d3ff2935`（上一版 18,693,632 字节、
`f0302c6f407084aa609da8516fe31a379868e5173ae6774fd0c4f339a8c0e74f` 只含四类控件）。

### 四十八、混排 run 的地基（P1.5b，未接线）

`vendor/epaint` 里给 `Galley` 加了 `apply_visual_levels(&[Vec<u8>])`：UAX #9 的 L2——从最高层往下，
把每一段「层级 ≥ 当前层」的连续字形反序，然后按视觉顺序重排每个字形的 `pos.x` 并把它的四个顶点
一起挪。形状一个都没变，只换位置，所以阿拉伯文的连写在逻辑序整形时已经定好，不会被拆成孤立形。

测试 `src/text/bidi_galley_tests.rs::levels_reverse_only_the_stretch_that_asks_for_it` 用
`"abcdef"` 加手写层级 `[0,0,1,1,0,0]`，只中间两个换位，行宽不变、图集矩形集合不变。

**接进画家（同一轮的第二段）**：`viewer_mixed::drawn_runs` 把一行按 `visual_runs` 切成 run，**每个
run 用自己的逻辑文本整形**（所以阿拉伯文拿到的是连写形，不是孤立形），右到左的 run 只在自己那个盒
子里 `mirror_rows`，然后按视觉顺序首尾相接摆开。`viewer_rows` 的混排分支改成逐 run 画，位置与
原来那个「一整串已重排字符串」完全一致，所以光标、命中、选区仍用 `visual()` 的字符串映射，不需要改。
测试 `drawn_runs_shape_each_run_from_its_own_logical_text` 钉住两条不变量：每个交给整形器的
run 都是输入的连续切片（绝不反序），以及各 run 首尾相接。

**基方向已参与摆放（`8c9b574`）**：`viewer_mixed::shift(text, left, right, width)` 在首强字符为
右到左时返回 `right - width - left`，绘制（`viewer_rows` 的 run 位移）、光标（`viewer_cues` 的 x）、
命中（`viewer_hit` 的 target 反向减）、选区（`viewer_selection` 的 x1/x2）四处按同一增量平移，
所以混排的 RTL 基行现在与纯 RTL 行一样贴右缘，而画与点仍取自同一份映射。

**没走的那条路**：`apply_visual_levels` 仍留在 vendor 里，但按字形层级重排的前提是「一字符对应
一字形」，用 egui 自带字体实测不成立（`"אבג abc"` 7 个字符落下 13 个字形，`glyph.chr` 序列是
`cba גבא` + `בג abc`）。按 run 整形绕开了这个前提，所以这一轮不用它。

release：18,696,704 字节，sha256
`fcc7ae7753664a52faff3c2ff9ada94ea8ccebe453c45e8c1bc4d7d8d3ff2935`（上一版 18,693,632 字节、
`f0302c6f407084aa609da8516fe31a379868e5173ae6774fd0c4f339a8c0e74f` 只含四类控件）。

### 四十九、RTL 基方向参与摆放，混排的最后一块拼上（`8c9b574`）

第四十八节留下的偏差——「混排行基方向是右到左时整行仍从左缘排」——现在没有了。

- **为什么只需平移原点**：一行混排的 run 已按视觉序从左往右摆好，右到左的段落要做的只是把整行
  的**起点**移到右缘，run 之间的相对位置不变。所以 `viewer_mixed::shift(text, left, right, width)`
  在首强字符为 RTL 时返回 `right - width - left`，否则 0；`right` 一律是
  `clip.max.x - viewer_rtl::EDGE_MARGIN`。
- **四处同一增量**（这正是第四十四节强调「一处都不能少」的那四处）：绘制 `viewer_rows` 把每个 run
  的 x 加 `delta`；光标 `viewer_cues` 加 `delta`；命中 `viewer_hit` 把 `target` 减 `delta`（它量的是
  距行起点的距离，行起点右移等于目标左移）；选区 `viewer_selection` 的 `x1`/`x2` 各加 `delta`。
  纯 RTL 行仍走自己的镜像路径，`shift` 只在「混排且基方向 RTL」时非零，两条快路径不受影响。
- **测试**：`a_right_to_left_paragraph_is_moved_to_the_right_edge`——`שלום abc` 得 `83.0`
  （`100 - 7 - 10`）、`abc שלום` 得 0、纯数字行（无强字符）得 0。
- **实机**（release，`%TEMP%\r.txt` 四行）：`שלום abc עולם` 与 `رقم 123 عربي` 两行贴右缘、
  阿拉伯文连写保持、`abc שלום` 与 `1234567890` 仍在左缘，状态栏 `RTL · UTF-8`。
- 门禁 8 lib + **1455** bin + 2 ignored、clippy `-D warnings` 零告警、fmt 通过；release
  **18,704,896 字节 sha256 `489425545e09c57c8b23c10e5d2cc0a1c25a76d8abeef2be60adb086b7d70255`**。
- 顺带修掉文档自身的重复：第四十八节曾整段出现两次（一次写「未接线」、一次写「已接进画家」），
  现在合成一节，并在末尾记上这次收口。

## 四十九、2026-12-11 多语言：先盘点文案，再让菜单与日志读目录

- **顺序是「先证明要改哪些字，再动代码」。** `docs/copy-audit.md` 定规则、术语表与十一语言矩阵，
  `docs/copy-inventory.tsv` 是逐条清单（`file\tline\tclass\ttext`）：非测试代码 **654 条 / 100 文件**，
  A 标题标签 167、B 提示说明 283、C 错误诊断 84、D 命令与 MCP 答复 120（D 固定英文、不进译文目录），
  要翻的 534 条里 158 条含占位符。提交 `c30b8dd`，只写文档不动代码。
- **依赖**：`fluent-bundle 0.16` + `fluent-syntax 0.12` + `sys-locale 0.3` + `unic-langid 0.9`。
  `src/i18n/mod.rs` 只有一个 `Locale` 枚举与一张 `thread_local` 的 bundle 表：`FluentBundle` 内含
  `RefCell`，不是 `Sync`，所以不能做 `static`，也不能每帧重建（会丢 memoizer 缓存）。
  `set_use_isolating(false)`——否则每个占位符会被 U+2068/U+2069 包起来，日志与测试里看着像乱码。
- **踩到的语法坑**：Fluent 的 message id **不能含 `.`**（`.` 是 attribute 分隔符）。写成
  `menu.file = …` 会解析成「message `menu` 的 attribute `file`」并报 `ExpectedToken('=')`；
  键名一律用连字符（`menu-file`、`view-language`、`notices-title`）。
- **第一批迁移**：整条菜单栏（目录/文件/编辑/视图 + 悬停提示带 `{ $shortcut }`）与消息日志标题
  （`{ $count -> [one]… *[other]… }`，中文单复数同形但英文要分）。语言切换行**已经写好但藏起来**：
  `i18n::READY = false` 时整段不画——一半英文一半中文的窗口比一种语言更糟，等目录覆盖全部画面再开。
- **设置**：`[window] lang = auto`（读 `GetUserDefaultUILanguage`，回落 `en`，再回落 `zh-Hans`）；
  终端答复一律英文（`lang = en`），因为它是 API。实机验证：运行中 `--cmd lang en` 立即把菜单栏换成
  `Outline / File / Edit / View`，而状态栏仍是中文——这正是为什么要等 `READY`。
- **两处顺带修的旧账**：`settings.rs` 因新字段到 355 行越了预算，把两个内联测试模块挪到
  `src/settings/settings/more_tests.rs`；`gui_menu_tests` 里钉死字面量 `MenuButton::new("视图")` 的
  守卫在菜单改用目录后失效，按意图改成「只有一个 `MenuButton::new(`，且它在 `menu-view` 上」。

## 五十、2026-12-12 状态条与空状态进目录：分段拼句子的坑

- 状态条原是十来段中文字面量用 `"  ·  "` 拼出来的（`未保存 · 只读 · 标签 3 · 3 行`）。翻译不能
  逐段替换——德语/俄语的词序与复数都在段内。做法：把「带数字的整句」做成一条 key
  （`status-rows = { $total } 行` / 英文 `{ $total -> [one] { $total } line *[other] { $total } lines }`），
  分隔符 `"  ·  "` 留在代码里（它是标点不是词，常量 `SEP`），`页名`（`page-archive/binary/text`）
  也从 `&'static str` 改成 `String`。
- **Fluent 的单行 select 会解析失败**：`{ $total -> [one] … *[other] … }` 写在一行里报
  `ExpectedCharRange("
 | 
")`，必须写成多行缩进块。中文目录因为不含 select 不受影响，
  所以症状是「只有英文坏了」。
- 复数与数字：Fluent 的数值参数是 `f64`，`{ $count }` 渲染成 `3` 而不是 `3.0`（测试
  `english_counts_its_lines_and_items` 钉住：`1 line` / `3 lines` / `3 行`）。
- 一处必须留意的边界：`CONFIGURES[..].name()`（`默认/图片/二进制/压缩包/文本`）是**数据**
  不是界面文案，标题栏的「默认」下拉仍显示中文——它要等步骤⑤的配置名映射，这一轮没动。
- `status.rs` 又顶到 351 行，把它的 6 条测试整体搬到 `src/app/ui/status_tests.rs`。
- 实机（debug，`--cmd lang en`）：菜单 `Outline/File/Edit/View`，状态条 **`1:1  ·  7 lines`**、
  右端 `UTF-8  ·  36 B`。

## 五十一、2026-12-12 浮窗、查找条、跳行卡进目录；命令行固定英语

- 迁入目录：字体浮窗（含 `font-sheet-count` 与新增 `Val::Str` 用于「本机没有安装『X』」这类运行时名字）、
  跳行卡（`goto-*` 五条，含「由渲染配置处理」与「不支持按行定位」两个分支）、磁盘冲突条
  （`conflict-*` 五条）、查找条（`find-*` 十四条，`find-count` 用三个占位符）。
  `i18n::Val` 增 `Str(String)` 变体——名字来自运行时（字体名、文件名），不能靠静态文本。
- **`Aa 0123 中文示例` 这类样本句不翻译**：英文 `Aa 0123 sample`，中文保留「中文示例」——
  样本要展示的正是「本族文字的样子」，翻过去就成了另一件事。
- **新增守卫测试 `english_carries_no_chinese_mark_or_character`**：逐个 message 扫 `en.ftl` 的
  文本元素，出现 `「」【】、。；：！？（）` 或 CJK 字符即失败。它抓到的第一个真问题就是
  `「` 漏在英文句子里。`·`（间隔号）**不**在禁区：它是两侧都用的排版分隔符（`UTF-8 · 36 B`）。
- 步骤④落到代码：`src/command.rs` 里 16 条 `Usage(...)` 提示（`open 需要一个文件路径…`）
  全部改成英语。它们走的是终端/AI 通道——**看得懂的是脚本，不是用户**，所以不进目录、不随语言变。
  顺手撞出一条既有测试 `a_bad_argument_says_how_the_verb_is_spelled`：它要求提示以动词开头，
  于是 `lang` 的提示写成 `lang auto | lang en | lang zh-Hans`（不能写 `usage: …`）。
- 实机（debug，`--cmd lang en`）：菜单 `Outline/File/Edit/View`；状态条 `Unsaved · UTF-8 · 50 B`；
  `--cmd find two` 打开查找条并显示 `1/1`；`--cmd` 的用法提示为英文。
- **`--cmd keys "Ctrl+F"` 是把那段文字敲进文档**（它不做按键合成），调试时会把 `Ctrl+F` 留在文件里
  ——想真按组合键要用系统输入（SendInput），别再拿 `keys` 当快捷键。

## 五十二、2026-12-12 快捷键表：表里存 key，渲染时取词

- `src/app/ui/shortcuts.rs` 的四张表（文件 7 / 编辑 7 / 视图 5 / Helix 15）原来把中文写在
  `Line { what: "打开文件" }` 里。现在 `what` 存的是目录键名（`shortcut-open-file`），`title` 同理
  （`shortcut-sec-file`），渲染处 `overlays.rs` 改成 `i18n::t(section.title)` / `i18n::t(line.what)`。
- 好处是**两张表天然同步**：键在表里，词在目录里，`every_shipped_catalogue_defines_the_same_keys`
  保证各语言键齐。另加 `every_line_renders_in_both_languages`：表里每个键都要在 en 与 zh-Hans
  渲染出非键名文本——**表与目录之间的错字**（键名打错、改名只改一边）由它抓。
- 两处测试随之更新：`gui_menu_tests::the_help_sheet_lists_the_keys_the_code_answers` 现在比对的是
  **键名**（`["shortcut-sec-file", …]`）而不是中文标题；`the_mode_section_appears_only_in_that_mode`
  改成按 `shortcut-sec-helix` 这个键判断。
- Helix 段的两行「全选」用不同键：`shortcut-select-all`（Ctrl+A）与 `shortcut-select-all-keys`（`%`）
  ——同一句译文、两个位置，合并成一个键会让「表里哪一行对应哪句」变得不可追踪。

## 五十三、2026-12-12 视图菜单进目录；MCP 与命令答复固定英语

- 视图浮窗 15 条进目录（`view-*`）。实机（`--cmd lang en`）截图确认：
  `Font / Size / Page brightness / Symbols / Message log / Wrap lines / Fold / unfold this block /
  Unfold all / Load large files whole / Theme / Keys / Always on top`。
- **步骤④的第一批真落地**：`src/mcp/mcp_tools.rs` 40 条工具说明与 `help_text()` 的用法行
  （`用法：just-open --cmd <命令>`）全部英语；`src/app/control/op_body.rs` 23 条答复
  （`没有第 N 个标签`、`这一侧没有源码缓冲`、`这个值不能用：…`）全部英语。
  这两处**不进目录**：看它们的是模型与脚本，界面语言换了它们也不该跟着变。
- 改完连带三条测试要跟着改文案断言：`op_safety_tests::syntax_without_an_argument_only_reports`
  （`rs -> auto`）、`control_tests::a_bad_value_is_not_reported_as_a_missing_setting`
  （`that value will not do: brightness = 50 (-20 to 20)`）、
  `control_tests::a_shadowed_font_size_says_what_still_draws`（`font_size = 20 (` 前缀）。
  全角括号 `（）` 一并换半角——**英语句子里不带中文标点**是这条规则的落点。
- 仍属「数据不是文案」的边界（留给步骤⑤）：`CONFIGURES[].name()`（`默认/图片/…`）、
  字体族名（`等宽/衬线/无衬线/系统字体`）——它们在标题栏、状态条与 Font 行右侧仍显示中文。

## 五十四、2026-12-12 消息历史与状态条尾部

- 消息历史（`notice_log`）：`清空 / 还没有消息 / 已复制这一条消息 / 复制这一条 / 错误 / 提示`
  与**年龄**进目录。年龄最值得说：`刚刚 / 30 秒 / 1 分钟 / 2 小时` 改成四条 key，
  秒/分/时用 Fluent 的复数形式（`[one]/[other]`），于是英文得到 `1 second ago` / `30 seconds ago`，
  中文不必为单复数做任何事。测试 `an_age_reads_as_words_not_milliseconds` 改成**按语言断言**：
  同一个 `ago()` 的输出由目录决定，测试钉的是 `render_in` 的两种语言结果。
- 状态条尾部两处：`只读 · 大文件（N MB）` 合成一句 `status-read-only-size`
  （`{ $readonly } · { $large } ({ $mb } MB)`），容器页的「N 项」复用已有的 `status-items` 复数 key。
- 由此状态条里只剩**数据**仍是中文：`默认`（配置名）与字体族名（`等宽` 等），它们是
  `CONFIGURES[].name()` / `Family::name()` 的返回值，属步骤⑤「给数据加译名表」的范围。

## 五十六、2026-12-12 控制通道与提示语（已提交）

- **一条判据**：谁读它。给人看的进目录（跟着界面语言变）；给 AI 与脚本看的一律固定英语。
- 控制通道改成英语（`1198347`）：`mcp/mcp.rs` 的协议错误与资源名（`tabs`/`active tab`/…）、`app/control/control_cmds.rs` 的全部答复、`command.rs` 的 `settings`/`pack` 用法、`control.rs` 的连接错误、`control_read.rs` 的越界与截断、`op_run.rs` 的错误、`app/control/bench.rs` 的形状名、`app/ui/layers_cmd.rs` 的预设答复、`text/renderer.rs` 与 `app/control/startup.rs` 的 `eprintln!`。相应测试期望同步改（`control_tests.rs`、`text/layers_tests.rs`）。
- 提示与面板进目录（`cc59cf7`、`a9e5356`）：文件/快捷方式/重命名失败、崩溃备份恢复、会话丢失（含 Fluent 复数与 `list-sep` 分隔符，中文用「，」、英语用 `, `）、文件夹替换的三条跳过原因、大纲面板、查找条的四种状态、二进制页、软件渲染提示。新增键 40 余条，en 与 zh-Hans 同步。
- **`未命名` 变成哨兵**：`Document::UNTITLED` 是模型里的占位名，标签页用 `is_untitled()` 判断后取 `tab-untitled`，所以标签上的词跟着界面语言。数据（配置名 `默认`/`只读`、字体族名）仍不译，留给第五批的译名表。
- 计数：非测试文件里的中文字面量从 340 处/102 个文件降到 **181 处/87 个文件**。
- 释放构建的坑：`%TEMP%\jo-build` 这个共用 target 目录里，有两个构建脚本的 `out/` 被清空过（`rustversion`、`serde_core`），cargo 的指纹却还在，于是每帧都在编译期报 `couldn't find file .../out/private.rs`，而 `cargo clean -p` 对它无能为力（`Removed 0 files`）。删掉 `build/<pkg>-*` 与 `.fingerprint/<pkg>-*` 也没能救回来；改用仓库自带的 `target/` 构建即恢复。**结论：release 就用默认 `target/`，不要为了省时间把 target 挪到 %TEMP%。**
- 写这批时暴露了一个**真 bug**：界面语言存在一个全局 `RwLock` 里，而控制通道在另一个线程回答 `--cmd status`，它为了用英语渲染状态条会 `with_locale(En)` —— 那一瞬间**界面线程**也会被按成英语，画一帧英文再翻回来。改成 thread-local（`2405580`），与 Fluent 的 per-thread bundle 正好一致；顺带让并行测试不再互相踩语言。
- 同一条判据还查出一个漏网的：`--cmd status` 末尾会附上最近一条提示，而提示是**当时**用读者语言渲染好的散文——脚本因此可能收到一句中文（`… 打不开：文件不存在`）。改成机器行只给状态、不附散文（`fca73f4`）：脚本要的是「在哪、多大、什么换行」，不是一句话。实机核验两种界面语言下均为 `status\t1:1\t4 lines\tLF\tUTF-8\t11 B`，逐字相同。
- `--cmd status` 曾经把中文的「行」混进机器可读的那一行。现在 `status_row` 用新增的 `i18n::with_locale(Locale::En, …)` 把状态条那套词在**英语目录**下渲染一遍（`690f4bf`）：不重写词句，也不受界面语言影响。实机核验：`status\t1:1\t4 lines\tLF\tUTF-8\t17 B`，切到 `lang en` 后同一行不变。

## 五十五、2026-12-12 替换对话框、主题包与后缀映射

- 替换（`sidebar_replace`，17 处）进目录。这里是**复数最多的一处**：一句话里同时出现文件数与
  处数（`replace-summary` 按 `$files` 选 `[one]/[other]`，处数当普通数字穿过去），
  每个文件的 `· 名称：N 处` 用 `replace-per-file` 复数，`……还有 N 个文件` 用
  `replace-more-files` 复数。跳过原因（`{ $name }（{ $reason }）`）拆成占位符，
  因为括号形状各语言不同——中文全角、英文半角加空格。
- 主题包（`theme/pack`，18 处）分两类处理，依据是**谁读它**：导入/导出/删除的报错与
  `已导入 N 个预设，M 个语法` 会以通知形式给读者看，进目录；`--cmd packs` 的表格
  （`名字\t说明\tN presets, M syntaxes`、`0\tno imported packs`）给脚本看，**改成固定英语**，
  `docs/control.md` 的命令表同步改。测试 `importing_writes_the_files_and_removing_takes_them_away`
  改成按语言断言 `pack-imported`。
- 后缀映射（`configure/mappings`）的警告走 `eprintln!`（`[config] 路径: …`），属日志通道，
  **一律英语**：`line N has no =`、`suffix log: size is not a number: big`、
  `unknown configuration X`。`startup.rs` 那行「N 个后缀映射已生效」也改成
  `[config] …: N suffix mappings in effect`。这里刻意**不**进目录：日志是给开发与脚本的。

本批提交：`7867d8c`（替换对话框）、`36aaedb`（主题包）、`8e717b2`（后缀映射日志）。
release `target/release/just-open.exe` 18,870,784 字节 sha256
`65df8d6dadc5ba18390609710432944d39e1725759988e320479b139aa39543c`；
门禁 8 lib + 1465 bin + 2 ignored 全绿，clippy 零告警。

## 五十六、2026-12-12 视图菜单、卡片与外壳错误

- 视图菜单（`3fa1d10`）与「打开/保存/未保存」相关卡片（`1ba26aa`）进目录，`shortcuts`、
  `rename`、`page-text`、`busy-*`、`drop-*`、`csv-*` 一并归位。工具栏的 `label()` 从
  `&'static str` 改为 `String`——同一个按钮在 `menu.rs` 与 `toolbar.rs` 两处取词，键只有一份。
- 修掉本批自己造的三处伤，都是机械改写留下的，教训写在这里免得再犯：
  - `use crate::i18n…` 被插在 `//!` 模块文档之前（`edit_budget.rs`）与多行 `use crate::{…}`
    内部（`window.rs`）——插入点必须落在**第一个条目之后**，不能按「第一个空行」猜；
  - 同一键在两个批次里各追加一次（`page-text`），目录在启动时报 `Overriding`，
    表现是**所有**用到目录的测试一起红——一条重复键足以让 1460 条测试全灭，所以先跑
    `grep -c '^page-text'` 再跑测试比读栈快；
  - `software_shell.rs` 涨到 360 行、越过 350 预算：抽出 `i18n::say(key, value)` 把两个
    `Err` 臂各缩一行，回到 348 行。

本批提交：`3fa1d10`（视图菜单）、`1ba26aa`（卡片与外壳错误）。
release `target/release/just-open.exe` 18,924,544 字节 sha256
`815eb6cb14c01dd46f9a701d9d1ccfaf48e47123b5468d73c54592395214eddc`；
门禁 8 lib + 1467 bin + 2 ignored 全绿，clippy 零告警。

## 五十七、2026-12-12 配置名与界面语言

- 配置的**解析键**与**显示名**分开：`Configure::name()` 仍是磁盘上的 `默认/只读/表格/十六进制/图片`
  （`[configuration]`、`--cmd config`、`by_name` 都按它解析），新增
  `configure::display_name(name)` 查目录（`config-default/readonly/table/hex/image`）。`Aspect::label()`
  也改成返回 `String`（`aspect-render/aspect-edit`）。四处显示点都改为显示名：标题栏芯片、
  切换列表、状态栏那枚可点击的配置药丸（`plain/strip.rs`，之前单独写死 `name()`，切英文后它
  是唯一还露中文的地方）、页面名（`status_place.rs`）与切换提示（`status.rs`）。
- `UTF-8 有损`、`二进制` 这类**状态的词**早就在 `status_place::label_of` 里翻过了，编解码器名
  （`UTF-8`、`GBK`）按码名原样穿过——库层（`src/encoding.rs`）不知道界面语言，翻译只能发生在
  显示处，这一条别倒过来做。
- 剩在非测试源码里的中文字面量已基本是**数据**（配置名、`mappings` 的 `纯文本/高亮` 别名、
  `#` 注释样例）与**注释**；再要「清零」就得连磁盘键一起改名，那是破坏格式的改动，不做。
- 测试钉住这个分界：`src/i18n/mod.rs::display_name_tests` 断言英文界面下显示 `Default`、
  `by_name("默认")` 仍是 `PLAIN_CONFIG`、切回简中又显示 `默认`。

本批提交：`1ba26aa`（卡片与外壳错误）、`2e0e2a0`（配置显示名）。
release `target/release/just-open.exe` 18,926,592 字节 sha256
`eae1a30f3ae14d9e8e11fc380065eb8f85f818b2688176df5a6615c76503e565`；
门禁 8 lib + 1468 bin + 2 ignored 全绿，clippy 零告警。

## 五十八、2026-12-12 繁體中文与按语言换字体链

- `zh-Hant` 全量目录（429 键）落地，**不是简繁字符映射**：檔案/資料夾/分頁/儲存/檢視/字型/預設/
  唯讀/佈景主題/訊息歷程/快速鍵 都是台湾用词；`重做/取消/表格/未命名/原始大小` 这类两字形相同的
  条目保持原文。用脚本扫过整份目录，确认没有任何简体字形残留。
- 字体链按语言取脸（`fonts::cjk_preference(locale)`）：简中 微软雅黑 → 繁中 **微軟正黑體
  `msjh`** → 日 **Yu Gothic**（次 Meiryo/MS Gothic）→ 韩 **Malgun Gothic** → 拉丁/西里尔语言
  回落到雅黑。加粗脸同样按语言选（`msjhbd`/`YuGothB`/`malgunbd`）。原因是字形共享、字面不同：
  一个中文字体画日文假名、韩文干脆画不出来（雅黑没有谚文）。切语言时置 `fonts_dirty`，
  由渲染循环重装字体栈并丢弃行缓存。
- `i18n::READY` 置 `true`：**界面语言**一行现在出现在 检视/视图 菜单里（显示当前语言的自身名称，
  如 `介面語言 (繁體中文)`）。`--cmd lang zh-Hant` 与设置文件 `[window] lang` 同样生效。
- 新增测试：目录键完全一致（既有）、繁体用词抽查、**每个语言的菜单栏在 520pt 最小窗口里放得下**
  （四标题按 13pt 实测宽度 + 间距 ≤ 300pt）、`cjk_preference` 首选脸、韩文/日文样本必须有宽度
  （宽度为 0 就是「该语言的字一个都没画出来」）。
- 实机：`lang=zh-Hant` 下 大綱/檔案/編輯/檢視、`預設 編輯` 芯片、`10 行`、菜单内 字型/字級/頁面亮度/
  符號大綱/介面語言 (繁體中文)/訊息歷程/自動換行/摺疊展開/大檔案自動載入/佈景主題/鍵位/永遠置頂
  全部繁体且字形正确。

本批提交：`212b83e`（目录+字体链）、`READY` 与测试同批。
release `target/release/just-open.exe` 18,977,792 字节 sha256
`3d9e9275af75391787032dbc2cf82c2ba03295aeebb0e78d071af11b24ca8d85`；
门禁 8 lib + 1472 bin + 2 ignored 全绿，clippy 零告警。
建造注记：`%TEMP%\jo-build` 里 serde_core/rustversion 的 `OUT_DIR` 曾因中途清理而残缺
（`couldn't find file …/out/private.rs`），`cargo clean -p` 也救不回，整目录删掉重建才干净。

## 五十九、2026-12-12 日文与菜单宽度

- `ja` 全量目录（429 键）落地，键集与 `en` 逐条相同（脚本核对 0 missing / 0 extra），用词取
  Windows 日文界面自己的说法：ファイル/編集/表示/元に戻す/やり直し/折り返し/読み取り専用/未保存/
  既定。整份目录扫过，无简体字形残留。
- **菜单宽度曾写死**：`MENU_W = 200.0`（`src/app/ui/menu_row.rs:47`），日文长行
  `現在のブロックを折りたたむ / 開く` 在弹窗右缘被切断——这是「最小窗口不截断」在菜单上的同类问题，
  只是它被窗口宽度掩盖了。六处 `set_width(Self::MENU_W)` 改为 `set_min_width`，弹窗按最长行变宽；
  新增测试 `no_menu_row_is_wider_than_a_popup_may_be`：每种语言所有 `menu-*`/`view-*` 无占位符标签
  按 13pt 实测宽度 + 72 内边距必须 ≤ 340pt（再宽就盖住它要盖的页面了）。
- 实机：`lang=ja` 下 アウトライン/ファイル/編集/表示、`既定 編集` 芯片、`6 行`、菜单
  フォント/文字サイズ/ページの明るさ/シンボルのアウトライン/表示言語 (日本語)/メッセージ履歴/
  折り返し/テーマ/キーバインド/常に最前面，长行完整。

本批提交：`efcd8f3`（日文目录）、`9c9d789`（菜单宽度）。
release `target/release/just-open.exe` 18,999,296 字节 sha256
`5365cd7bf0c9571367a60dcaa24171b4a969ead7d0544347c48a358a8e85ecd3`；
门禁 8 lib + 1474 bin + 2 ignored 全绿，clippy 零告警。

## 六十、2026-12-12 韩文

- `ko` 全量目录（429 键）落地，键集与英文逐条相同。用词取 Windows 韩文界面的说法：
  파일/편집/보기/실행 취소/다시 실행/줄 바꿈/읽기 전용/저장 안 됨/다른 이름으로 저장/항상 위에/기본。
  韩文没有单复数变化，和日文一样把 `select` 折成单句（Fluent 允许），不写死复数形式。
- 字体链早在第五十八节就按语言备好（`malgun.ttf` 首选、`gulim.ttc` 兜底、粗体 `malgunbd.ttf`），
  这轮只是把韩文放进 `ALL`/`source()`；`fonts_tests.rs` 里那条「雅黑没有谚文」的测试现在真的有了
  对照对象。
- 顺手补测试：`ko` 词表抽查（실행 취소/다른 이름으로 저장…/줄 바꿈/항상 위에/읽기 전용）、
  `from_code("ko")`/`("ko-KR")` 映射；`a_language_without_a_catalogue_yet_reads_english` 改用
  `de` 当反例（ko 现在有目录了）。
- 实机：`lang=ko` 下 개요/파일/편집/보기、`기본 편집` 芯片、`1:1 · 5줄`、`UTF-8 · 89 B 기본 · LF`；
  视图菜单 글꼴/글자 크기/페이지 밝기/기호 개요/표시 언어 (한국어)/메시지 기록/줄 바꿈/이 블록 접기 /
  펴기/모두 펴기/큰 파일도 통째로 읽기/테마/키 바인딩/항상 위에，最长行 `이 블록 접기 / 펴기` 不截断。

本批提交：`47797af`。
release `target/release/just-open.exe` 19,019,264 字节 sha256
`c28e9f264311ea4fc14ca122b38d0c108de323c8a9cbf5c58a4550da3ee9f7e3`；
门禁 8 lib + 1475 bin + 2 ignored 全绿，clippy 零告警。

## 六十一、2026-12-12 德文（第一种要单复数的语言）

- `de` 全量目录（429 键）落地。**这条线和日韩不同**：德语 `1 Meldung` 与 `3 Meldungen` 是两个词，
  所以 `notices-title`/`status-rows`/`status-items`/`status-tabs`/`unsaved-cost-window`/
  `replace-*`/`session-*`/`outline-title`/`find-*`/`notice-external-changed` 这些带 `select` 的条目
  全部保留分支，不像 ja/ko 折成单句。测试 `german_uses_its_own_words_and_its_own_plurals`
  同时钉住词表与「1 Meldung / 3 Meldungen」。
- 用词取 Windows 德文界面：Datei/Bearbeiten/Ansicht/Rückgängig/Wiederholen/Zeilenumbruch/
  Schreibgeschützt/Speichern unter/Immer im Vordergrund/Meldungsverlauf/Tastenbelegung/Standard；
  配置药丸用 `schreibgeschützt`/`bearbeiten` 小写（与 en 的 read-only/edit 同样处理）。
- 上一轮预告「德语会顶到 340pt 线」——**实测没有**：临时把阈值调到 0 打印过各语言最宽一项，
  de 最宽是 `menu-fold-block = Diesen Block falten` 91pt，zh-Hans 是 85pt，离 340pt 很远。
  这条线是给将来更长的语言兜底，不是德语的现实风险。
- 实机：`lang=de` 下 Gliederung/Datei/Bearbeiten/Ansicht、`Standard bearbeiten` 芯片、
  `1:1 · 6 Zeilen`（复数分支生效）、`UTF-8 · 90 B Standard · LF`。本轮桌面输入通道中途
  `COMPUTER_USE_PAUSED`，视图菜单截图没取到，菜单内容以键齐全 + 宽度测试为准。

本批提交：`1dc1552`。
release `target/release/just-open.exe` 19,139,584 字节 sha256
`535f2ca6af3420d56123131eae75bf8515b6792dc82150e5ca06869f4de0ed79`；
门禁 8 lib + 1481 bin + 2 ignored 全绿，clippy 零告警。

## 六十五、2026-12-12 巴西葡萄牙文

- `pt-BR` 全量目录（386 键，十种语言键集 0 missing / 0 extra，CJK 残留扫描 0 命中）落地。
  葡语两个复数类别（0 归 `one`），select 分支全保留。目录文件名带地区后缀
  `locales/pt-BR.ftl`，`Locale::PtBr` 的 `code()` 返回 `pt-BR`，`from_code("pt")`/`("pt-BR")`/`("pt-PT")`
  都映射到它（`pt-PT` 目前共用巴西葡语，这是有意的：欧洲葡语用词差异不大，真要分开另立目录即可）。
- 用词取 Windows 巴西葡文界面：Arquivo/Editar/Exibir/Desfazer/Refazer/**Localizar**（查找，不是
  «Encontrar»）/Substituir/Quebra automática de linha/Somente leitura/Estrutura de tópicos（大纲）/
  Registro de mensagens/Sempre visível/Padrão；标签页用 **guia**（不是 «aba»），配置药丸
  `editar` / `somente leitura`。`page-archive` 同西语处理，译作 **Compactado**，避免与「Arquivo」菜单重名。
- 上一轮预告的断言搬迁已落地：`a_language_without_a_catalogue_yet_reads_english` 的反例从 `pt-BR`
  换成 **`it`**——下一轮意大利文落地时，这句要再挪到还不存在的语言（例如 `nl`），否则守卫就失效了。
  这是这条测试的固定套路，别再忘。
- 实机：`lang=pt-BR` 下 Estrutura de tópicos/Arquivo/Editar/Exibir、`Padrão editar` 芯片、
  `1:1 · 6 linhas`、`UTF-8 · 90 B Padrão · LF`；Exibir 菜单 Fonte/Monoespaçada/Tamanho/Brilho da página/
  Estrutura de tópicos/Idioma da interface (Português (Brasil))/Registro de mensagens/
  Quebra automática de linha/Recolher / expandir este bloco/Expandir tudo/Ler arquivos grandes por inteiro/
  Tema/Teclas/Sempre visível，`ç`/`ã`/`õ`/`é` 渲染正常，最长行不截断。

本批提交：`feat: add a Brazilian Portuguese catalogue`。

## 六十四、2026-12-12 西班牙文

- `es` 全量目录（386 键，九种语言键集 0 missing / 0 extra，另跑了一遍「无 CJK 字形残留」检查，
  0 命中）落地。西语两个复数类别（0 归 `one`），select 分支全保留：`1 mensaje / 3 mensajes`。
- 用词取 Windows 西文界面：Archivo/Edición/Ver/Deshacer/Rehacer/**Ajuste de línea**（换行）/
  Solo lectura/Guardar como…/Esquema（大纲）/Registro de mensajes/Siempre visible/Predeterminado；
  配置药丸 `editar` / `solo lectura`。注意 `page-archive` 译作 **Comprimido** 而不是 «Archivo»，
  否则会和「Archivo」菜单同名，屏幕上出现两个「Archivo」。
- **这轮暴露的两处坑**：①`ALL` 常量是四空格缩进的数组字面量，用 8 空格缩进的 replace 会静默不匹配，
  结果 `Locale::Es` 只进了 `source()` 没进 `ALL`——症状是 `render(Locale::Es, …)` 全返回 `None`
  （目录编译进去了但 `with_bundle` 找不到它），测试报 `left: None`。改完先 `grep` 确认
  `ALL` 与 `source()` 各出现一次，别只看 replace 没报错。②`a_language_without_a_catalogue_yet_reads_english`
  这条守卫测试的反例原本用 `es`，es 落地后必须换成还没目录的 `pt-BR`——否则它测的是「已有目录的语言
  回落到英文」，等于没测。**下一轮 pt-BR 落地时，同样的断言要再挪到 `it`。**
- 实机：`lang=es` 下 Esquema/Archivo/Edición/Ver、`Predeterminado editar` 芯片、`1:1 · 6 líneas`、
  `UTF-8 · 90 B Predeterminado · LF`；Ver 菜单 Fuente/Monoespaciada/Tamaño/Brillo de la página/Esquema/
  Idioma de la interfaz (Español)/Registro de mensajes/Ajuste de línea/Plegar / desplegar este bloque/
  Desplegar todo/Leer los archivos grandes enteros/Tema/Teclas/Siempre visible，重音字母（ó/ñ/í）渲染正常。

本批提交：`feat: add a Spanish catalogue`。

## 六十三、2026-12-12 俄文（第一种四形复数）

- `ru` 全量目录（386 键，七种语言键集 0 missing / 0 extra）落地。俄语是第一个真正需要**四种**复数
  形态的语言：1 сообщение / 2 сообщения / 5 сообщений，且 0 归 `many`。所有带 `select` 的条目都写成
  `[one] [few] [many] *[other]`，测试 `russian_uses_four_plural_forms_not_two` 钉住 1 / 2 / 5 / 21 / 0
  五个值，正是「Fluent 而不是 format!」在 `src/i18n/mod.rs` 开头写下的理由第一次被验证。
- 用词取 Windows 俄文界面：Файл/Правка/Вид/Отменить/Повторить/Перенос по словам/Только чтение/
  Сохранить как/Структура/Журнал сообщений/Поверх всех окон/По умолчанию；配置药丸 `правка` /
  `только чтение` 小写。单位用 МБ/Б/мс。
- **写 `.ftl` 时踩到的坑（重要，后面 es/pt-BR/it 会再遇到）**：select 的箭头必须在花括号内，
  `{ $presets } ->` 是错的（会被当成两个占位符 + 顶层 variant 行，报
  `ExpectedCharRange { range: "a-zA-Z" }`，而且是**字节**偏移，按字符切会看错位置）。正确写法是
  `{ $presets ->` 换行后跟 variant，`}` 收尾。这次错在 `pack-imported`，导致全仓 100+ 测试一起红
  （catalogue 解析在 panic 里，任何用到语言的测试都会挂）。
- **顺手修掉一处真缺陷**：`--cmd lang` 的用法行是手写的
  `lang auto | lang en | lang zh-Hans`（`src/command.rs`），五种语言早已上线它却只认两种，读者在菜单里
  看到的语言在命令行里无从得知。改成 `fn lang_usage()` 从 `crate::i18n::ALL` 派生（英文排第一、其余
  字母序），并加测试 `the_lang_help_line_names_every_shipped_language`。注意：`--cmd` 需要**有活着的
  实例**才生效（没有窗口时报 `cannot reach just-open (port …)`），这是既有设计不是新问题。
- 实机：`lang=ru` 下 Структура/Файл/Правка/Вид、`По умолчанию правка` 芯片、`1:1 · 6 строк`、
  `UTF-8 · 129 Б По умолчанию · LF`；Вид 菜单 Шрифт/Моноширинный/Размер/Яркость страницы/Структура/
  Язык интерфейса (Русский)/Журнал сообщений/Перенос по словам/Свернуть / развернуть блок/Развернуть всё/
  Читать большие файлы целиком/Тема/Клавиши/Поверх всех окон。西里尔字形由 Segoe UI 画，字重正常，
  `cjk_preference` 对俄文走 `_` 兜底（测试里补了 Fr/Ru 两条断言）。命令行实测帮助行：
  `lang auto | lang en | lang de | lang fr | lang ja | lang ko | lang ru | lang zh-Hans | lang zh-Hant`。

本批提交：`feat: add a Russian catalogue`、`fix: derive the lang help line from the catalogues`。

## 六十二、2026-12-12 法文

- `fr` 全量目录（386 个消息 id，脚本核对七种语言一律 0 missing / 0 extra）落地。法语和德语一样是
  **两个复数类别**（`one`/`other`，且 0 归 `one`），所以带 `select` 的条目全部保留分支：
  `1 message / 3 messages`、`1 ligne / 3 lignes`、`1 occurrence / 3 occurrences` 等。
- 用词取 Windows 法文界面：Fichier/Édition/Affichage/Annuler/Rétablir/**Renvoi à la ligne**
  （换行不是直译的 « retour à la ligne »，而是 Windows 自己的名词说法）/Lecture seule/
  Enregistrer sous/Toujours au premier plan/Journal des messages/Fichier volumineux/Configuration。
  配置药丸沿用 en 的做法，`modifier` / `lecture seule` 小写。
- 排版按法文习惯用弯引号 `’`（`l’onglet`、`n’est`），`%` 与 `:` 前留普通空格（`100 %`、
  `{ $reason } : pour modifier…`），不是不断行空格；以后若要和 Windows 逐像素对齐，换成 U+00A0
  是一处小改。
- 实机：`lang=fr` 下 Plan/Fichier/Édition/Affichage、`Par défaut modifier` 芯片、`1:1 · 6 lignes`、
  `UTF-8 · 86 B Par défaut · LF`；视图菜单 Police/Chasse fixe/Taille/Luminosité de la page/Symboles/
  Langue de l’interface (Français)/Journal des messages/Renvoi à la ligne/Plier / déplier ce bloc/
  Tout déplier/Charger les fichiers volumineux en entier/Thème/Touches/Toujours au premier plan，
  最长行不截断（菜单宽度测试也已覆盖法语）。

本批提交：`feat: add a French catalogue`。

## 六十六、2026-12-12 意大利文（第十一种，语言矩阵收官）

- `it` 全量目录落地，脚本核对十一种语言对 `en.ftl` 一律 0 missing / 0 extra。意大利语是
  **两个复数类别**（`one`/`other`），`{ $count } messaggio / messaggi`、`scheda / schede`、
  `occorrenza / occorrenze` 等分支全部保留。
- 用词取 Windows 意文界面：File/Modifica/Visualizza/Annulla/Ripeti/**A capo automatico**（换行）、
  Sola lettura、Salva con nome、Sempre in primo piano、Registro messaggi、Struttura、Carattere（字体，
  不是 «font»）、Monospazio/Senza grazie、Scheda（标签页，不是 «tab»）、File grande。
- **一处结构改动的由来**：`src/i18n/tests.rs` 与 `src/i18n/mod.rs` 都撞上 350 行预算（371/352）。
  mod.rs 压掉两行注释；tests.rs 把 fr/es/pt-BR/it 四段同构的「本语言自己的词」测试并成一张表，
  并挪到 `src/i18n/tests/words.rs`（76 行）。注意声明方式：
  `#[path = "tests/words.rs"] mod words;` —— 本仓 `mod.rs` 引 `tests.rs` 的方式让普通
  `mod words;` 解析到 `src/i18n/words.rs`（会报 `failed to resolve mod words`），加 `#[path]`
  才指向子目录。表里用 `type Words = &'static [(&'static str, &'static str)]` 与 `type Row`
  两个别名，否则 clippy `-D warnings` 会因 tuple 复杂度报错。
- 守卫测试反例随语言搬迁：`a_language_without_a_catalogue_yet_reads_english` 里 `it` 从 En 改为 It；
  `each_language_names_its_own_cjk_face_first` 补 `faces(Locale::It) == "msyh.ttc"`；`--cmd lang`
  帮助行实测 `lang auto | lang en | lang de | lang es | lang fr | lang it | lang ja | lang ko |
  lang pt-BR | lang ru | lang zh-Hans | lang zh-Hant`。
- 实机（`lang=it`，即时生效、无需重启）：Struttura/File/Modifica/Visualizza；配置药丸
  `Predefinito modifica`；`4 righe`；`UTF-8 · 50 B Predefinito · LF`；视图菜单
  Carattere/Monospazio/Dimensione/Luminosità della pagina/Struttura/**Lingua dell'interfaccia
  (Italiano)**/Registro messaggi/A capo automatico/Comprimi / espandi questo blocco/Espandi tutto/
  Leggi i file grandi per intero/Tema/Tasti/Sempre in primo piano，最长行不截断。
- 门禁：`cargo fmt --check` / `clippy --all-targets -D warnings` / `cargo test` 全绿（1479 passed）。
  release 19,160,064 字节，sha256 `d401762f511eccc8131feac309a3fbba7e3610ddc4b4c56817a776d3d77d2e89`。

本批提交：`feat: add an Italian catalogue`。

### 语言矩阵到此结束

十一种语言 zh-Hans / en / zh-Hant / ja / ko / de / fr / ru / es / pt-BR / it 全部上线，
`READY = true`，设置文件 `[window] lang = auto` 读系统语言、回落 en；视图→外观的「界面语言」
一组下拉按各语言自身文字命名并可即时切换；终端/MCP/`--cmd` 输出固定英语。按目标约定**不做**
ar/he 镜像界面与 th/hi（换行与整形另立工程）。

## 六十七、2026-12-12 视图菜单的三个可见缺陷：一行勾、豆腐字、浮窗过宽

用户看截图提的三件事，逐个查根因：

- **语言子菜单每行都打勾**。`menu_view.rs` 里写的是
  `Some(tick(Glyph::Check, auto))` / `Some(tick(Glyph::Check, on))`，而 `tick` 收下第二参数
  只为决定「关时画自己的图标」——勾本身永远画。改成 `auto.then_some(Glyph::Check)` /
  `on.then_some(Glyph::Check)`：只有当前语言那一行有勾，行尾的灰列写明当前语言（与「字体」行
  同一套办法），行标签也回到纯 `界面语言`，不再是 `界面语言 (简体中文)`。
- **不同语言名有豆腐字**。逐个字体面实测（fontTools）：`msyh` 无韩文，`msjh` 无韩文与西里尔，
  `YuGothR/YuGothM/msgothic` 无简体与韩文，**`malgun.ttf` 只缺简体**——所以读者选哪种字体，
  语言菜单里必有一行方框。`install_fonts` 现在在读者字体之后续接 `msyh.ttc`、`malgun.ttf`
  两条回退（`"han-simplified"` / `"hangul"`），两面合起来覆盖 11 个语言名；只动比例字体族，
  文档正文字族不变。守卫测试 `the_language_menu_can_print_every_name_it_lists` 用
  `Fonts::has_glyphs` 逐语言断言——原来的 `the_reader_s_script_is_drawn_by_the_reader_s_face`
  量的是字宽，而缺字同样有宽度（方框），量不出来。
- **浮窗过宽**（`之前我不是更你说过这里要收窄吗`）。新弹窗首帧拿到的是整个屏幕宽，
  旧 `row_width` 于是每次 `clamp(160,420)` 都顶到 420：2200 px 的窗口里，视图菜单量到
  **874 px**（`docs/img/menu-view-before.png`）。现在一行量自己装的东西：
  `text_width(ui,label,shortcut)`（`painter().layout_no_wrap`，12.5/11.5pt）与
  `App::MENU_W` 取大、`MAX_ROW` 封顶；只在弹窗已经稳下来（`available_width ≤ MAX_ROW + 8`）
  时才跟着弹窗走，首帧一律从 `MENU_W` 起，弹窗因此不会被自己一帧的空旷撑开。
  同一张图同一天量到 **434 px**（`docs/img/menu-view-after.png`），并且父菜单与语言子菜单
  右缘对齐（子菜单行与行共用一条右边）。

**怎么拍的**（下一轮的人会用到）：隐藏桌面 `desktop:"background"` 起窗口、只接受 UIA 与窗口
消息，PostMessage 的鼠标点击 egui 不认；默认 GPU 外壳被 `PrintWindow` 抓成纯白。
可行的组合是 `--software`（`src/software_shell.rs` 的 softbuffer 路径）+ 隐藏桌面上
`PrintWindow` 截图，再加一份**临时**构建把 视图 菜单和语言子菜单强制展开
（`Popup::open_id` / `MenuState.open_item`，用一个标记文件开关，截完即回滚、不入库）。
「改前」那张是同一份临时补丁打在 `git worktree` 里的 `cbfd274` 上拍的。

门禁：`cargo fmt --check`、`clippy --all-targets -D warnings`、`cargo test` 全绿（1482 passed）。
本批提交：`5be02ac`（宽度与勾）、`6bc1beb`（字体回退）。

## 六十八、2026-12-12 韩文窗口里的中文方块、语言行的箭头位置

- **「到底是哪边不正常」：文档那条链，不是韩文字体。** 上一轮把「按语言换字体」做成
  「读者自己的字面优先」，界面那条链后来补了 msyh/malgun 两个补面，**文档的 sans/serif/mono
  与粗斜体链没补**，理由是「文档是另一张脸的事」——这个理由错了：文档用什么语言写，跟界面用
  什么语言毫无关系。实测：Malgun Gothic 有漢字（直、漢 都在）而没有简体字形
  （汉说们国书电脑网络这那么为什么 全缺），所以韩文窗口读简体中文就是方块；德/法/西/葡/意/俄
  的界面回退面恰好是 Microsoft YaHei，同一段字就正常——两边看着差异巨大，其实只差这一层。
- 改法：`scripts`（msyh 与 malgun 两个补面）接到**每一条**链上——`Proportional`、`Monospace`、
  `sans`/`serif`/`custom`、`bold`/`italic`/`bolditalic`。新测试
  `a_document_family_draws_the_han_the_reader_s_face_lacks` 在 `Locale::Ko` 下用
  `Fonts::has_glyphs` 逐族断言「汉字说们国书」；它顺带抓到编辑器的 `Monospace` 链也漏补，
  所以那一处一并补上（宽度测试看不出缺字，方块有宽度）。
- **语言行**：原先 `menu_button` 把箭头当按钮的 `right_text`，箭头落在标签和灰色答案列之间，
  可点的只有标签那一截——读起来是 `界面语言 › ……… 简体中文`，读者要求
  `界面语言   简体中文 ›` 且整行可点。现在这一行完全自绘（图标槽 + 标签 + 右缘箭头 +
  箭头左侧的答案列），`allocate_exact_size(width, ROW_H)` 拿整行的 `Sense::click()`，
  打开用 `egui::containers::menu::SubMenu::new().show(ui, &response, …)`——仍是 egui 自己的
  子菜单状态机（按、悬停、→ 键、同一时间只开一个），只是不再借它的按钮。箭头由
  `SubMenuButton::arrow_shape` 画，尺寸 8pt、`ARROW_W = 12` 记进行宽，否则箭头会画到行外被弹窗裁掉。
  打开时整行保持高亮（读 `MenuState.open_item`），否则读者看不出旁边那张表从哪来。
  新测试 `a_submenu_row_puts_the_arrow_after_the_answer_and_answers_anywhere` 从帧里的
  `Shape::Path` 取箭头矩形，断言每支箭头都压在某个答案列右侧、且不越出 `MENU_W`。
- 实机（`--software` + 隐藏桌面 `PrintWindow`，临时补丁强制展开、拍完回滚不入库）：
  `docs/img/korean-chinese-before.png`（韩文界面，简体 中文□□、汉字说们国书 全成方块，
  而 Traditional 漢字說們國書電腦網絡 正常）→ `docs/img/korean-chinese-after.png`（同一段字全部
  正常，한국어 한글 테스트 也正常）；`docs/img/menu-submenu-arrow.png` 是
  `界面语言　简体中文 ›`、整行高亮、子菜单 11 个语言名只有 简体中文 打勾。
- 门禁：`cargo fmt --check`、`clippy --all-targets -D warnings`、`cargo test` 全绿（1484 passed）。
  **踩坑**：MSYS bash 里 `CARGO_TARGET_DIR=/c/Users/...` 会被原生 cargo 当成 `D:\c\Users\...`
  （编译 17 分钟后产物落在 `D:\c`，把跑起来的旧二进制当成新版本白查了一轮），要写
  `CARGO_TARGET_DIR="C:/Users/..."`。
- 本批提交：`d5ab8fe`（文档链补面）、`cdef2eb`（子菜单行）。

## 六十九、2026-12-13 收掉报告里最后两条：`z` 折叠前缀、对话框期间的控制通道

上一轮之后 `docs/user-test-report.md` 只剩两条「留待下一轮」（B32、B10）。这一轮把它们和
「让控制通道看得见调色板与图标名」一起做完，报告从此没有开着的条目。

- **B10：`z` 前缀真的能折叠了**（`1a5989d`）。原先 Helix 键位里只认 `z j` / `z k`（视窗滚动），
  `z c` / `z o` / `z a` / `z M` / `z R` 被当成「零行滚动」吞掉。折叠状态在标签的 view 里，翻译器
  够不着，所以新增 `Step::Fold(FoldOp)`，用 `gn`/`gp` 已有的「寄存到拥有该标签的那一帧」的写法
  交给 host 执行（`helix_fold::request`）。`z M` 一次只折最外层（函数带嵌套块也只剩一行），
  打开外层时读者自己的内层折叠会回来（`folds_bulk.rs`）。`z t` / `z z` / `z b` / `z m`
  仍是吞掉——对齐视窗需要一个「把这行放到那个偏移」的绝对原语，而 `viewer_scroll::place`
  还没给；`docs/helix-parity.md` 里写明这一条。
- **B32：对话框开着时立刻作答**（`a1b9c0b`）。报告给的两条路（换自绘选择器、把对话框挪到线程）
  都太大，第三条更小也更诚实：对话框阻塞帧这件事改不了，但「窗口忙」可以马上说出来。打开对话框的
  只有 `src/app/ui/file_dialog.rs` 一处（所有 `rfd` 调用收口到这里），它在打开前置
  `static OPEN: AtomicBool`（`dialog::Native::open()`，`Drop` 清位），`src/control.rs` 的 accept
  循环看到标志就不再转发请求，直接答
  `error: a system dialog is open in the window; answer it (or press Esc) and try again`
  （`error:` 前缀 ⇒ 退出码 1）。不排队是有意的：读者关掉对话框时那份请求早已过期，
  悄悄执行比拒绝更糟。MCP 走同一个 client，一并覆盖。
  实机（debug，后台桌面）：`--cmd keys "C-o"` 弹出原生「打开」对话框后，`--cmd status`
  **0.121 s** 返回上面那句、退出码 1（原来要等满 20 s 才说「没回答」）；关掉对话框后恢复。
  注意 `keys` 的写法是 `C-o`，`Ctrl+O` 会被当成五个字符逐字打进正文。
- **调色板与图标名可读**（`7662bbd`）：`--cmd theme [name]` 每行 `名字\t#rrggbb`（24 个名字，
  半透明是 `#rrggbbaa`），`--cmd icons` 第一行 `icons\t29` 随后一行一个。名字表的唯一来源是
  新文件 `src/theme/theme_fields.rs`，包文件读键（`override_field`）改成调它的
  `fields::set`，所以「包里能写的名字」与「`theme` 能读的名字」是同一张表，`bg`/`panel`/`fg`
  旧别名双向都认。图标名放在 `src/app/ui/icons_names.rs`（`Glyph::name()` + `ALL`），
  测试断言名字唯一、小写词组、且 `ALL` 覆盖全部 29 个变体——这就是后面讨论「图标名称」时要用的口径。
- 顺手做的一次拆分：`src/theme/theme.rs` 插了 4 行就撞上 350 行预算（354 行），把
  `system_prefers_light()` 挪到 `src/theme/theme_system.rs`（问 Windows 的事和定义颜色的事本来就
  不该挤在一个文件里），回到 332 行。
- MCP：`fold`/`unfold` 本来就在表里，缺的是 `theme`/`icons`，已加（`f2fec5c`）。`--cmd help`、
  `tools/list`、解析器共用这一张表（`src/mcp/mcp_tools.rs`）。
- 门禁：`cargo fmt --check`、`clippy --all-targets -D warnings`、`cargo test` 全绿
  （1497 passed / 2 ignored，比上一轮 +6）。

## 七十、2026-12-13 发布物：zip、安装说明、单实例口径

- **包**（`scripts/package.ps1`）：构建 → 把 `just-open.exe`、`README.md`、四份许可证、
  `docs/install.md`、`docs/control.md` 放到 `dist\just-open-<version>-windows-x64\` → 压成同名
  zip，打印 exe 大小（对 30 MB 预算）与 zip 的 sha256。`-SkipBuild` 复用现有二进制。
  `dist/` 已在 `.gitignore` 里，产物不进仓库。实测：**19,144,704 字节的 exe（18.26 MB，预算内）、
  7.97 MB 的 zip**，sha256 `316bb6a19c3f25ea6a5e05ff6511a256d5d7b14f8eb9c17ca2104d3d55f85195`。
- **`docs/install.md`**：解压即用；运行条件（Win10/11 x64 + 需要
  `Microsoft Visual C++ 2015–2022 可再发行组件`，因为二进制导入 `VCRUNTIME140.dll`——这是 MSVC
  工具链的默认链接方式，`objdump -p` 实测的导入表里能看见）；`%APPDATA%\just-open\` 下每样东西
  是什么（settings.conf / places.txt / backup\ / syntaxes\ / control.txt / profiles\ / manifests\）；
  卸载就是删 exe 和那个目录；自己打包怎么打。
- **单实例口径**：不阻止第二个窗口，但只有**最后启动的那个**能被 `--cmd`/`--mcp` 驱动——后启动的
  把端口写进 `control.txt`，先启动的每 2 秒重读、对方端口还活着就让出（`src/control.rs::readvertise`）。
  这句写进 `docs/install.md` 与 README 的 Install 一节，因为它决定脚本驱动的是哪个窗口。
- README 里「7 个库测试 + 920 个二进制测试」这句早就过时（现 1497 个），改成「约 1,500 个」，
  不再跟着每次提交漂。
- 冒烟：把 zip 解压到临时目录，`.\just-open.exe --cmd status` 返回
  `no running just-open instance (…\control.txt)`、退出码 2——二进制能加载、控制通道客户端路径通。

## 七十一、2026-12-13 行号右边那条竖线：删掉

- 现象：行号列右侧一条贯穿正文高度的细竖线。`fb87f17`（"give the pictures their colour,
  size and zoom"）里加的，当时的理由写在注释里——"长文件的眼睛会越过 gutter"，于是用
  `palette.border` 在 `canvas.gutter - 4.0` 处拉了一条 `vline`，跨 `clip.y_range()`。
- 判据错了。gutter 是页边距，不是一栏；在页边距和正文之间拉满高线，等于给正文页画了个
  左边框，而这正好与"最大可视、少装饰"的核心相反。`viewer_rows.rs::paint_rows` 里那段已删，
  注释改成"不画这条线"的理由，免得以后又有人"补"回来。
- 侧栏与大纲面板的分界线（`app/ui/frame.rs` 的两处 `vline`）保留：那是两个真实面板之间的
  边界，不是页内的装饰线。

## 七十二、2026-12-13 上方两行收窄：40/36 → 34/30

- 判据来自并排截图（用户给的对图片）：记事本的 tab 行 ≈34 逻辑点、菜单行 ≈30，我方 40/36，
  两行多花 12 点。`theme.rs` 的 `CAPTION_H` / `MENUBAR_H` 改 34 / 30，并同步收内部的件：
  logo 24→20（中心 `left+18`）、tab 条左缘 44→32、tab 高 28→26、`+` 26×28→26×26、
  窗口按钮组左侧细线 `top+10..bottom-10`→`top+7..bottom-7`、hover 填充 `shrink2(2,4)`→`(2,3)`。
- 这两行的高度只有一个来源（`frame.rs` 的两处 Rect），没有别处硬编码或测试断言，所以是安全的。
- **没有截图自证**：本机 wgpu 窗口用 PrintWindow 抓出来是白的，之前那轮抓图是临时打补丁才成功，
  不值得为这 12 点再做一次。数值由常量直接决定，请以重启后的肉眼为准。

## 七十三、2026-12-13 状态栏的六问：窗口记住大小、换行与编码可选、字符数

- **默认窗口大小**（用户第①问）：`src/app/view/window_size.rs` 记 `%APPDATA%\just-open\window.txt`
  （`width = N` / `height = N`）；首帧先压到屏幕 94%×90% 以内再定位，之后每次尺寸变化（>1 s 节流）
  与关闭时写回。优先级 `JUST_OPEN_SIZE` > 保存值 > `1100×720`。理由：720 逻辑点在高 DPI 笔记本上
  只有屏幕一半多，但它是「小窗口也读得下 60 行 + 留白」的下限，不是上限；记住用户最后一次的答案
  比猜一个更准。
- **换行策略手动选**（第②问前半）：状态栏 `CRLF`/`LF` 药丸改成菜单（`Windows（CRLF）`/`Unix（LF）`），
  走新的 `App::set_line_endings(bool)`——原来只有 toggle，同值再点会白翻一次。菜单项带勾选。
- **编码手动选**（第②问后半）：同一排新增编码药丸（`UTF-8` / `UTF-8 BOM` / `UTF-16 LE` / `UTF-16 BE` /
  `GBK`），`App::set_encoding(label)`：**未修改**且是磁盘文件时按新编码重读（`Document::load_text_window_as`
  → `TextData::ensure_window_as`，`reload_tab_as` 复用整条重建路径），**已修改**时只把名字记到
  `TextData::encoding` 上供下次保存（重读会吃掉编辑）。`UTF-8 有损` 不进菜单：它是结论不是选项。
- **配置名**（第③问）：保留，但从「点一下换下一个」改成**菜单**（列出本标签可切换的配置并勾选当前），一个候选时不出现。判据：8 个配置在 `CONFIGURES` 里，盲循环等于替读者猜他要 JSON 还是 Markdown；而名字本身是他唯一能看到「这个标签正被哪种配置解释」的地方。`cycle_config` 随之删掉，`config_choices()` / `choose_config(index)` 成为唯一入口。
- **总行数**（第④问）：保留。判据：它是唯一的「文件规模一眼可见」线索，与字符数一起才能说明
  「这文件是宽还是长」；且它替换了旧版状态栏里的「已读 xx%」。
- **总字符数**（第⑤问）：加了，`facts_text` 末尾 `{ $count } 字` / `{ $count } chars`。计数是整篇
  walk，所以按 `(tab, 字节数)` 缓存在 `App::chars`，>4 MB 不计数（那时字节数才是该看的数）。
- 测试：`naming_an_encoding_reads_the_file_again`（GBK 字节按 UTF-8 读成替换符、再读回「中文」）、
  `an_edited_tab_keeps_the_encoding_for_its_next_save`（脏标签不重读）。
- **最大化卡顿的实测口径**（第⑦问）：见 `%TEMP%\just-open-stalls.log` 三行 311/385/417 ms
  （`inside` 只有 6/5/7 ms，`cpu` 34/7/10 ms），还原 436/444 ms——全在两次帧之间，是交换链/呈现
  路径（`Surface::configure` 一类），不是我们的绘制。本机是 OpenGL(glow) 后端 + 三块适配器
  （Intel Arc / Honor 虚拟显示 / IddDesk），虚拟显示器上这个数字会更大。

## 七十四、2026-12-13 抓图自检：状态栏开头那个孤零零的 `·`

- **怎么发现的**：把新状态栏真机拍下来看，右侧是 `· 109 B · 57 字    UTF-8    CRLF`——第一个 `·`
  左边什么都没有。`facts_text` 里每个前缀旗标（未保存／只读／大文件／多标签／RTL）都自带一个
  尾随 `  ·  `，再由 `format!("{dirty}{binary}...  ·  {bytes} B")` 接一处硬写的分隔符；干净文件
  所有旗标为空，于是分隔符前面没有东西可分隔。
- 改法：先拼 `head`，`trim_end_matches(SEP)`，`head` 为空就不加前导分隔符。新测试
  `a_clean_file_does_not_open_with_a_lone_separator`（`status_tests.rs`）断言不以 `·` 开头、
  以 `6 B` 开头，且脏标签时 `·` 回来。**注意行预算**：`status_place.rs` 一度 353 行越过 350，
  注释压到两行后 350 正好卡线。
- **抓图配方（更新，下次别再踩）**：`--software`（`src/software_shell.rs`）+ PrintWindow 能抓到
  非白图，但 **PowerShell 进程必须先是 DPI 感知的**：不声明 `SetProcessDPIAware()` 时
  `GetWindowRect` 返回 1100×720（逻辑），`PrintWindow` 就按这个尺寸给 DC，应用按 2200×1440
  物理渲染 → 底部被裁掉，看起来像「状态栏没画」。声明后 `GetWindowRect` 得 2200×1440，
  底部 90 px 裁出来就是完整一行。
- 另外：**单实例锁按 `%APPDATA%\just-open\control.txt` 认**，所以自检实例用
  `APPDATA=<临时目录> ./target/release/just-open.exe --software <file>` 起第二份，
  不会顶掉读者自己那份，也不会偷走控制通道。

## 七十五、2026-12-15 改名：just-open → Silens（已提交）

- 起因：名字定下来了（**Silens**，拉丁 `silere`「静默」的现在分词）。用户要求先改名，图标和界面文字留到之后单独议。
- 范围（实测）：`src/` 140 处 / 92 文件；`docs/` 183 处；脚本 12 处；合计 427 处 / 133 文件。
- **新增 `src/paths.rs`，数据目录收在一处**：
  - `DIR = "silens"`，`OLD = "just-open"`（旧名只在这一个文件里出现）。
  - `under(base)`：新目录不存在而旧目录存在时，把旧目录**整棵拷贝**过去一次；**不删旧目录**，回退旧版仍能找到文件。
  - `profile()` = `%APPDATA%` 或 `~/.config`；`cache()` = `%LOCALAPPDATA%` 或 `~/.cache`。
  - 四个落点改用它：`src/control.rs`（`control.txt`）、`src/settings/settings/file.rs`（`settings.conf`）、
    `src/app/control/backup.rs`（`recovery/`）、`src/app/control/startup.rs`（`mappings.conf`）。
    `places.txt`/`window.txt` 本来用 `settings.with_file_name`，跟着走，无需改。
  - 自带测试 `a_missing_new_directory_is_filled_from_the_old_one_once`（临时目录内造旧目录、验证拷贝、验证旧目录不被改写）。
- 其它落点：`Cargo.toml` 包名；窗口标题两处 `src/software_shell.rs:198`、`src/text/renderer.rs:227`（写 `Silens`，首字母大写）；
  `src/mcp/mcp.rs:27` 的 `SERVER`；`src/text/data_images.rs:15` 的 data URI scheme；`src/text/highlight_syntect.rs:75` 的主题名；
  `%TEMP%\silens-*.log`；测试临时目录 `silens-tests`。
- 脚本：`scripts/package.ps1`、`scripts/release.ps1`、`scripts/run.ps1` 全部改成 `silens.exe` / `silens-<ver>-windows-x64.zip`。
- 文档：README、`docs/*`（`docs/handoff.md` 的历史条目保留旧名，只加顶部提示）、`本项目.md`。
- **故意没动**：`scripts/make-fixtures.py` 与 `tests/data` 中的示例文本——那是「被打开的文件内容」，不是产品标识；改它会改变 fixture 字节数、连累一批断言。
- 界面文案（11 种语言）里没有产品名（只出现在日志路径），所以无需重译。

## 七十六、2026-12-15 菜单文案与菜单图标（已提交）

上一轮我列了一张六条的「菜单文字体检」表，其中两条被读者驳回，正确的是：

- **「目录」和「符号大纲」是两个不同的面板**：`menu-outline`（`src/app/ui/menu.rs:23`）是左边文件侧栏的开关
  （Ctrl+B，没有会话时先选文件夹），`view-outline`（`src/app/ui/menu_view.rs:58`）是 `toggle_outline()`
  （`src/app/ui/outline_panel.rs:191`）的符号大纲面板。名字不同是对的，**不是同一件事，不改**。
- **Helix 键位不提供帮助**是设计，不是遗漏：键位组合无穷多，帮不完。帮助菜单不动。

读者随后又纠正了两条措辞，以他的为准：`查找与替换` 太啰嗦，**只写「查找」**（en `Find`、zh-Hant `尋找`）；
`打开大文件时整份载入` 不如**「大文件自动整份载入」**（en 保留 `Load large files whole`）。理由是这两行本来就短，
加字把菜单撑宽，而「查找」后面要替换什么，菜单项不需要替读者说出来。

实际改了三份语言、三个键（其余八种语言措辞是它们自己的，不动；en/zh-Hant 同步以保持平行）：

| 键 | en | zh-Hans | zh-Hant |
|---|---|---|---|
| `menu-edit-find` | Find | 查找 | 尋找 |
| `view-fold` | Fold/unfold this block | 折叠/展开当前块 | 摺疊/展開目前區塊 |
| `view-large-file` | Load large files whole（保留） | 大文件自动整份载入 | 大檔案自動整份載入 |
| `view-on-top` | Always on top（保留） | 总在最前 | 總在最前 |

「永远置顶」是直译，Windows 惯用语是「总在最前」，这条读者没有反对。`view-fold` 只去了斜杠两边的空格——
一项里写两个动作是对的，它就是一个开关，不需要拆。

**补菜单图标**（读者：之前漏掉的各项都要有图标）。新增四个字形，全部按 `icons.rs` 的老规矩画
（16 点方框、1.5 描边、不填色、随文字取色），点表在 `icons_ink.rs`，名字在 `icons_names.rs`：

| 字形 | 形状 | 用在哪 |
|---|---|---|
| `Size` | 一个 A 加一支上下双头箭头 | 视图 → 字号（`menu_step_row`） |
| `Brightness` | 一个太阳（圆盘 + 八道光芒） | 视图 → 页面亮度（`menu_step_row`） |
| `Language` | 一个地球（外圈 + 赤道 + 两条经线） | 视图 → 界面语言（子菜单） |
| `Settings` | 两条滑杆各带一个圆点 | 文件 → 打开配置（原来错用 `SaveAs` 的图标） |

其余各处本来就有图标（文件、编辑两栏是齐的），主题/键位/最近文件是「数据行」，用 `●` 或文件名当答案，
按设计不画图标。顶栏最左那个「目录」是工具栏按钮不是菜单行，这次没有动。

`src/i18n/tests.rs:52-55` 的样例断言钉住两条原文，改文案必须同步；`icons_names_tests.rs` 里 `ALL.len()`
从 29 改成 33（那个断言就是「加了字形要登记」的哨兵）。四个新字形先用 `.agents/` 下的临时脚本按同一点表
放大 8 倍画出来看过形状（A↑、太阳、地球、滑杆都认得出），脚本看完即删，不进仓库。

## 七十七、2026-12-15 图标：一笔墨、一道青丝，收成一个「S.」

- 最终选定 `docs/design/icon-finalists.png` 第二种「S.」：粗笔画从墨色 `#1B1B1B` 渐变到
  `#0067C0`，细线从 `#78A5D7` 渐变到 `#1370C5`，在 S 的腰部两股拧在一起，末尾落一个蓝点
  （`#0067C0 → #1370C5`）。背景全透明，浅色底是用「轻」。一粗一细两股丝线在腰上相绞：
  像把一句未说完的话轻轻收住，也像笔锋带起的一缕青烟。
- 源文件是 `assets/icon-256.png`（256×256 RGBA）与 `assets/icon.ico`（16/24/32/48/64/128/256
  七帧）；生成几何先按 512 网格画、2048 超采样再按 86% 画布裁切。换图标时这两个文件一起改。
- 窗口左上角/任务栏的图标由 `src/text/renderer.rs` 的 `app_icon()` 用 `include_bytes!("../../assets/icon-256.png")`
  解码后塞进 `egui::IconData`，经 `ViewportBuilder::with_icon` 生效（egui 默认图标是黑底白字「e」）；
  单测 `the_app_icon_is_the_bundled_transparent_mark` 钉住 256×256、透明边角。窗口内标题栏那个
  占位 `J` 徽记不在本次范围，下一轮随标题栏一起换（已由第七十八节完成）。
- 可执行文件的图标与文件属性由根目录 `build.rs` + 构建依赖 `winresource` 0.1.31 嵌入：
  `set_icon("assets/icon.ico")`，`FileDescription`/`ProductName` 都是 `Silens`，
  `OriginalFilename` 为 `silens.exe`；`cargo build --offline` 后从 `target/debug/silens.exe`
  用 `ExtractAssociatedIcon` 取出 32×32 核对过是同一个 S。依赖登记在 `docs/dependencies.md`
  「构建期依赖」。

## 七十八、2026-12-15 标题栏左上角图标、CI 与 GitHub 发布

- `src/app/ui/tabs.rs` 的占位 `J` 徽记换成
  `egui::Image::new(egui::include_image!("../../../assets/icon-256.png"))`，在标题栏左缘画
  24×24 逻辑点的透明底 S.；和 exe 图标用同一个 `assets/icon-256.png`。图片加载器在
  `src/text/renderer.rs` 与 `src/software_shell.rs` 启动时已安装。`--software` 临时配置实机
  PrintWindow 抓图核对过左上角显示 S.（抓图脚本与图只在 `.agents/`，未入库）。
- 新增 `.github/workflows/ci.yml`：`windows-latest` 上 checkout、stable 工具链（rustfmt/clippy）、
  缓存后跑 `scripts/check.ps1`，push `main` 与 PR 触发；README 同步去掉「No CI」字样。
- 文档里的本机用户名 `yanho` 脱敏成 `someone`（`docs/handoff.md` 两处、`docs/helix-parity.md` 三处）。
