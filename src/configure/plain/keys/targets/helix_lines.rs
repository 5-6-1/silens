//! The line-shaped helpers the translator keeps apart from the edit arms: rows a selection
//! touches, whole-line ranges, joining, and where an insertion starts.
//!
//! hx reads every one of these through `Range::line_range` and its line helpers, so they are
//! spelled once here instead of inside the `apply` match.

use super::doc::Doc;
use super::helix::{InsertKind, Range};

/// Joins the lines a selection covers, transcribing hx's `join_selections_impl`; `Alt-J` writes
/// a run of lines with each line break turned into one space.
///
/// One edit per line break inside the selection: the break and the next line's leading blanks go,
/// a single space takes their place, and a next line that holds nothing but blanks adds no space.
/// The first line's own trailing blanks stay — hx measures `a  \n  b` joined as `a   b`.
pub(crate) fn join(doc: &mut Doc, range: Range) -> bool {
    let (first, mut last) = rows_touched(doc, range);
    if first == last {
        if last + 1 >= doc.line_count() {
            return false;
        }
        last += 1;
    }
    let mut batch = Vec::new();
    for line in (first..last).rev() {
        let start = line_break_start(doc, line);
        let mut end = doc.index_of(line + 1, 0);
        while end < doc.len() {
            let ch = super::helix_word::char_at(doc, end);
            if ch != ' ' && ch != '\t' {
                break;
            }
            end += ch.len_utf8();
        }
        let blank = end == line_break_start(doc, line + 1);
        batch.push(crate::text_edit::TextEdit::new(start, end, if blank { "" } else { " " }));
    }
    !batch.is_empty() && doc.commit_current(&batch).is_ok()
}

/// The rows a selection touches, by hx's `Range::line_range` rule: the row of `from` through the
/// row of the character before `to`.
pub(crate) fn rows_touched(doc: &Doc, range: Range) -> (usize, usize) {
    let (first, _) = doc.line_col(range.from());
    let last = doc.prev_char(range.to()).max(range.from());
    let (last, _) = doc.line_col(last);
    (first, last)
}

/// hx's `select_line_impl(Extend::Below)`: `x` takes the lines the selection covers, and one
/// more line per count once the selection already fills them. The range runs through the last
/// line's break, which is why `xd` removes the whole line.
pub(crate) fn select_line(doc: &Doc, range: Range, count: usize) -> Range {
    let fewest = |a: usize, b: usize| (a + b).min(doc.line_count());
    let (start_line, end_line) = (doc.line_col(range.from()).0, doc.line_col(range.to()).0);
    let start = doc.index_of(start_line, 0);
    // hx counts lines, not presses: `2x` on "aaa\nbbb\nccc" takes the first two lines, and `x x`
    // lands on the same selection, so a range that already spans whole lines extends from its end.
    let count = count.max(1);
    // The last line the range already covers comes from the character before `to`, so a selection
    // ending exactly on a line break still belongs to the line it covers.
    let last_line = doc.line_col(doc.prev_char(range.to()).max(range.from())).0;
    let at_bounds = range.from() == start && range.to() == doc.index_of(last_line + 1, 0);
    let target = if at_bounds { fewest(last_line, count + 1) } else { fewest(start_line, count) };
    // hx records the selection as linewise here (`Selection::with_direction` plus the line check
    // in `selection_is_linewise`), which is what makes `c` keep the break and `C` skip the short
    // lines instead of sliding a column.
    let mut picked = if range.head >= range.anchor {
        Range::new(start, doc.index_of(target, 0))
    } else {
        Range::new(doc.index_of(fewest(end_line, 1), 0), doc.index_of(fewest(start_line, count), 0))
    };
    picked.linewise = true;
    picked
}

/// hx's `extend_to_line_bounds` (`X`): the whole lines the selection touches, its direction kept.
pub(crate) fn line_bounds(doc: &Doc, range: Range) -> Range {
    // hx's `Range::line_range` reads the line of the character BEFORE `to`, so a selection whose
    // end sits exactly on a line break belongs to the line it covers. Reading `to`'s own line
    // instead makes `X` grow a line on every second press — `XX` has to be `X`.
    let (start_line, _) = doc.line_col(range.from());
    let last = doc.prev_char(range.to()).max(range.from());
    let (end_line, _) = doc.line_col(last);
    let start = doc.index_of(start_line, 0);
    let end = doc.index_of((end_line + 1).min(doc.line_count()), 0);
    if range.head < range.anchor { Range::new(end, start) } else { Range::new(start, end) }
}

/// The offset of the line break that ends `row`, or the document's length for the last row.
pub(crate) fn line_break_start(doc: &Doc, row: usize) -> usize {
    let next = doc.index_of(row + 1, 0);
    if next == 0 { doc.len() } else { doc.prev_char(next) }
}

/// Where `i`, `a`, `I`, `A`, `o` and `O` start writing.
pub(crate) fn insert_point(doc: &Doc, range: Range, kind: InsertKind) -> usize {
    let (row, _) = doc.line_col(range.cursor(doc));
    match kind {
        InsertKind::Before => range.from(),
        InsertKind::After => doc.next_char(range.to().saturating_sub(1).max(range.from())),
        InsertKind::LineStart => doc.index_of(row, 0),
        InsertKind::LineEnd => line_break_start(doc, row),
        InsertKind::LineBelow => {
            let end = line_break_start(doc, row);
            if end == doc.len() { doc.len() } else { doc.next_char(end) }
        }
        InsertKind::LineAbove => doc.index_of(row, 0),
    }
}
