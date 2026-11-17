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

## Tests to port

`movement.rs` already contains the tables worth copying: `horizontal_moves_through_single_line_text`,
`horizontal_moves_through_multiline_text`, `test_vertical_move`, plus the word-motion tests. Port
the tables (text in, coordinates out) instead of writing new expectations from scratch.

## `w`: two measurements that disagree, and why that matters

From `hx 25.07.1` in tmux, status line and buffer both read back:

| text | keys | status | buffer after `d` |
|---|---|---|---|
| `one two three` | `w` then `d` | 1:4 | ` two three` (3 bytes gone) |
| `a, b` | `w` then `d` | 1:3 | `ab` (2 bytes gone) |

So on the first line `w` covered `one` (0..3); on the second it covered `", "` (1..3). Both started
with the cursor on the first character of a word. The difference has to be in `reached_target`
(what counts as the next unit) together with what `d` does to the range — not in the word
classification alone. Until that is read line by line from `commands.rs`'s delete path and
`movement.rs`'s `reached_target`, the implementation must not guess: a rule that fits one row
breaks the other.

Next step: fetch `helix-core/src/movement.rs` and the `delete_selection` path in
`helix-term/src/commands.rs`, transliterate `word_move`/`range_to_target`/`reached_target`
keeping their names, and add both rows above as tests.
## `b` and `e`, measured the same way

`hx 25.07.1`, status line read back (the column it prints is the cursor, 1-based):

| text | keys | cursor lands on |
|---|---|---|
| `one two three` | `lllllb` (on the `w` of "two") | the `t` of "two" — `b` collapses to the word start |
| `one two three` | `llllllllb` (on the `t` of "three") | the `t` of "two" — already at a start, it steps back a word |
| `one two three` | `llllle` (on the `w` of "two") | the `o` of "two" — `e` lands on the last character |
| `pencil.` | `lllle` (on the `i`) | the `l` — end of the word |
| `a, b` | `lb` (on the comma) | the `a` |
| `a, b` | `le` (on the comma) | the `b` — `e` on punctuation goes to the end of the next word |

So `b` is a collapse to the start of the current word (one word further back when already there),
and `e` puts the cursor on the last character of the word, looking forward past punctuation and
blanks first. An implementation that selects the whole word for `b` is wrong even though it looks
plausible.