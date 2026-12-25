# What Helix actually does (read from its source, not from memory)

Our first two attempts at a Helix mode were guesses: they were checked against tests I wrote from
the same guess. This note is the model read out of `helix 25.07.1`'s source, with the file and
function each rule comes from. Everything in `src/app/helix*.rs` should follow it, and the tests
should be ported from Helix's own `#[cfg(test)]` blocks rather than invented.

Sources used (not vendored; fetched from `raw.githubusercontent.com/helix-editor/helix/master`):
`helix-core/src/selection.rs`, `helix-core/src/movement.rs`, `helix-view/src/editor.rs`,
`helix-view/src/document.rs`, `helix-view/src/view.rs`, `helix-term/src/commands.rs`,
`helix-term/src/ui/editor.rs`.

## 1. A cursor is a zero-width range

`Range { anchor, head }` (`selection.rs`). A single cursor is `Range::new(p, p)`, i.e.
`anchor == head == p` and `is_empty()` is true. It is **not** a one-character range; it is drawn as
one character.

```rust
pub fn cursor(self, text: RopeSlice) -> usize {
    if self.head > self.anchor { prev_grapheme_boundary(text, self.head) } else { self.head }
}
```

So "where the cursor is" for drawing and for character motions is `cursor()`, which for a forward
selection is the last character of the selection, and for a bare cursor is `head`.

`Range::min_width_1` widens a bare cursor by one character; that widened range is what gets drawn
and what `d` deletes.

## 2. Moving: `put_cursor`

```rust
pub fn put_cursor(self, text, char_idx, extend: bool) -> Range {
    if extend {
        // keep the anchor, grow the head; forward selections get next(char_idx) as their head
    } else {
        Range::point(char_idx)          // ← a move collapses, it never keeps a width
    }
}
```

`move_horizontally` (`movement.rs`) is exactly: take `range.cursor()`, walk `count` grapheme
boundaries, then `put_cursor(..., behaviour == Movement::Extend)`. That is why `h` moves one
character and never "no-ops", and why `l` is one step, not two: our bug was keeping a one-character
selection and starting the walk from its end.

`j`/`k` are `move_vertically`, which keeps a goal column in `Range::old_visual_position`:

```rust
let (mut new_row, new_col) = range.old_visual_position
    .map_or((visual_pos.row, visual_pos.col), |pos| pos);
new_row = new_row.max(visual_pos.row);
// … walk rows up to `count` times, land at min(new_col, line length)
```

So the column survives a short line: 1:10 → 2:3 → 3:10 → 4:5, exactly the behaviour asked for.

## 3. Word motions: one new selection per press

`word_move` (`movement.rs`) first *narrows* the incoming range depending on its direction, then
walks the head:

```rust
let start_range = if is_prev {
    if range.anchor < range.head { Range::new(range.head, prev_grapheme_boundary(slice, range.head)) }
    else { Range::new(next_grapheme_boundary(slice, range.head), range.head) }
} else {
    if range.anchor < range.head { Range::new(prev_grapheme_boundary(slice, range.head), range.head) }
    else { Range::new(range.head, next_grapheme_boundary(slice, range.head)) }
};
```

That is why repeated `w` selects one word at a time instead of accumulating from the first anchor,
and why `b` keeps working after the first press: the anchor is rebuilt from `head` each time.

## 4. Modes

`Mode::{Normal, Select, Insert}`. `Normal` = every motion is `Movement::Move` (collapses).
`v` = `Select` = the same motions run with `Movement::Extend`. `Esc` returns to `Normal` and
collapses. There is no vim-style pending operator: `d`/`c`/`y` act on the selection as it is
(`delete_selection`, `commands.rs`).

## 5. What `d`, `x`, `;` do

- `d` = `delete_selection`: yank + delete the selection; a bare cursor is widened with
  `min_width_1` first, so it deletes the character under the cursor.
- `x` = `extend_line_below`-style line selection: `x` on a cursor selects the line, and pressing it
  again grows the selection one line down. It does not reset.
- `;` = `collapse_selection`: `Range::new(range.cursor(text), range.cursor(text))` — a zero-width
  cursor at `cursor()`, not "one character after the selection".
- `%` selects the whole document; `gg`/`G` `goto_file_start`/`goto_file_end` and land as a
  zero-width cursor.

## 6. Drawing: two colours, and line ends

`helix-term/src/ui/editor.rs` builds spans per range:

1. `let range = range.min_width_1(text);`
2. forward range (`head > anchor`): selection = `anchor..cursor_start`,
   cursor block = `cursor_start..head`;
3. reverse or bare range: cursor block = `head..next_grapheme(head)`,
   selection = `cursor_end..anchor`;
4. a bare cursor at the very end of the text is drawn as a one-character block at `len`.

The primary range uses the **cursor** theme scope for its block and the selection scope for the
rest, which is the "current position stands out, selection is plain" look asked for. A cursor on a
line end is still a block: `min_width_1` widens it over the newline, and `visual_offset` clips it to
the end of the line.

