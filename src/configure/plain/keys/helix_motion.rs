//! Motions, shaped by what the real hx does when you press the keys.
//!
//! Read from `helix-core/src/movement.rs` and checked against `hx 25.07.1` in tmux: a horizontal
//! move takes the range's cursor, walks characters and collapses onto a point; a vertical move
//! remembers the column it aims at (`hx`'s `old_visual_position`) so coming back through a short
//! line finds the column again. Word motions live in `helix_word`, next to the upstream code.
use super::doc::Doc;
use super::helix::{Motion, Range};
use super::helix_word::{WordMotionTarget, char_at, is_eol, is_whitespace, word_move};

/// How many characters one motion may walk before giving up. Guards a pathological line.
const WALK: usize = 4096;

/// Applies one motion. `extend` keeps the anchor (select mode); otherwise the range collapses.
pub(crate) fn apply(doc: &Doc, range: Range, motion: Motion, count: usize, extend: bool) -> Range {
    let count = count.max(1);
    match motion {
        Motion::Left => horizontal(doc, range, false, count, extend),
        Motion::Right => horizontal(doc, range, true, count, extend),
        Motion::Up => vertical(doc, range, false, count, extend),
        Motion::Down => vertical(doc, range, true, count, extend),
        // hx's `w`/`b`/`e` keep a width: `d` after them deletes the range, not one character.
        Motion::WordNext => word_move(doc, range, count, WordMotionTarget::NextWordStart),
        Motion::WordPrev => word_move(doc, range, count, WordMotionTarget::PrevWordStart),
        Motion::WordEnd => word_move(doc, range, count, WordMotionTarget::NextWordEnd),
        Motion::LongWordNext => word_move(doc, range, count, WordMotionTarget::NextLongWordStart),
        Motion::LongWordPrev => word_move(doc, range, count, WordMotionTarget::PrevLongWordStart),
        Motion::LongWordEnd => word_move(doc, range, count, WordMotionTarget::NextLongWordEnd),
        Motion::LineStart => place(doc, range, line_start(doc, range.cursor(doc)), extend),
        Motion::LineEnd => place(doc, range, line_end(doc, range.cursor(doc)), extend),
        Motion::FirstNonBlank => {
            let at = first_non_blank(doc, range.cursor(doc));
            place(doc, range, at, extend)
        }
        Motion::FileStart => place(doc, range, 0, extend),
        Motion::FileEnd => {
            let at = last_line_start(doc);
            place(doc, range, at, extend)
        }
        Motion::GotoLine(row) => {
            let at = doc.index_of(row.saturating_sub(1), 0);
            place(doc, range, at, extend)
        }
        Motion::Find { target, forward, till } => {
            let cursor = range.cursor(doc);
            let at = find(doc, cursor, target, forward, till, count);
            if extend || at == cursor {
                place(doc, range, at, extend)
            } else if forward {
                // hx selects from where the cursor was through the character it found: on
                // "abc.def", `f.` then `d` leaves "def", and `t.` then `d` leaves ".def".
                Range::new(cursor, doc.next_char(at))
            } else {
                // `F` takes the character it found, `T` stops one short of it — the mirror of the
                // forward pair, where `find` already hands back the slot before the target.
                //
                // The anchor moves one past the cursor cell first: hx's `find_char_impl` calls
                // `Range::point(cursor).put_cursor(text, pos, true)`, and `put_cursor` walks an
                // anchor that ends up right of the target one grapheme forward. Measured on
                // `abcd` with the cursor on `d`: `F b` then `d` leaves `a` (it deleted `bcd`),
                // and `T b` then `d` leaves `ab` (it deleted `cd`).
                Range::new(doc.next_char(cursor), if till { doc.next_char(at) } else { at })
            }
        }
    }
}

fn place(doc: &Doc, range: Range, at: usize, extend: bool) -> Range {
    let at = at.min(doc.len());
    if extend { Range::new(range.anchor, at) } else { Range::point(at) }
}

fn horizontal(doc: &Doc, range: Range, forward: bool, count: usize, extend: bool) -> Range {
    // In select mode the head is the end that moves; a collapsing move starts at the cursor.
    let mut at = if extend { range.head } else { range.cursor(doc) };
    for _ in 0..count {
        let next = if forward { doc.next_char(at) } else { doc.prev_char(at) };
        if next == at {
            break;
        }
        at = next;
    }
    place(doc, range, at, extend)
}

