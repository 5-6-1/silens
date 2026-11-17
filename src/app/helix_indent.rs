//! `>` and `<`: hx's `indent` / `unindent` (`helix-term/src/commands.rs:4856` and `:4879`).
//!
//! hx cuts the work in two. `get_lines` turns each selection into the lines its `line_range` covers
//! (the line of `from` through the line of `to`, each line once); then `indent` inserts
//! `indent_style.repeat(count)` at the start of every line that is not blank, and `unindent`
//! deletes the leading blanks up to `count * indent_width` columns, measuring a tab as "round up to
//! the next tab stop". Both leave select mode, and a position after an insertion ends up past it,
//! which is why the cursor keeps the character it was on.
//!
//! One deliberate difference is the key itself. hx's `>` is an operator that waits for a motion
//! (`>>` for a line); this editor's model is "select, then act" — the same reason `d` deletes the
//! selection instead of waiting — so `>` shifts the lines of the current selection, which is hx's
//! `>>` on an empty one. `helix-parity.md` records that.
use super::doc::Doc;
use super::helix::{Helix, Range};

/// `>` and `<`: shift the lines the selection covers. They carry the count like the digits do, and
/// they act at once — this editor's model is "select, then act", so `>` is hx's `>>` on an empty
/// selection.
pub(crate) fn keys(doc: &mut Doc, state: &mut Helix, chars: &[char], unit: &str) -> Option<bool> {
    let [mark @ ('>' | '<')] = chars else {
        return None;
    };
    let count = state.count.take().unwrap_or(1);
    let moved = shift_lines(doc, state.range, unit, *mark == '<', count);
    if let Some(range) = moved {
        state.range = range;
        super::helix_apply::sync(doc, range);
    }
    Some(moved.is_some())
}

/// A tab measures like hx's default `tab-width`, because that setting is not on this path.
const TAB_STOP: usize = 4;

/// Shift the lines the range covers by `count` levels. Returns the range it leaves behind, or
/// `None` when nothing moved (every covered line blank, or no whitespace to take away).
pub(crate) fn shift_lines(
    doc: &mut Doc, range: Range, unit: &str, dedent: bool, count: usize,
) -> Option<Range> {
    let mut cursor = range.cursor(doc);
    let mut changed = false;
    for row in covered_lines(doc, range) {
        let start = doc.index_of(row, 0);
        let end = super::helix_apply::line_break_start(doc, row);
        if doc.slice(start, end).trim().is_empty() {
            // hx skips a blank line rather than giving it an indent it would have to carry.
            continue;
        }
        if dedent {
            let limit = if unit == "\t" { TAB_STOP * count } else { unit.len() * count };
            let len = leading_blank_len(doc, start, end, limit);
            if len == 0 {
                continue;
            }
            doc.replace_range(start, start + len, "");
            cursor = if cursor >= start + len { cursor - len } else { start };
        } else {
            let indent = unit.repeat(count);
            doc.replace_range(start, start, &indent);
            if start <= cursor {
                cursor += indent.len();
            }
        }
        changed = true;
    }
    changed.then_some(Range::point(cursor))
}

/// The rows `range.line_range` covers: the line of `from` through the line of `to`, and `to` itself
/// counts — hx selects by character, so a selection whose head sits on the first character of a line
/// includes that line.
fn covered_lines(doc: &Doc, range: Range) -> Vec<usize> {
    let first = doc.line_col(range.from()).0;
    let last = doc.line_col(range.to().min(doc.len())).0;
    (first..=last).collect()
}

/// How many bytes of leading blanks add up to `limit` columns, a tab reaching the next stop.
fn leading_blank_len(doc: &Doc, start: usize, end: usize, limit: usize) -> usize {
    let mut width = 0;
    let mut pos = start;
    while pos < end {
        let ch = super::helix_word::char_at(doc, pos);
        match ch {
            ' ' => width += 1,
            '\t' => width = (width / TAB_STOP + 1) * TAB_STOP,
            _ => break,
        }
        pos += ch.len_utf8();
        if width >= limit {
            break;
        }
    }
    pos - start
}

#[cfg(test)]
#[path = "helix_indent_tests.rs"]
mod tests;
