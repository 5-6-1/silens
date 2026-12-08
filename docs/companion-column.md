# 伴随列与源码对照

给 agent 看的施工计划与取舍记录。用户能读到的版本在对话里，不在这个文件里。

## 要做什么

右侧那一列（今天叫「符号大纲」）改造成**可换内容的伴随列**：

```rust
enum Companion {
    Outline, // 大纲：Markdown 标题 / 文本符号扫描
    Source,  // 源码：等宽、行号、可编辑
    Info,    // 信息：图片尺寸、格式、位深、大小
}
```

每个配置声明自己能提供哪些伴随列；`settings.compare`（视图 → 对照，`--cmd compare on|off`）决定
「在能提供 `Source` 的配置里，伴随列显示源码而不是大纲」。

四个配置上源码对照：Markdown、表格（csv/tsv/tab/psv）、SVG、JSON。图片给 `Info`。默认与只读沿用
`Outline`。十六进制不做。

## 关键约束（架构事实，别再试错）

- 绘制唯一入口：`src/app/view/viewer.rs::view(ui, doc, id, settings) -> ViewOutcome`；
  设置结构 `ViewSettings`（`src/app/view/viewer_settings.rs`）里带 `&mut` 的缓存有：
  `rows: &mut RowCache`、`wrap_cache: &mut Option<WrapMap>`、`wrap_width: &mut f32`、
  `wrap_pin: Option<&mut Option<usize>>`、`folds`、`syntax`、`followed: &mut usize`、
  `row_width`、`brackets`、`complete`。
  **两个 pane 同帧绘制就必须各有一套这些缓存** —— 这是阶段 1 的全部工作量。
- 输入门在配置侧：`src/configure/plain/input.rs`（指针）、`pointer.rs`、`apply.rs`、`keys/`。
  纯文本绘制在 `crate::app::view` 是库，可直接复用；**输入要按 pane 归属**，否则一次按键插两次。
- 纯文本 body 现在写死 `let index = self.active`（`src/configure/plain/body.rs`），
  且读 `self.find.*`、`self.settings.*`。做 pane 化时先把它参数化成 `viewer_body_at(index, pane)`。
- 版面顺序在 `src/app/ui/frame.rs::frame_body`：侧栏 → 大纲列（`outline_width` clamp 160–520、
  ≤正文 60%）→ `find_band`。伴随列在这里扣宽度，**必须在正文之后注册命中测试**（后注册者赢）。
- Markdown 自己的列在 `src/configure/markdown_outline_panel.rs::widths/outline_column`
  （`MEASURE = 780.0`、`MARGIN = 28.0`），它的 `outline_width` 只在 `outline.len() > 1` 时非 0。

## 阶段

1. **Pane 抽取**：`TabView` 增加 `side: Option<Box<Pane>>`（只放两 pane 需要的缓存，主 pane 保持现有字段
   不动，避免 249 处 `state.view.X` 全改）；`ViewSettings` 从 `Pane` 取值的那一半写成构造函数。
2. **Markdown 源码栏**：`markdown/mod.rs::draw` 在 `compare && 有源码能力` 时分左右两半；
   左 = 页面（宽度减半、隐藏它自己的大纲列），右 = 源码 pane（等宽、行号、可编辑）。
   分隔条拖动改 `settings.source_width`。
3. **联动**：两半共享同一个 `Doc`，选区天然共享（同一份字节）；滚动按行/块对位互相跟；
   焦点在某半时另一半插入符画成细线不闪。
4. **铺开**：表格 / JSON / SVG 各自只要「声明 `Source` 能力 + 提供不编辑时也能画的 body」。
5. **收口**（已落地，`6783b2b`）：`--cmd compare on|off` 回报里说明这一页把什么放在页边、
   窄窗（<1200 逻辑点）源码栏收窄到 260 并关行号、文档与 release。

## 每一阶段的定义

