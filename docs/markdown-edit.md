# Markdown 配置：源锚定的投影编辑器

Markdown 配置不是"渲染视图 + 源码视图"两套东西，而是**同一个文件的两种投影**。页面上的每一个字符都对应文件里的字节，页面上的每一次操作都是对字节区间的替换。这条规则是这个配置能继续加功能（加粗、标题、插表、改图片）的前提。

## 已实现

| 构件 | 位置 | 作用 |
| --- | --- | --- |
| 选区 | 编辑器 `Doc::selection()` + `src/configure/markdown/document/select.rs` | 选区只存字节，页面每次 `frame` 从 `View.selection` 读；`visible()` 把选区翻译成每个 run 的字符区间 |
| 屏幕点 → 字节 | `page::offset_at` / `flow::Drawn::char_at` | 最小面积 run 命中，再用 galley 的 `cursor_from_pos` 换成字符，最后加 run 的源偏移 |
| 页面流 | `src/configure/markdown/flow/flow.rs` | `map::blocks` → `Drawn { run, rect, block, galley }`，块级家具（围栏底面、引用竖条、分隔线）由源码算出 |
| 页面光标/底纹 | `src/configure/markdown/mapping/caret.rs` + `page.rs` | `caret::bands`/`caret::paint` 用真实 galley 画；光标就是编辑器的 `caret()`，页面只发 `Command::Caret`/`Select` |
| 键盘 | `page_keys.rs` + `typing.rs` | 页面自己从事件流收键（`Text`/`Paste`/`Enter`/`Backspace`/`Delete`/`Copy`/`Cut`/IME commit）；零尺寸 `TextEdit` 只留给 IME |
| 一步撤销 | `side::edit_span` | 每次提交是一次 `doc.session(true)…replace_range…session(false)`，并把光标移到插入点之后 |
| 链接 | `page::link_under` + `page_input.rs` + `src/app/view/render/links.rs` | 指针必须落在链接那个 run 的矩形里（`expand2(vec2(1.0, 1.0))`），上下几行同列不算 → `ctx.open_url`；`links::classify` 决定去向：`http(s)`/`mailto` 交给系统（Windows 走 `explorer.exe`），`file:` 在本程序里开一个标签。点链接**不动光标** |
| Tab 缩进 | `page_keys::keystrokes` → `page_indent::indentation` | Tab 在行首加两个空格、Shift+Tab 退两个，光标跟着走；纯文本页仍是 4 空格缩进（`src/app/ui/tabs/tab_keys.rs` 的 `Mode::View if edits` 分支把 Tab 留给页面） |
| 大纲 | `src/app/ui/outline/outline_panel.rs::outline_side` + `frame.rs` | 右侧一栏而不是浮卡：宽度先从正文里扣掉，正文按剩余宽度重排（`Page::fit`），分隔线可拖；栏在正文之后注册，行点击不会被页面吃掉（`e329ade`） |
| 撤销 | `src/app/ui/menus/actions.rs::undo_in_model` | 撤销/重做推动了缓冲就 `render.refreshed()`，当场回到渲染态，不等「刷新」（`e329ade`） |

## 与旧页面的关系（已收口）

旧页面是 egui widget 流的产物（`block_gap`/`newline`/`bullet_point`/`code_block`/`blockquote`），
数字表只能逼近它，所以观感是靠实机对照一点点对齐的：标题空气、表格表头带与行线、任务框的圆环与勾、
列表圆点、以及**字号**（页面只认配置里的 size，标题 ×1.75/1.40/1.20，见 `flow::Shape::of`）。
对完这些之后 `vendor/egui_commonmark*` 整包删除、`[patch.crates-io]` 摘掉，
`egui_commonmark` 不再在依赖里 —— 页面只有一条绘制路径。

## 下一步

清单已清空。块会话（点块 → raw `TextEdit`）已被投影编辑器取代，不再做。

## 验收标准

- 页面与基线截图逐块 ≤5 点（已在 2026-11-27 实测：H1 顶 +3、段落 +5、H2 +1.7、列表首行 −4、
  引用 +2.5、代码块 −6.3）；
- 打字立刻重排，但只有这一次写下的字节按字面画；点「刷新」才把它们解析成排版；
- 每次编辑一步可撤销；
- 全程 `cargo fmt --check`、`cargo clippy --all-targets --locked -D warnings`、`cargo test --locked` 绿，自有 `.rs` ≤350 行。