## What this means for our code

| our code | must become |
|---|---|
| `Doc::selection()` as `(start, end)` with a one-character normal-mode selection | a range `(anchor, head)` that may be empty; the cursor is `head` when `head <= anchor`, `prev(head)` otherwise |
| motions start from `doc.caret()` (selection end) | start from `Range::cursor`, and use `put_cursor`-like logic |
| `Motion::selects()` table dictating which keys extend | only the mode decides: normal collapses, select extends |
| `j`/`k` keep the caret column implicitly | store a goal column per range (`old_visual_position`) |
| word motions extend from a stored anchor | rebuild the start range exactly as `word_move` does |
| block cursor hidden when no selection | draw `min_width_1` of the primary range in the cursor colour |
| `;` selects the character after the selection | collapse to a zero-width cursor |

## 抄进来的词移动（`word_move` 一族）

`movement.rs` 里的表已经逐行搬进仓库，不是照着写新期望：

| hx 的测试 | 这里的位置 |
|---|---|
| `test_behaviour_when_moving_to_start_of_next_words` | `src/configure/plain/keys/text/helix_word_tests.rs` |
| `test_behaviour_when_moving_to_prev_words` | `src/configure/plain/keys/text/helix_word_tests.rs` |
| `test_behaviour_when_moving_to_end_of_next_words` | `src/configure/plain/keys/text/helix_word_end_tests.rs` |
| 长词版的 start/end | `src/configure/plain/keys/text/helix_word_long_tests.rs` |
| `horizontal_moves_through_single_line_text` 等 | 仍留在 `src/configure/plain/keys/core/helix_tests.rs` 的旧覆盖里 |

实现放在 `src/configure/plain/keys/text/helix_word.rs`：`word_move`、`range_to_target`、`reached_target`、
`is_word_boundary`、`is_long_word_boundary`、`categorize_char`，名字与结构都照
`helix-core/src/movement.rs`（hx 25.07.1）。`src/configure/plain/keys/core/helix_motion.rs` 只剩分派：
`WordNext → NextWordStart`、`WordPrev → PrevWordStart`、`WordEnd → NextWordEnd`、
`LongWordNext → NextLongWordStart`、`LongWordPrev → PrevLongWordStart`、
`LongWordEnd → NextLongWordEnd`（表里没有 `PrevWordEnd`/`PrevLongWordEnd`，没有命令会用到，
实现了就是死代码）。

两处有意的偏差，改的时候不要"顺手修回去"：

- 本仓库的 `Range` 存**字节偏移**，hx 走字符下标，所以 hx 的 `idx ± 1` 一律换成
  `doc.prev_char` / `doc.next_char`；比较和边界判断仍按字符语义。
- 没有 `unicode-segmentation` 依赖，字素暂时退化成标量：组合字符和 ZWJ 序列上的切分与 hx
  不同，纯文本不受影响。

## `w` 会吃掉后面那个空白

`hx 25.07.1` 实测（状态栏 + `d` 之后的缓冲区一起读）：

| text | keys | status | 按 `d` 之后 |
|---|---|---|---|
| `one two three` | `w` `d` | 1:4 | `two three`（4 字节） |
| `a, b` | `w` `d` | 1:3 | `ab`（2 字节） |

关键在于状态栏那一列是什么：它是 range 的 **cursor**，1-based，而前向范围的 cursor 是 head
前面那个字符。所以 `w` 报 1:4 时范围是 `0..4`——`one` 加上后面那个空白——`d` 因此删四个字节。
这一节以前把 1:4 读成范围 `0..3`，于是把结果写成 ` two three`，代码和测试都跟着错了；
`a, b` 那行原本就是对的。

## `b` / `e`：光标落在词首，范围保留宽度

同样的读法（列号是 cursor，1-based）：

| text | keys | cursor 落在 |
|---|---|---|
| `one two three` | `lllllb`（在 "two" 的 `w` 上） | "two" 的 `t` |
| `one two three` | `llllllllb`（在 "three" 的 `t` 上） | "two" 的 `t` |
| `one two three` | `llllle`（在 "two" 的 `w` 上） | "two" 的 `o` |
| `pencil.` | `lllle`（在 `i` 上） | `l` |
| `a, b` | `lb`（在逗号上） | `a` |
| `a, b` | `le`（在逗号上） | `b` |

所以 `b` 不是把范围收成一个点：状态栏只显示 cursor，范围本身是有宽度的——从词中间 `b`，
head 落到词首而 anchor 留在原地（"two" 上就是 `6..4`），`d` 会把 `tw` 一起删掉。
`wwb` 在 "one two three" 上是反向的 `8..4`，`d` 之后剩 `one three`。

`;` 同理：hx 的 `collapse_selection` 收在 cursor 上，`w;` 落在空白（下标 3），不是 `t`。
以前写成 `head` 是错的，`src/configure/plain/keys/editing/helix_apply.rs` 的 `Step::Collapse` 已改成 `range.cursor(doc)`。