- 门禁：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked`。
- 提交：Conventional Commits 英文祈使句 ≤50 字符。
- release：PowerShell `$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'jo-build'; cargo build --release --locked`
  再复制到 `target/release/just-open.exe` 并核 sha256（`$TEMP/jo-build` 被中断过就整目录重删重编）。
- 实机：窗口 topmost 1500×982、截图可能是 1× 或 2×；夹具必须 ≥2 个标题（`outline_width` 的出现条件）。

## 已落地

- `settings.compare`（读/写/默认/`settings get compare`/`--cmd compare on|off`）、视图 → 对照 勾选项、
  `Glyph::Compare` 图标。提交 `7db23a3 feat: give the source column a switch to live behind`。

- 阶段 1（只读镜像）：`src/app/view/companion.rs` 的 `width`/`width_from`/`line_starts`/`show`，
  `src/configure/markdown_compare.rs` 的 `source_width`/`source_strip`/`page_area`。
  视图 → 对照打开后页面收窄，同一份字节以等宽 + 行号画在右侧。提交
  `bc005f4 feat: show the source in a column beside the page`、`d54b78e fix: start the page where its margin ends`。
- 阶段 2a（左文字 / 右渲染 / 中间可拖）：源码栏移到左边，中间 7 点宽的分隔条可拖，
  宽度按标签记忆（`MarkdownRender.compare_width`）；页面自己的大纲列在对照打开时让位；
  点击源码栏把光标放到那一行（`Command::Caret` + `page.refresh()`）。提交
  `2214fc4 feat: put the source on the left, behind a divider`。

![对照打开时的样子：左边是同一份字节，右边是渲染页，中间那条竖线可以拖](img/compare-left-source.png)

- 阶段 2b（源码栏可写）：`src/app/edit/pane.rs` 的 `Pane`（滚动、折行索引、折叠、语法行、行宽、
  括号深度、跟随点），`TabView.side: Option<Box<Pane>>`（读到 `settings.compare` 时才建），
  `configure::View` 多两个字段 `editor`（本标签的活缓冲）与 `side`（这一栏的缓存），
  `renderer.rs` 用一次 `get_mut` 拆出 `edit.editor` 与 `view.side` 交给渲染器。
  `markdown_compare::source_column` 改成调 `viewer::view` 画、`editable: true` 收键，
  于是「在源码栏里打字」就是「改这份文件」：同一份 `Doc`，页面读到的光标与文字立刻同步。
  提交 `950214d feat: let the source column type into the file`。

- 联动滚动与对位高亮：**已落地**（`45a299f`）。页面顶边压到哪一行，源码栏就把那行顶上来，
  并给那一行画对位色带；只在页面真的动了时才搬（`compare_follow_row`），读者自己滚左边不会被拽回。
  实机验过：滚页面 → 左侧跟随；在源码栏打 `XY` → 页面标题当帧变成 `XY## 第 1 节的标题`。

- 阶段 3（一条列，四个页面）：`src/configure/compare_column.rs` 收下整条源码栏（宽度记忆 `width`、
  画列 `column`、7 点拖动条 `divider_space`/`draw_divider`），Markdown 的 `source_strip`/`source_width`/
  `compare_divider` 全删；JSON、CSV、SVG 各自 `compare_width: Option<f32>` 并接上同一条列。
  提交 `5cbdebc refactor: share the source column between pages`、`0db1bef feat: put a source column beside three more pages`。

- 只读标签的源码：渲染型标签没有活缓冲，`renderer.rs` 对 ≤4 MiB 的文本借一个只活一帧的 `Doc` 画源码栏，
  `compare_column::column` 的 `editable` 参数决定这一栏能不能写（Markdown 恒真，其余只在「编辑」态）。
  顺带修好 `centred::column` 在横向容器里不换行的 bug（标题与表头曾并排、表体一行不画）。
  提交 `aec3529 feat: lend the source column to read-only pages`。

- 阶段 4（图片的事实栏）：图片没有文字层可镜像（会画出二进制头），所以那一列说的是「这个文件是什么」——
  文件名、格式、像素尺寸、磁盘大小、完整路径；用的是同一条列与同一条可拖分隔条。
  `src/configure/compare_column.rs` 的 `info(ui, width, rows, palette)`，`src/configure/image.rs` 的
  `info_rows`/`readable_size`。顺带修好图片在列里的排版：横向行里 `ui.available_size().y` 是 0，
  图片区被整块裁掉（现在是显式给列的真实尺寸），居中改用可见视口宽度、并把 `item_spacing.x` 归零。
  提交 `1ca4621 feat: put a picture's facts in the side column`、`88f7f24 fix: centre a picture in the column it is given`。