## 进展记录

- 表格已按网格排布：`flow_table::laid` 两趟量列宽/行高，`flow::drawn` 的每个 run 有独立矩形，列在多行之间左边界一致（`7fe81b2`，实机截图确认）。
- 点格子即得到该格字节：`a_click_inside_a_table_cell_names_a_byte_of_that_cell` 断言 `page::offset_at` 落在该格源区间内（`14e3f24`）。
- 观感逐块对齐（`1c5b442` 表格、`4594721` 任务框、`557ae07` 标题空气、`25be408` 字号跟随配置、`37b574e` 列表圆点），对照图 `%TEMP%\baseline\cmp-size.png`。
- 查找与大纲改成页面自己回答（`5e9243f`）：`markdown::find` 出字节区间与矩形，`markdown::navigation` 记标题位置、跳转与高亮。
- `vendor/egui_commonmark{,_backend}` 与 `[patch.crates-io]` 删除，`egui_commonmark` 不再在依赖里；两个只测 vendor 的测试（几何 dump、列表标记补丁）一并删除。
- 图片按源区间（`ab1402f`）：双击图片弹出「说明 / 地址」卡片，替换时把整个 `![alt](src)` 换掉，一步撤销；卡片是 `picture.rs` 的浮动层，写文档走 `host.format_picture`，之后自己请求一次重投影。
- 表格单元格就地编辑与渲染态替换（已实测，无需新代码）：光标落在格子/选区上，打字就是替换那段字节——`| ab | cd |` 里点 ab 后面打 X 得 `| abX | cd |`，表格仍是表格；拖选 `好 世` 打 AB 得 `第一段 你AB界。`。
- 全部清单项已过：投影契约、Enter 续列表、Tab/Shift+Tab 缩进、链接点击、图片 alt/src、表格单元格、空行隔开的任务框、渲染态替换。
- 收尾三项（`d9cb613` 代码贴语言行、`7b7f9b8` 拖选到边缘翻页、`f258bff` 表格对齐按钮）与两个体感修复（`52a5d31` 删到刚打的字就关字面窗、`d1a356b` 空列表项留住圆环）已提交，实机逐项验过。
- 结构前缀的第一条规则落地（`b6592c0`）：`src/configure/markdown/inline/prefix.rs` 认出一行开头的标记（`#`、`>`、`- `、`1. `、`- [ ] `），内容起点按退格时**标记一个字符都不删**、只去掉分隔空格，于是 `- 第一项` 变成 `-第一项`；拼出来仍是列表/引用时才加反斜杠（`- [ ]a` → `\- [ ]a`）。判据在**源码**上做（`keystrokes` 现在同时拿 `shown` 与 `source`，退格用源码光标），因为渲染态里标记根本不在 `shown` 里。标题与引用不降级。`prefix_tests.rs` 8 条钉住这些。
## Backspace inside a block

- A press beside a line means that line: the page widens its own hit band by 48 points to the
  left, because markers are drawn outside the text they belong to.
- A caret outside every block snaps to the nearest character boundary before it is asked for,
  so a byte in the middle of a character can no longer take a frame down.
- A list marker at the content start loses only its separating space (`- a` becomes `-a`), and a
  marker that would still parse as structure gets a backslash (`- [ ]` becomes `\- [ ]`).
- A link loses its bracket's syntax, not its text: `[a](b)` becomes `\[a](b)`.
- A picture alone on its line goes whole, with one of the breaks around it; a picture inside a
  sentence only goes itself.
- A backspace on a cell's first character does nothing: the bar belongs to the table.
- Quotes and headings never degrade: the caret stops at the content start instead.

## A table's own keys

- Tab walks the cells of a row; on the row's last cell it moves to the next row's first cell and
  skips the `| --- |` separator.
- Shift+Tab walks back a cell.
- On the last cell of the last row Tab does nothing: two spaces inside a table would break its
  shape, and a new row is a separate edit the reader asks for.
- Deleting a selection that covers a whole row deletes the row, break included.

## An item with nothing left

When a list or task item's text is gone, the marker is what the file still holds, so the page
shows it as text — `-`, `1.`, `- [ ]` — instead of an empty bullet. Headings and quotes keep
their own rendering: a bar or a heading is a mode, not a word, so an empty one stays a mode.
At the very start of a line that carries a marker, Backspace does nothing: joining the two lines
would take the marker with them, and structure is what the edit must not touch.


## The slanted Chinese