fn vertical(doc: &Doc, range: Range, down: bool, count: usize, extend: bool) -> Range {
    let from = if extend { range.head } else { range.cursor(doc) };
    let (row, _) = doc.line_col(from);
    // The aim is a count of display cells, the way hx's `move_vertically` reads its column from
    // `visual_offset_from_block`: six cells into `中文测试` is its fourth character, six cells into
    // `abcdefgh` is its seventh, and a run of `j` has to keep the same screen column across them.
    let line_begin = doc.index_of(row, 0);
    let column = super::visual_width::width(&doc.slice(line_begin, from));
    let (goal_row, goal_column) = range.goal.unwrap_or((row, column));
    let last = doc.line_count().saturating_sub(1);
    let target = if down { (row + count).min(last) } else { row.saturating_sub(count) };
    let (target_begin, text) = line_text(doc, target);
    let at = target_begin + super::visual_width::index(&text, goal_column);
    // hx's vertical motion keeps the block on the character it lands on, and the far end of an
    // extended range is one past the character its cursor holds. A `j` therefore grows the range
    // through the target row's first character (`v j` on "a\nb\nc" covers `a\nb`), while a `k`
    // leaves the head where it is and moves the anchor up to the row it reached.
    let mut moved = if extend {
        if down {
            Range::new(range.anchor, doc.next_char(at).min(doc.len()))
        } else {
            Range::new(at, range.head)
        }
    } else {
        Range::point(at)
    };
    // The aim only ever moves forward, so coming back through a short line finds the column.
    moved.goal = Some((target.max(goal_row), goal_column));
    moved
}

/// A row's start and its text without the line break, which is what its cells are counted over.
fn line_text(doc: &Doc, row: usize) -> (usize, String) {
    let start = doc.index_of(row, 0);
    // The last row has no row after it to read a start from, and the file need not end in a break:
    // asking for that row clamps to zero and the text comes back empty, which put the cursor on
    // the row start instead of the goal column.
    let end = if row + 1 < doc.line_count() { doc.index_of(row + 1, 0) } else { doc.len() };
    let text = doc.slice(start, end).trim_end_matches(['\n', '\r']).to_string();
    (start, text)
}

fn line_start(doc: &Doc, at: usize) -> usize {
    let (row, _) = doc.line_col(at);
    doc.index_of(row, 0)
}

fn line_end(doc: &Doc, at: usize) -> usize {
    let (row, _) = doc.line_col(at);
    let start = doc.index_of(row, 0);
    let next = doc.index_of(row + 1, 0);
    let end = if next == 0 { doc.len() } else { doc.prev_char(next) };
    // hx's `goto_line_end_impl` takes `prev_grapheme_boundary` of the line's exclusive end, so the
    // cursor sits ON the last character. Stopping at the break put the block one cell past the
    // last glyph — the model said "end of line", the reader saw it hanging off the text.
    if end > start { doc.prev_char(end) } else { start }
}

fn first_non_blank(doc: &Doc, at: usize) -> usize {
    let (row, _) = doc.line_col(at);
    let start = doc.index_of(row, 0);
    let next = doc.index_of(row + 1, 0);
    let text = doc.slice(start, if next == 0 { doc.len() } else { next });
    let mut offset = start;
    for ch in text.chars() {
        if is_eol(ch) {
            break;
        }
        if !is_whitespace(ch) {
            return offset;
        }
        offset = doc.next_char(offset);
    }
    start
}

fn find(doc: &Doc, from: usize, target: char, forward: bool, till: bool, count: usize) -> usize {
    let mut at = from;
    let mut found = 0;
    for _ in 0..WALK {
        let next = if forward { doc.next_char(at) } else { doc.prev_char(at) };
        if next == at {
            break;
        }
        at = next;
        let ch = char_at(doc, at);
        // No line limit: hx's `find_char` walks the whole buffer, so `f`/`t` reach the next line
        // too (measured: in hx 25.07.1 `f` is not confined to the line the cursor is on).
        if ch == target {
            found += 1;
            if found == count {
                return if till && forward { doc.prev_char(at) } else { at };
            }
        }
    }
    from
}

/// Where hx's `ge` lands: the start of the last line that holds a character.
///
/// A file ending in a line break has one more, empty line in the text model, and hx's
/// `goto_last_line` does not stop there: measured in hx 25.07.1, `ge` then `xd` on `1⏎2⏎3⏎`
/// leaves `1⏎2⏎`, so the cursor was on the `3` line, not on the empty line after it.
fn last_line_start(doc: &Doc) -> usize {
    let text = doc.text();
    let bytes = text.as_ref().as_bytes();
    let mut probe = bytes.len();
    if probe > 0 && bytes[probe - 1] == b'\n' {
        probe -= 1;
        if probe > 0 && bytes[probe - 1] == b'\r' {
            probe -= 1;
        }
    }
    if probe == 0 {
        return 0;
    }
    line_start(doc, probe.min(doc.len()))
}