- 阶段 5（反向联动）：读者自己滚源码栏（或走它的光标）时，页面跟着走到那一行。
  `compare_column::column` 现在回答「这一栏自己走到了哪」——它把查看器回来的 `outcome.offset`
  与交给它的 `side.offset` 比，超过半点才认为这一动不是页面干的，返回 `Some(offset)`；
  只读页（JSON/SVG/表格）与无缓冲区的页返回 `None`。
  `MarkdownRender::compare_pull` 把它存到下一帧开头（列画在页面之后，当帧的滚动区早已建好），
  闭包里的 `pulled` 只在真有时才 `request_repaint()`。
  防互推靠两件事：页面每次移动都把列**精确**放到那一行（不只换行时，`side.offset = row * row_height`），
  并记下「我把列放在这」（`compare_follow_offset`）；`follow_row` 只在列离开这个值超过半行时
  才判「读者动了它」，于是页面上沿落在两行之间不再被误读成读者滚了列。
  `Navigation::offset_of_byte(drawn, at)` 回答字节画在哪（取起点 ≤ at 的最后一条 run：块内的行没有
  自己的矩形），`Navigation::wanted(...)` 把三处「这一帧去哪」（新搜索 / 查找步进 / 大纲跳转）收在一处。
  测试：`navigation_tests::a_byte_told_to_the_navigation_comes_back_as_where_it_was_drawn`、
  `src/gui/gui_compare_tests.rs` 两条（滚左栏 → 页面跟着；滚页面 → 只往下、不回头、能落定）。
  提交 `2c39de4 feat: let the source column take the page with it`。
  **集成测试的坑**：`crate::test_frame::run` 里如果让 `app.body(ui, ctx)` 占掉根 `Ui` 的整块矩形，
  下一帧 egui 会认为指针「在某个浮层上」（`root_ui_available_rect` 为空 → `is_pointer_over_egui()` 恒真），
  `viewer.rs` 的 `let wheel = if !over_text && !over_bar || claimed { 0.0 }` 就把滚轮全吞掉，
  测试里怎么滚都不动；必须走 `app.frame_body(ui)`（它只 new_child 自己的矩形，并自己 publish 对照开关）。

## 阶段 5 的收口（`6783b2b`）

- **回报**：`--cmd compare on|off` 从只答 `compare on` 变成顺手说清这一页把什么放在页边，三种答案来自
  `src/app/view/companion.rs` 的 `enum Companion { Outline, Source, Info }`（`said()` 给中文那一句）：
  Markdown/表格/JSON/SVG → 「左边那一列是这份文件的源码」，图片 → 「左边那一列说的是这个文件」，
  默认/只读/十六进制 → 「这一页没有伴随列」（这三个配置本来就没接列）。真值来自新的默认方法
  `Configure::companion()`（`src/configure/edit.rs`），只有真接了列的那五个配置覆盖它——
  这样以后新增只读配置不必记得补一行。视图 → 对照 的菜单项把同一句话写进状态栏。
- **窄窗**：`companion::width(total)` 在 `total < NARROW`（`NARROW = 1200.0`）时直接给 `MIN_WIDTH` 260，
  否则仍按 0.42 的份额与 520 上限；手拖过的宽度（`compare_width`）不受这条影响，那是读者的意思。
- **关行号**：`ViewSettings` 加 `gutter: bool`，`compare_column` 传 `width >= SHOWN_GUTTER`（300 点），
  `text_util::gutter_width(font_size, lines, shown)` 在 `!shown` 时只留 6 点左内边距，
  `viewer_rows` 只在这个开关为真时画数字。行号在窄列里最占地方，且它说的是源码栏自己的行，页面那边本来就有。
- 测试：`companion` 的宽度表加窄窗三行、`each_answer_says_what_it_put_beside_the_page`；
  `src/app/control/op_safety_tests.rs` 的 `compare_says_what_this_page_puts_in_the_column`（Markdown 说源码、
  纯文本说没有）；`geometry` 的 `gutter_width(13.0, 544, false) == 6.0`。

## 阶段 6（图片的事实栏补齐位深与色彩空间，`832e537`）

图片那一列早先只会说「多大、多少字节、在哪」，说不出「里面装的是什么」。现在从取尺寸的同一个文件头里
再读两件事：每通道几位、通道是什么。新文件 `src/configure/image_depth.rs`：

- `pub(crate) struct Depth { bits: u8, space: &'static str, alpha: bool }`，
  `bits_said()` 给「8 位」，`space_said()` 给「RGB」/「RGB + 透明」——透明归色彩空间那一行，不混进位深。
