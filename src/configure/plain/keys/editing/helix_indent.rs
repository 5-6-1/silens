//! `>` and `<`: hx's `indent` / `unindent` (`helix-term/src/commands.rs:4856` and `:4879`).
//!
//! hx cuts the work in two. `get_lines` turns each selection into the lines its `line_range` covers
//! (the line of `from` through the line before `to`); then `indent` inserts `indent_style.repeat
//! (count)` at the start of every line that is not blank, and `unindent` deletes the leading blanks
//! up to `count * indent_width` columns, measuring a tab as "round up to the next tab stop".
//!
//! Two things matter to a reader and are easy to get wrong:
//!
//! - The selection survives. hx maps the ranges through the same transaction, so a selection stays
//!   a selection and `>>>` indents the same lines three levels instead of collapsing after the
//!   first press.
//! - The unit follows the file's language, like hx's `indent_style`: four spaces in Rust, two in
//!   the data formats, a tab in Go and C, and a single space when nothing says otherwise.
//!
//! One deliberate difference is the key itself. hx's `>` is an operator that waits for a motion
//! (`>>` for a line); this editor's model is "select, then act" — the same reason `d` deletes the
//! selection instead of waiting — so `>` shifts the lines of the current selection, which is hx's
//! `>>` on an empty one. `helix-parity.md` records that.
use super::doc::Doc;
use super::helix::{Helix, Range};

/// The indentation this file should get. hx reads it from the language's `indent` table; the
/// extension is the closest thing this editor has to a language.
pub(crate) fn unit_for(path: Option<&std::path::Path>) -> &'static str {
    let extension = path.and_then(std::path::Path::extension).and_then(std::ffi::OsStr::to_str);
    match extension {
        Some("rs" | "py" | "java" | "kt" | "cs" | "php") => "    ",
        Some("go" | "c" | "h" | "cc" | "cpp" | "hpp" | "mk") => "\t",
        Some(
            "js" | "jsx" | "ts" | "tsx" | "json" | "css" | "scss" | "html" | "xml" | "yml" | "yaml"
            | "toml" | "md" | "lua" | "sql",
        ) => "  ",
        // A file of unknown kind gets the narrowest honest step: one space. Anything wider invents
        // a language the reader's file does not claim to be.
        _ => " ",
    }
}

/// Which unit `>` and `<` use, published once a frame by the frame that knows the file's path.
fn unit_id() -> egui::Id {
    egui::Id::unique("silens/helix-indent-unit")
}

/// Publish the unit for this frame's file. Called from `viewer_body`, which is the only place that
/// knows the path; the translator itself only ever sees one document.
pub(crate) fn publish(ctx: &egui::Context, path: Option<&std::path::Path>) {
    let unit = unit_for(path);
    ctx.data_mut(|data| data.insert_temp(unit_id(), unit));
}

fn unit(ctx: &egui::Context) -> &'static str {
    ctx.data(|data| data.get_temp::<&'static str>(unit_id())).unwrap_or(" ")
}

/// `>` and `<`: shift the lines the selection covers. They carry the count like the digits do, and
/// they act at once — this editor's model is "select, then act", so `>` is hx's `>>` on an empty
/// selection.
pub(crate) fn keys(
    ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, chars: &[char],
) -> Option<bool> {
    let [mark @ ('>' | '<')] = chars else {
        return None;
    };
    let count = state.count.take().unwrap_or(1);
    let moved = shift_lines(doc, state.range, unit(ctx), *mark == '<', count);
    if let Some(range) = moved {
        state.range = range;
        super::helix_apply::sync(doc, range);
    }
    Some(moved.is_some())
}

/// A tab measures like hx's default `tab-width`, because that setting is not on this path.
const TAB_STOP: usize = 4;

/// One line's edit: where it starts, how many bytes it takes away, and what it puts in.
type Edit = (usize, usize, Option<String>);

/// Shift the lines the range covers by `count` levels. Returns the range it leaves behind, or
/// `None` when nothing moved (every covered line blank, or no whitespace to take away).
pub(crate) fn shift_lines(
    doc: &mut Doc, range: Range, unit: &str, dedent: bool, count: usize,
) -> Option<Range> {
    let mut edits: Vec<Edit> = Vec::new();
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
            edits.push((start, len, None));
        } else {
            edits.push((start, 0, Some(unit.repeat(count))));
        }
    }
    if edits.is_empty() {
        return None;
    }
    // The range is mapped first, against the buffer as it stands, then all edits commit together.
    let from = mapped(range.from(), &edits);
    let to = mapped(range.to(), &edits);
    let batch: Vec<crate::app::doc::TextEdit> = edits
        .iter()
        .map(|(start, removed, insert)| {
            crate::app::doc::TextEdit::new(*start, start + removed, insert.as_deref().unwrap_or(""))
        })
        .collect();
    let _ = doc.commit_current(&batch);
    Some(if range.head < range.anchor { Range::new(to, from) } else { Range::new(from, to) })
}

/// Where a position lands after `edits`. An insertion at the position pushes it right, which is
/// what hx's transaction does (the block ends up after the tabs it just wrote); a position inside
/// a removal collapses to its start.
///
/// Every edit is compared against the ORIGINAL position: an edit further down the file must not
/// move a position that started above it.
fn mapped(position: usize, edits: &[Edit]) -> usize {
    let mut delta: isize = 0;
    for (start, removed, insert) in edits {
        let inserted = insert.as_ref().map_or(0, String::len) as isize;
        if position > *start && position < start + removed {
            // Inside the run the edit takes away: the position collapses to its start.
            delta += *start as isize - position as isize;
        } else if position > *start {
            delta += inserted - *removed as isize;
        } else if position == *start && *removed == 0 {
            // An insertion exactly at the position pushes it past the text just written.
            delta += inserted;
        }
    }
    (position as isize + delta).max(0) as usize
}

/// The rows `range.line_range` covers: the line of `from` through the line of the character before
/// `to`. A selection whose end sits on a line break belongs to the line it covers, so `>>>` does
/// not creep one line further on every press.
fn covered_lines(doc: &Doc, range: Range) -> Vec<usize> {
    let first = doc.line_col(range.from()).0;
    let last_char = doc.prev_char(range.to()).max(range.from());
    let last = doc.line_col(last_char).0;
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
