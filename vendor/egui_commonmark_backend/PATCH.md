# egui_commonmark_backend（打过补丁）

来源：crates.io `egui_commonmark_backend` **0.26.0**，上游仓库 <https://github.com/rerun-io/egui_commonmark>，
许可证 MIT OR Apache-2.0（两份 LICENSE 在本目录）。

## 为什么收进来

标记（`•` `1.`）的几何、标题阶、代码块标题行，都是**观感**问题：上游能用，但和 Quick Look / Zed 差一档。
这些函数全在本 crate 里，所以按 `vendor/zed` 的方式收进来改。

## 改了什么（每处都以 `PATCH(just-open)` 注释标出）

### `src/elements.rs`

1. **`bullet_point` / `bullet_point_hollow`（圆点）**：圆点画在标记列的**中心**（`rect.center()`）。
   上游把圆点画在 4 空格框的正中、序号右对齐，导致同级两种列表看起来一个居中一个贴右；
   现在标记列统一为**一个 em**，圆点居中、序号右对齐，两者右缘一致，文字列相同。
2. **`number_point`（序号）**：
   - 不再用 `painter.text(.., Align2::RIGHT_CENTER, ..)` 画在盒子中央 —— 数字比中文矮，居中后
     看起来又小又高一截（用户原话："一高一低"）。改成**参与行布局**（`add_space` 右对齐 + `ui.label`），
     与条目文字共享同一条基线；
   - 列宽包含布局间距：`pad = em - 标记宽 - item_spacing.x`，所以"列 + 间距"合计**恰为一个 em**
     （13 pt 字号 = 一个汉字宽）。之前只改盒子宽度，间距叠加上去仍是 ~1.4 em，用户看到的是"两个汉字宽"；
   - 标记仍是普通 `Label`（`1.` 可以被一起选中、复制，符合"这一行包括序号"的预期）。
3. **`code_block`（代码块标题行）**：`lang` 参数 + 一行手写标题行：
   - 标题行高度 = 小字号 + 4 pt（不是整行文本，否则语言与代码首行之间空太宽）；
   - 语言在行内垂直居中、左对齐、等宽小字、`weak_text_color`；
   - 行底一条 1 px 细线，把标题和代码分开；
   - 背景框从**标题行顶部**画起（`Rect::from_min_max(pos2(frame_rect.left(), block_top), frame_rect.max)`），
     所以语言标签在框内，而不是光秃秃地浮在框上。
4. **复制按钮**：y 坐标用标题行的**中线**（`header_centre`），与语言标签同一行；原来贴在代码框顶边，
   标题行出现后就对不齐了。

### `src/misc.rs`

5. **`Style::to_richtext`（标题阶）**：不再用 `Heading`/`Body` 线性插值，改成显式倍数表：
   **h1 1.80、h2 1.40、h3 1.20、h4 1.05、h5 0.92、h6 0.88**（相对正文，全部加粗）。
   这些倍数是拿 Zed 的 markdown 预览与 macOS Quick Look 的截图上量出来的（字高 / 正文字高）。
   原插值让 h1 只有 1.32×，看起来只是"加粗的段落"。
   `level` 在这是 **0-based**（0 = h1）—— 第一版按 1-based 写，h1 反而比 h2 小，截图立刻暴露了。

### `src/misc.rs`（这次新增的两条）

7. **`Style::to_richtext`（行高）**：正文 `line_height(1.5 x size)`、标题 `(1.25 x 自身字号)`，
   取自 Zed 源码 `with_preview_overrides`（`paragraph_line_height = relative(1.5)`、
   标题 `line_height: relative(1.25)`）。**已知限制**：标题 1.25 实际不生效 —— egui 取
   **实测结论（修正早先说法）**：标题 galley 高度 = 28 pt，字号 22.75 → 1.23x，说明 1.25 **确实生效**。
   审计里看到的 43 是标题**之后那个空行 run** 的高度（它沿用默认行高），也就是标题块"看起来更松"
   的来源，与字形行高无关。正文行高同理：改 1.5 后 20 pt / 13.3 ≈ 1.5x。
8. **链接下划线**：`hyperlink_to` 之后补一条 1 px 横线，颜色是 `hyperlink_color` 的 0.5 透明度，
   对应 Zed 的 `underline: color(accent 0.5), thickness: 1 px`。