- PNG 读 `IHDR`（`bytes[24]` 位深只认 1/2/4/8/16，`bytes[25]` 色彩类型 0/2/3/4/6 才是真类型，其它一律不说）；
  GIF 读逻辑屏幕描述符的 `packed`（全局色表存在时取低三位、否则取高三位，再 +1，恒为「索引色」）；
  BMP 读 `biBitCount`（32/24→每通道 8，16→5，其余按总数封顶 8；`biCompression==0` 且 ≤8 位才算索引色）；
  WebP 看 `VP8X`/`VP8 `/`VP8L` 三种布局（`VP8X` 的标志位 `0x10` 是有 alpha，`VP8L` 由 5 字节头的高位给出）；
  JPEG 走到 `SOF` 段读精度与分量数（1 灰度 / 3 YCbCr / 4 CMYK）。
- 头部不到那个字段就返回 `None`（「不知道」比猜一个好），读文件头的那几行因此从 `image_size` 搬进 `image_depth` 自己：尺寸后来改由解码器回答，而位深只有自己读才拿得到原值。

同一批还修了一件更硬的事：图片页认领 `png/jpg/jpeg/gif/webp/bmp/ico/tif/tiff`，可 `Cargo.toml` 里的 `image`
只编进了 PNG 与 BMP，于是 jpg/gif/webp 全画成红三角。现在点名这些编解码器，**并把 avif 从认领的后缀里去掉**
（它的解码器要拉进一整棵编码器量级的依赖树，宁可当字节页打开也不画破图）。`Cargo.lock` 只多 6 行。

`src/gui/gui_image_facts_tests.rs` 用真帧钉住两条：8 位 alpha 的 PNG 说「RGB + 透明」，1 位扫描图说「灰度」且
不提透明。实机（`%TEMP%\f44` 十张夹具）逐格式核对过：PNG `8 位·RGB + 透明`、GIF `1 位·索引色`、
BMP `8 位·RGB`、JPEG `8 位·YCbCr`、WebP `8 位·RGB + 透明`。

## 阶段 7（表格页的列跟着网格走，`34ac00f`）

表格与源码栏的行高不同（网格每行 22 点，源码栏每行 18 点），两边没法同步滚动；它们共享的是**记录**：
网格顶边压在哪条记录上，左边就把那条记录所在的源码行顶到最上面，并给整条记录一条色带。

- 新文件 `src/configure/csv/follow.rs`：`ROW_HEIGHT = 22.0`（原来写死在 `body.rows(22.0, ...)`）、
  `Followed { marks, line }`、`followed(note: Option<usize>, text, delimiter) -> Option<Followed>`。
  记录号来自 `egui_extras` 给的 `row.index()`（0 基，表头算第 0 条），字节区间来自
  `csv_cells::field_span(text, note + 1, 0, delimiter)`；**行号不等于记录号**——引号单元格可以含换行，
  所以行号是把 `start` 之前的 `\n` 数一遍。`field_span` 越界时会把位置钳到末尾而不报错，
  所以自己先挡 `start >= text.len()`。
- `CsvRender` 加两个字段：`note`（上一帧网格画的第一条记录）与 `followed_line`（上一次把列放在哪一行），
  只在行变了才搬列——读者自己滚左栏时不会被页面拽回。
- `src/configure/csv/draw.rs` 在画列之前用上一帧的 `note` 算 `band`，列画完在 `body` 里记下本帧第一条可见记录。
  列先画、网格后画，所以总是差一帧，这与 Markdown 那边的 `compare_pull` 是同一手法。
- **排序后的网格不跟**：行序已被重排，记录号不再指向它来自的那一行。
- `src/gui/gui_table_follow_tests.rs`（200 条记录，`frame_body` + `MouseWheel`）钉住三条：起始列在第一行；
  滚一下列跟着下去且只往下；滚到底列跟到一百多行。实机（`%TEMP%\f47\long.csv`）确认列顶那条记录与网格顶边一致、
  色带落在整条记录上。

## 阶段 8（JSON 树的顶节点落在列的顶行，`19273df` + `3f0c90a`）