No Chinese face on Windows carries an italic cut, so `*中文*` used to fall back to the bold CJK
face and read as emphasis by weight. It is now drawn slanted instead: the galley's glyphs are
turned into one `epaint::Mesh` with every vertex shifted by `(baseline - y) * tan 12°`, and that
mesh is painted in both places the page draws text — the laying-out pass and the repaint that
puts the old galley back at its old rectangle. Bold italic is the bold face with the same slant.
Latin keeps its own italic face; only a run with no italic face is slanted.

## The marks a reader cannot see

A run's `source` is bytes; what it draws is `text`. For `**bold**` the two differ by two asterisks,
and those two bytes must never be deleted by a backspace that looks like it deletes a letter.
`marks.rs` answers the three keys that could:

- `backspace(source, at)` at the start of a run deletes the **previous visible character**; if that
  character was the word's only letter, the whole pair of marks goes with it (`construct` swallows
  the adjacent non-blank mark bytes on both sides).
- `delete(source, at)` at the end of a run deletes the **first visible character** of the next one,
  with the same "last letter takes the marks" rule.
- `selection(source, span)` keeps the marks the reader can see: deleting `abcd` out of `**abcdef**`
  leaves `**ef**`, while deleting `ef` takes the pair too.

Links and pictures are exempt: their brackets must show, or the reader cannot edit the address.
`Answer::Ordinary` means "this key is not about marks" and the ordinary path runs.

## The language row is a field

`flow_code_row.rs` draws the fence's info string as a real one-line `TextEdit` — no language and it
still draws, with a grey hint — and replaces the info span on Enter, or nothing on Escape. Two
pieces of state make it work: `hit()` (the page must not take a press on the row, or the keyboard
goes back to the document behind it) and `busy()` (on the frame a field commits, `memory.focused()`
is already empty, so the same Enter would also be taken as an edit of the document).

The copy button next to it copies the code body, not the info string.

## A line break is a run

`breaks.rs` turns every kind of hard break — a trailing backslash, two trailing spaces, `<br>`,
`<br/>` — into one run whose text is `"\n"`, zero width and no galley. Both drawing paths know it:
the laying-out pass calls `ui.end_row()`, and the estimator places it with `breaks::place` and then
starts the next line at `breaks::below` (the tallest glyph of the line just closed, not a nominal
line below its top). A bare newline (`SoftBreak`) is a break too.

