# egui_commonmark（打过补丁）

来源：crates.io `egui_commonmark` **0.26.0**，上游仓库 <https://github.com/rerun-io/egui_commonmark>，
许可证 MIT OR Apache-2.0（两份 LICENSE 在本目录）。

## 为什么收进来

列表项内容用 `ui.horizontal_wrapped` 从**列表左边距**开始排版，折行后的第二行回到左边距、落在标记下方，
而不是落在**文字列**下方（用户原话："刀。直接跳到最左边"）。Quick Look / Zed 都是悬挂缩进。
这两个函数分别在本 crate 与 `egui_commonmark_backend` 里，所以两个都收了。

## 改了什么（每处都以 `PATCH(just-open)` 注释标出）

### `src/parsers/pulldown.rs`

1. **`item_list_wrapping`（悬挂缩进）**：条目内容从
   `ui.horizontal_wrapped(..)` 改成 `ui.horizontal_top(|ui| ui.horizontal_wrapped(..))`。
   外层容器从**当前光标**（`start_item` 画完标记之后的位置 = 文字列）开始，内层折行流因此以文字列为
   左边缘。行内排版仍是 `horizontal_wrapped`，混排不受影响。
2. **`TagEnd::Heading` 之后（标题细线）**：H1/H2 下方画一条 1 px 细线（`noninteractive.bg_stroke` 色）。
   **按行分配**（`allocate_exact_size`），不加额外间距 —— 试过用 `ui.cursor()` 定位，但 `End(Heading)`
   那一刻行还没排版、光标仍在标题顶部，线会落进字里（审计表实测 y=17，而文字占 15..42）。
3. **表格（`TagEnd::TableHead` 之后的表头行）**：表头每个单元格也在底边画 1 px 细线，与正文行一致；
   原来表头与首行之间没有分隔。表头底色用 `faint_bg_color`，整个表格去掉 `Frame::group` 外框。

### `src/parsers/pulldown.rs`（段间距）

4. **`TagEnd::Paragraph`**：在列表**之外**补足 1 em 的间距（`paragraph_spacing = px(16.)` 于 16 px
   正文，即 1 em），列表内部不加，所以列表项之间仍是紧的。同时标题结束补 0.2 em，使标题下边距
   叠加块间距后约等于 Zed 的 12 px（0.75 em）。

### `src/lib.rs`

3. **`List::start_item`（标记列宽）**：删掉原来那句 `ui.add_space(4.0)`。标记列现在由 backend 自己
   算成一个 em（含布局间距），这里再加一笔就会变成约 1.4 em，看上去像两个汉字宽。
4. **`viewer_cache` / `SplitPoint` 无条件导出**：页面要在「点中的那一块」上盖一个编辑器，需要
   viewer 已经记录的块边界。上游把这两个名字藏在 `macros` 特性后面（本文件下方那句
   `#[cfg(feature = "macros")] pub use egui_commonmark_backend`），这里无条件再导出一遍。
5. **绘制原语再导出**：页面自己的流程要用 viewer 的那几个原语（`block_gap`、`newline`、
   `bullet_point`、`bullet_point_hollow`、`number_point`、`code_block`、`blockquote`、`rule`）
   画每一块，这样节奏不可能与已认可的观感跑偏。`egui_commonmark_backend` 只是
   `[patch.crates-io]` 的一条，名字在本 crate 里不可见，所以从这里再过一遍。

## 配套改动

标记几何、标题阶、代码块标题行都在 `vendor/egui_commonmark_backend/PATCH.md`。

## 上游如果修了

把同一处改动提给上游；合并后删掉本目录与 `Cargo.toml` 的 `[patch.crates-io]` 即可。