JSON 页的树上没有字节，所以先给树建一层映射：`src/configure/json/scan.rs` 是手写的扫描器，
`ranges(text) -> Vec<(路径, 字节区间)>`，路径与 `serde_json` 树的路径同一套写法（`$`、`$.a`、`$.b.c[0]`）；
`line_of(text, offset)` 数 `\n` 定行。扫描器只跳反斜杠、返回原始未解码的字节，所以带转义的键名与树上
解码后的名字对不上，那些节点找不到行（宁可找不到，也不要指错）。

- `src/configure/json/tree.rs` 把原来 `json.rs` 里的 `draw_value` 搬出来，顺路把每个节点画出的
  `Response` 收进 `Seen = Vec<(路径, Response)>`——容器的 `CollapsingHeader.show(...)` 交回的
  `header_response` 也是节点自己那一条。
- `JsonRender` 记 `rows`（上一帧各节点的屏幕矩形）、`top`（树的视口顶边）、`drawn`（那一帧的版本戳）、
  `followed`（上一帧跟着谁）与 `forced`（上一帧把列强制放在哪个 y）。列画在树之前，所以总是差一帧，
  与 Markdown 的 `compare_pull`、表格的 `note` 是同一手法。
- `src/configure/json/follow.rs` 的 `JsonRender::follow` 回答两件事：树顶那条节点是哪个路径、它从源码哪一行开始。
  **容器节点的区间是整棵子树**，把整段都染上会把读者能看见的每一行都点亮，所以色带只取节点的第一行。
- 读者自己把列搬走了（`placed` 与上一帧 `forced` 差过半点）就尊重他，否则每帧都搬回树顶——
  这条判据与 Markdown 的 `compare_follow_offset` 同一个意思。
- `src/gui/gui_json_follow_tests.rs`（200 个键）钉住两条：树顶节点就是列顶那一行（滚一下列跟着下去、滚到底跟到一百多行）；
  树不动时列不自己走。

**行尾（`3f0c90a`）**：源码栏画的是 `Doc`，而 `Doc` 在 `src/app/edit/editor_model.rs` 里把 `\r\n` 改写成 `\n`
（`crate::encoding::normalise_endings`）。表格与 JSON 都由 `view.doc.data()` 拿原始字节，于是每过一行，
算出的字节偏移就比列里多一个字、列号多一列，二十行后整条色带偏了两行。现在两页都在扫描前做同样的改写
（`csv/follow.rs` 的 `text_of(view)` 与 `json.rs` 的 `normalise_endings`），字节偏移在两边指同一处；
两条新单测（`a_file_with_windows_endings_is_measured_after_they_are_rewritten`、
`a_file_with_windows_endings_is_scanned_after_they_are_rewritten`）钉住这件事。

## 阶段 9（图形顶边那条元素落在列的顶行，`067bb1f`）

SVG 的画是 resvg 光栅出来的，页面上没有任何「源码字节 → 屏幕矩形」的映射，所以这一页比 JSON 多一步：
文件里每个形状在画面上占哪一块，必须先由文件自己说清楚。两者都靠元素的名字连起来。

- `src/configure/svg/scan.rs`：手写扫描器，`elements(text) -> Vec<Element { id, span }>`，只认**带 `id=` 的元素**
  （没有名字的形状一律不猜，宁可没有色带也不指错）；跳注释、CDATA、处理指令与 `<! >`，引号里的 `>` 不算结束，
  自闭合靠「`>` 前面那个字符是 `/`」判定（原先写成倒数第二个字符，于是 `<rect .../>` 被当成没闭合、
  区间一直吃到 `</svg>`，一条单测当场抓到）。
- `src/configure/svg/follow.rs` 的 `Anchors`：按文件路径缓存「每个 `id` 的字节区间与起始行」和
  「每个 `id` 在文件自身坐标系里的盒子」（`resvg::usvg::Tree` 走一遍 `walk`，取 `abs_bounding_box`）。
  盒子只随文件变，缩放与 DPI 只重画光栅，所以缓存键就是路径。
- `Following::update`：`scale = 画面宽 / 文件自身宽`，跳过「底边已经在视口顶边之上」的形状，取顶边最小的那个，
  即**读者正在读的那一条**；把它起始行 `行 × 18 点` 作为列该去的位置，并把它的字节区间作为色带。
  读者自己搬走的列被尊重（`forced` 与 `placed` 差过半点就返回 `None`），与 Markdown / 表格 / JSON 同一判据。