### `src/pulldown.rs`（由本 crate 的 `misc.rs` 调用处）

6. **代码块调用点**把 `self.lang.as_deref()` 传给 `code_block`，语言标签由此而来。

## 试过但不成立：把换行块高钉成"一个正文字行"

目标：Zed 的预览里块高 = 行数 x `line-height`，与字体无关；我们的块高来自 `ui.label("\n")`，
一个 `\n` 的 galley 是**两行**，每行取 `max(字体自然行高, 指定 line_height)`。

实测（审计 `dump_the_geometry`）：

| 尝试 | 标题后的换行 run | 正文中的换行 run | 整页 |
|---|---|---|---|
| 原始 `label("\n")` | 43 | 30 | 929 |
| 指定 `line_height(0.75em)` | 38 | 20..30 | 810 |
| 指定 `line_height(1.5em)` | 43 | 40 | 1068 |

结论：`line_height` 在 epaint 里**只能抬高、不能压低**行盒（下限是字体的 ascent+descent），
所以"块高与字体无关"在 egui 现有 API 里做不到；两次尝试都只让数字变得**不确定**（同样的
`0.75em` 在标题上下文给出 38、在正文给出 20），因此都已回退。

真正的做法需要换排版模型：块尾不用占位 label，而是"文字 + 精确 `add_space`"（Zed 用
element margin，浏览器用 CSS 块盒）。那是 vendored 行机器的结构性改动，不在观感打磨范围内。

## 第二次尝试（也回退了）：让 break 不占高度，间距我们自己加

把 break 换成 `Label(RichText::new("\n").size(1.0))` 后，break 的高度从 43/30 直接降到 **2 pt**，
整页 929 → 608 —— 这一步是成立的：**断行高度可以与字体无关**。

但接着把段落 1 em、标题 0.75 em 的间距加在 `TagEnd::Paragraph` / `TagEnd::Heading` 里，
测量显示**间距完全没有生效**（段落 1 末行 y=68、段落 2 y=69，间隔 1 pt）。原因是这些回调运行在
`horizontal_wrapped` 的流里 —— `ui.add_space` 在水平布局中推进的是**水平**方向，不是垂直。

所以正确的落点是**垂直容器那一层**：块间距必须在结束 `horizontal_wrapped` 之后、由外层垂直到
布局来加（也就是 `item_list_wrapping` 与块循环所在的层级），而不是在块结束事件里。这是下一步的
起点，两个实验已全部回退（工作区停在 `c08aec9`）。

## 块高是怎么变成可计算的（已落地）

两步，都在 `elements.rs`：

1. **断行变便宜**：`newline` 从 `label("\n")`（两行 galley，行盒取字体自然行高：段落里 30 pt、
   标题后 43 pt）改成 `Label(RichText::new("\n").size(1.0))`，实测 **2 pt**，与字体无关；
2. **间距变显式**：新增 `block_gap(ui, gap)` —— 放一个撑满宽度的占位 widget，它在 wrapping flow
   里放不进当前行，于是换行、留下正好 `gap` 的垂直空白。段落 1 em、标题上 1.5 em、标题下 0.75 em、
   列表尾 0.75 em、代码块 1 em 全部走它。

审计（`dump_the_geometry`，800 x 600 视口，fixture 全文）：

| 项目 | 旧模型 | 新模型 |
|---|---|---|
| 断行高度 | 43 / 30 | **2** |
| H1 上方 | 0 | **20**（1.5 em）|
| 段间距 | 全局 item_spacing | **13**（1 em）|
| 页高 | 929 | **921.5** |

**坑**：在嵌套 ui（列表项、代码块容器）里直接调 `block_gap` 会让占位 widget 被排在父布局同一行，
把页面横向撑到 1600 pt。所以嵌套上下文只登记 `pending_block_gap`，由外层事件循环消费（同一个文件
里 `show` 的循环头）。

## 上游如果修了

把同一处改动提给上游；合并后删掉本目录与 `Cargo.toml` 的 `[patch.crates-io]` 即可。

## 已知未做

- 表格仍是 `egui::Frame::group` 外框 + `Grid::striped`，未改成 Zed 的"灰底表头 + 行间细线"；
- 引用块文字仍与正文同色（Zed 会降到 `text2`）。
