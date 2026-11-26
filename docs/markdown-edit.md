# Markdown 配置：源锚定的投影编辑器

Markdown 配置不是"渲染视图 + 源码视图"两套东西，而是**同一个文件的两种投影**。页面上的每一个字符都对应文件里的字节，页面上的每一次操作都是对字节区间的替换。这条规则是这个配置能继续加功能（加粗、标题、插表、改图片）的前提。

## 已实现

| 构件 | 位置 | 作用 |
| --- | --- | --- |
| 选区 | `src/configure/markdown/select.rs` | `Selection { anchor, head }` 只存字节；`visible()` 把选区翻译成每个 run 的字符区间 |
| 屏幕点 → 字节 | `page::offset_at` / `flow::Drawn::char_at` | 最小面积 run 命中，再用 galley 的 `cursor_from_pos` 换成字符，最后加 run 的源偏移 |
| 页面流 | `src/configure/markdown/flow.rs` | `map::blocks` → `Drawn { run, rect, block, galley }`，块级家具（围栏底面、引用竖条、分隔线）由源码算出 |
| 页面光标/底纹 | `src/configure/markdown/page.rs` | `bands`/`caret` 用真实 galley 画，不估宽度 |
| 隐形输入汇 | `typing.rs` + `apply.rs` | 零尺寸无边框 `TextEdit` 持焦点与 IME；按键变成 `Command::Edit { span, text }` |
| 不重绘的输入 | `Page::{refresh, stale, settle, marker}` | 打字只改文件，画面留旧快照；离开页面或命令后重投；画面落后时角上写 `未刷新` |
| 一步撤销 | `side::edit_span` | 每次提交是一次 `doc.session(true)…replace_range…session(false)` |

## 与旧页面的差异（尚未消除）

`JUST_OPEN_FLOW_DRAW=1` 时由我方 `flow` 绘制，默认仍走 `vendor/egui_commonmark`。

旧页面的观感不是靠数字表算出来的，而是 egui widget 流的产物：`elements::block_gap` 用一个"太宽而行不进"的控件制造块间距，`newline` 用一个 1 pt 的 `\n` 标签换行，`bullet_point` 用 `allocate_exact_size` 画圆点，`code_block`/`blockquote` 各有自己的底色与内边距。我方现在的 `Shape` 字号/间距表只是逼近这些值，因此标题留白、列表缩进、代码块内边距仍有肉眼可见的差别。

## 下一步（按顺序）

1. `flow::drawn` 改为**调用** `egui_commonmark_backend::elements` 的 `block_gap`/`newline`/`bullet_point`/`code_block`/`blockquote`/`rule`，每个 run 用 `ui.label` 落笔，然后用 `response.rect` 回填 `Drawn`；`Shape` 估算表删除。
2. 加**观感基线测试**：同一 fixture 下比较 vendor 页面 `split_points` 的 `vstart/vend` 与 flow 的块矩形（top/height/left），容差 ≤1px。通过之前不切默认。
3. 表格格子的二维几何（列宽/行高/边框）与"点格子进格子"。
4. 图片按源区间（`![alt](src)`）与真正的贴图。
5. 删除 `vendor/egui_commonmark` 的全页绘制路径，重建 release 交验。

## 验收标准

- 加上"基线测试"后，flow 与 vendor 的块几何逐块 ≤1px；
- 打字时不重排、不跳动；离开块、命令、显式刷新后重投；
- 每次编辑一步可撤销；
- 全程 `cargo fmt --check`、`cargo clippy --all-targets --locked -D warnings`、`cargo test --locked` 绿，自有 `.rs` ≤350 行。

## 进展记录

- 表格已按网格排布：`flow_table::laid` 两趟量列宽/行高，`flow::drawn` 的每个 run 有独立矩形，列在多行之间左边界一致（`7fe81b2`，实机截图确认）。
- 点格子即得到该格字节：`a_click_inside_a_table_cell_names_a_byte_of_that_cell` 断言 `page::offset_at` 落在该格源区间内（`14e3f24`）。
- 绘制原语已从 vendor 导出（`block_gap`/`newline`/`bullet_point`/`code_block`/`blockquote`/`rule`，`606742a`），下一步让 `flow::drawn` 直接调用它们并回填真实矩形。
- 尚未完成：观感 ≤1px 基线测试、图片按源区间、删除 vendor 全页路径。
## 现状（2026-11-26 18:50，`167a052`）

页面已由 `flow_draw::laid`（widget 版）绘制，vendor 全页分支已删除；点击/选区/光标/`未刷新` 都走源码字节区间。
标记（`•`/`☐`/`☑`）已落笔，表格 run 按自身文本宽度放置，三行三列实测按列对齐。

**下一处改动**：`src/configure/markdown/mod.rs:237-253` 先 `flow_draw::laid` 再画饰面，并把 `flow::furnish` 改成吃 `(&[map::Block], &[Drawn], &Palette)`；饰面要低于文字，用 `Page` 保存的上一帧矩形（加 `rects()` 访问器），首帧无饰面可接受。之后才能做表头底色、行线、代码块语言行，再逐块对照 `%TEMP%\baseline\page-top.png`。