- `src/configure/svg.rs`：`draw` 里记下画面矩形与视口顶边（`picture` / `top`），列画在画面之前，所以总是差一帧；
  列调用改传 `&self.following.band`，闭包后用 `Following::update` 的答案搬 `side.offset`。
- **高图会崩**：一张 300×2000 的图按面板宽（2192 像素）光栅成 2192×14613，超过 egui 的纹理上限（8192）就 panic。
  现在 `rasterize` 多收一个 `max_side`，`scale` 取「要的宽度、竖着放得下、横着放得下」三者最小——图会小一点，
  但不炸窗口；代价是此时 100% 不再是一点对一像素。单测 `a_drawing_taller_than_the_painter_accepts_is_shrunk_to_fit` 钉住。
- `src/gui/gui_svg_follow_tests.rs`（20 个命名矩形）钉住两条：起步时列在第一块所在的第二行、滚一下列跟着下去；
  整张图放得下时列不动。
- 实机：`tall.svg`（20 块）——起步列顶 `<rect id="box00">`、色带整条；滚四格后画面顶边是 `box08`，
  列顶就是 `<rect id="box08" ...>`、色带落在那一行。

## 阶段 10：源码栏穿上正文的颜色，不再冒充选中（`8ac37fd`）

用户三条实机观感（2026-12-07）：源码栏里的代码是纯黑的，看不出是 JSON/表格/源码；源码栏第一行
**看起来总被选中**；右下角还多出两个绿色小方块。

- **颜色**：`configure::View` 多一个 `pub grammar: Option<String>`（doc 写明「读者配置给这份文件上的语法」），
  `src/app/view/render/renderer.rs` 用 `self.active_highlight_suffix()` 填，`compare_column::column`
  把它交给 `ViewSettings.highlight`。语法色本来就只由 `settings.highlight` 驱动
  （`src/app/view/viewer_rows.rs:70 let grammar = settings.highlight.clone();`），所以这一改就复用到同一套
  highlighter，没有第二份实现。
- **「第一行总被选中」**：页面向列递来的 `marks` 被当成查找命中（`matches: marks` + `current_match: 0`），
  而 `draw_matches` 对 `current_match` 用的是 `palette.find_current()`（= 纯 `selection` 色），于是那一行
  整条都像被选。现在 `matches: &[]`，参数保留为 `_marks` 并在 doc 注释里写清它不再参与绘制。
- **两个绿色小方块**：就是同一处 `marks` 色带在行尾、以及 `caret_band` 的残余；`caret: false` 后不再画。
  光标属于右边那一面——两边都画等于说有两处等着输入。
- **换行**：早先写死 `wrap_enabled: false`，理由是「源码栏读的是文件、长行横向滚、行号才和字节对得上」。
  用户 2026-12-07 反过来问「左侧源码部分怎么不受自动换行等影响呢」——他要的是这一面也听那个开关。
  所以现在 `wrap_enabled` 取本配置的 `wrap` 参数，和正文同一个来源。关掉时仍然是横向滚、行号对字节。
- 试过「在行号槽里画一条 accent 竖条标出页面所在行」，实测看不见（截图左列 x=0..25 只有窗口边框与文字色），
  整段已删——**不要再加回来**。

## 阶段 11：SVG 的字节用光栅器自己的解析器读，色带归页面不再串到左列（`c021349`、`609ed17`）

- **SVG 扫描**：`src/configure/svg/scan.rs` 原来是一台手写的标签机器（注释 / CDATA / 引号 /
  自闭合全靠 `bytes.get(end - 1) == Some(&b'/')` 自己判），还自带一份 `line_of`。`usvg` 的
  `src/lib.rs:66` 就有 `pub use roxmltree;`，而光栅器吃的正是这个解析器，于是
  `elements()` 改成 `resvg::usvg::roxmltree::Document::parse` + `descendants()` +
  `node.attribute("id")` / `node.range()`：图片认识的那个元素和左列要带的字节来自同一次读文件，
  不再可能各说各话。**解析不了的文件没有锚点**——同一份文件也画不出图，指过去只会指向没有形状的字节
  （测试 `a_file_that_does_not_parse_has_nothing_to_point_at` 钉住这条）。
- **合并的 `line_of`**：`src/configure/json/scan.rs` 与 `src/configure/svg/scan.rs` 里那份逐字相同的
  行号计数，搬进 `src/configure/text_lines.rs`（一个实现 + 四条测试），两边各留一行
  `pub(crate) use ... line_of;`，调用点（`json/follow.rs`、`svg/follow.rs`）不用改。