When a line is being drawn as written (`literal::hide_breaks`), a run that contains a newline is cut
into one run per line and the trailing `\` is dropped: the backslash is syntax, not a character.

## Enter writes what the file must say

`page_enter.rs` owns the key. At the end of prose it writes `\`+newline; in the middle it splits the
line; a second Enter on the line just opened replaces `\`+newline with a blank line, in one edit and
one undo. A heading always ends: the next line is prose. A list continues its marker (`1.` counts
up, a task box comes back empty, indentation is kept), a quote continues its `>`, and Shift+Enter
inside either stays on the same item with an indented, backslashed continuation. Above the first
line of a block it opens a new one (a blank line for prose, a sibling marker for a list). Tables and
the language row answer nothing: Enter there belongs to them.

The two bytes above the line are compared as bytes, not as a slice of the text: a line can start
inside a Chinese character, and slicing there panics (the caret is a byte offset that the page clamps
to whatever it has drawn, so it can land mid-character).

Opening a line above needs one more thing than an edit: the caret has to end up on the line that was
opened, not on the line the edit pushed down. `Command::Edit` always leaves the caret after the text
it wrote, so `Answer::Open(span, text, caret)` says where the caret belongs and `page_keys` follows
the edit with a `Command::Caret`. Without it the next keystroke lands at the start of the pushed-down
line — the reader sees a stray marker in front of the old text.

## The written window starts after the marker

`split` starts the written window after the block's marker (`prefix::marker(...).end`): the marker
is structure, so a bullet whose text is being drawn as written still shows its dot rather than a
literal `- `.

## A visible mark is a character

`marks::backspace` deletes a one-letter emphasis word together with its marks — the reader sees `a`
in bold and means the word. That reasoning only holds while the marks are hidden. When the block is
being drawn as written, the reader sees `**a**` and expects one keystroke to take one character, so
`keystrokes` takes the page's literal window as a parameter and skips `marks::` entirely inside it.
The same window is why a deletion no longer reaches the heading below.

The space of a list marker belongs to the marker: `marks::backspace` asks `prefix::degrade` before
it answers `Nothing`, otherwise `- abc` swallows the key and the line never comes back to `-abc`.

## Leaving the language row keeps what was typed

`flow_code_row::row` submits on Enter and on losing focus, whichever comes first: a reader who
clicks back into the page meant to keep the language they wrote. While the field holds the focus the
page draws no caret of its own, so there is only ever one caret on screen.

## A backslash that ends the paragraph still ends the line

Markdown writes a hard break as a trailing backslash, but the parser only reports one when another
line follows it. `abc\` at the end of the file, or just before the blank line that closes the
paragraph, arrives as ordinary text and the page drew the backslash as a character.

`breaks::trailing` runs over every block after parsing: if the last run ends with a backslash and
the bytes after it are empty or a newline, the backslash is taken out of the text and out of the
run's source range, and a break run is pushed in its place. Two guards matter:

- an **odd** run of backslashes spells a break; `abc\\` is one escaped backslash and stays a
  character (`source.get(..run.source.end)` is counted backwards, not the run's own text, because
  the parser already collapsed the pair);
- a fence, a heading and a table cell are skipped — a backslash inside them is a character of the
  code, and neither a heading nor a cell holds more than one line.

## The literal window is one line

A deletion does not belong to a block, it belongs to the line it happens on. `paragraph **bold**\`
followed by a newline and `1` is **one** paragraph in Markdown — the `\` is a break run inside the
block — so a window taken from `block.source` would turn the whole paragraph back into source when
the reader deletes the lone `1` on the second line. `literal_span` therefore finds the block, then
takes the line inside it (`line_at`), and only that line is drawn as written.

The empty-block guard stays: a block whose source range is empty has no bytes to draw, and
recursing on it never stops (that was a 100% CPU hang).

## A task with nothing left keeps no box

`- [ ] ` with the text deleted is turned into a paragraph carrying the literal `-[ ]` by
`prefix::surface_item`, but the block's `task` field outlived the item, so `flow::marker` still
answered `"☐ "` and the page drew a ring over the literal marker. `surface_item` clears it.

## Leaving the language row

The row submits on the frame the field loses focus, and only then. An earlier version submitted on
every frame while the field was unfocused, which meant a buffer holding `ruast` typed the old value
back one frame after `Ctrl+Z` restored `rust` — the edit could not be undone. Out of the row, the
field follows the document; it does not lead it.

## A deletion never opens the written view

`Command::Edit` carries an empty `text` for a deletion, so the span it covers has zero width, and an
earlier `Page::typed` kept that zero-width window as "inside the window" — which made the whole line
fall back to its source and printed the marks of a word the reader was still editing. `typed_window`
now treats a deletion as an edit that only moves or shrinks the window that is already open, and
closes it when it would become empty. Insertions still open, extend, or shift it.

## Cutting a styled run on its own text

`literal::split` used to ask whether a run's source bytes equalled its text (`covered`), which is
false for every run carrying marks: `**` is in the range but not in the text. It now finds where the
run's visible text starts (`locate`) and slices that, so the halves keep their style — a bold `abc`
minus `b` is a bold `ac`, not three literal fragments.

## The column beside the page takes the keyboard

The source column is a second surface of the same file, and it was read-only in practice though it
was declared editable: pressing a line moved nothing, while the following keystroke did land — in
the page's caret. `plain::apply` decided "elsewhere" with `egui_wants_keyboard_input()`, whose whole
implementation is "does any widget in this window hold the focus", and it skipped the pointer along
with the keyboard. Any leftover focus — the page's zero-sized field kept for the IME, a control in
the configuration popup that had just closed — made every press on the column vanish: `ui.interact`
never registered, so the column never took the focus, so it never got the keyboard back. Only the
column broke, because a press on the page asks for the page's own field directly.

"Elsewhere" now means another widget holds the focus (`memory.focused()` against this surface's
`("view-click", id)`), the keyboard still belongs to whoever holds it, and the pointer is not gated
at all: a press is how a surface takes the keyboard back. The column also shows its caret only while
it holds the keyboard (`compare_column` asks `memory.has_focus` before setting `caret`) — one caret
per file, so the two surfaces cannot disagree about where it is; they could only disagree about who
draws it, and drawing it in both says two places are waiting for input.
`gui_compare_tests::a_press_in_the_source_column_takes_the_keyboard_from_a_field_elsewhere` pins it
(the caret stayed at 0 before the change).