- **「第一行总被选中」的真正来源**：不是 `marks` 色带。`src/app/view/viewer_selection.rs`
  读的是**全局一份**选区（`helix_state::selection(ctx)`，没有 translator 才退回 `doc.selection()`），
  所以一个自己根本没有光标的面，照样把页面上的那个选区画到了自己的字节上。修法是给
  `viewer_selection::draw` 加一句 `if !settings.caret { return; }`——不画光标的面也不画选区。
  `draw_matches` 不受影响（`viewer_parity_tests::filled_rects_of` 用 `caret: false` 验的正是查找色带）。
- **为什么以前看着修好了**：`matches: &[]` + `caret: false` 只挡住了两条画法，第三条（选区）还在，
  而它在 Markdown 页上不显，因为页面本身也有一个正好落在首行的光标；换成 SVG / JSON 这种
  拿 `loaned` 副本当 editor 的页，选区是从别的标签串过来的，才露出来。

## 还没做

- SVG 页的对位只认**带 `id` 的元素**：没有名字的形状不会被猜（`svg_scan` 只读 `id=`），所以一张全无名
  的图仍然只有并排显示，没有色带。
- 高图：光栅两边都不能超过 `max_texture_side`，超了就整体缩小（`rasterize` 的 `max_side`），此时 100%
  不再是「一点对一像素」，`原始大小` 也不再是真正的大小。要让高图既不崩也能按原始比例看，需要分块上屏。
- 源码栏里的 helix 键位（`keys::helix_*` 目前只认页面那一侧；源码栏走的是普通文本键）。用户 2026-12-05
  明确叫停这一条（「helix 已经完工、体量也不适合现在搞」），不要再动。
- （图片 `Info` 栏的位深 / 色彩空间已落地，见下面「阶段 6」。）
- 分隔条的 `Id` 按应用而不是按标签区分，这一条**核实过不是缺陷**：`App.render` 是单实例
  （`src/main.rs` 的 `render: Option<Box<dyn Render>>`，切标签/切配置都把它清掉），`src/app/ui/frame.rs`
  每帧只画当前标签那一个页面，所以 `compare_column::divider_space` 写进 `Id::unique("just-open/compare-divider")`
  的矩形永远在同一帧被同一页的那条分隔条读走，`Id::unique("just-open/compare-handle")` 同理；不存在两个页面同帧争同一个 Id。

## 一个光标，两个面

`View.caret` 与 `ViewSettings.caret` 不是两份状态：光标是**文件里的一个字节位置**，两个面画的是同一个位置
（页面按排版画、源码栏按源码行画）。所以「两侧各持光标」能落地的形式只有三种：

1. 只有持键的那个面画——读者在看不见光标的地方打字，就是 `2D909299` 之前那个「能读不能改、改的地方不是
   点的地方」的 bug。
2. 两个面都画同一个位置——页面有什么光标与选区，源码栏就把同样的字节上色。**现在就是这样**：读者要求
   「一侧有光标选择，另一侧是对应过来的光标选择」，对应关系只有在两边都画时才看得见。当时 `2D909299`
   里那条「源码栏第一行总被选中」不是「画了两份」，而是画的那条带子**停在第一行不走**——它现在随光标移动，
   于是它读作「光标在这一行」，而不是「这里被选中」。
3. 两套独立的游标（像 VS Code 的 split）——可这里是同一份字节的两个视图，而换面必须点一下（点本身就把光标
   放到点处），所以「各自记住上次在哪」几乎看不出来，代价是 `Doc` 之外再养一份 caret/anchor 与一整套
   `helix_state` 交互。

选区同理：`helix_state::selection` 每个 `Context` 只有一份，两个面共享——选一半在页面上、一半在源码栏里，
本来就是同一段字节。

横滚上有一个坑顺手修掉了：「拖动到文本区外继续滚」原先只判「有没有选区」，而选区在松开鼠标后还在，于是
只要有选区、指针又停在文本区外，视图就每帧挪一个像素（两侧都会）。现在只有按钮真的按着才算拖动
（`viewer_xscroll::drag_push`）。源码栏仍按共享光标做横向露出，这是想要的：页面里那段字在很靠右的列上，
源码栏就滚到同一列。
