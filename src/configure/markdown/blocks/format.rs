//! Markdown formatting over the source: the toolbar rows and the chords both land here.
//!
//! Every command works on the *source* text, never on the rendered page, and every command commits
//! its planned edits as one batch through the document tool, so `u` takes back the markers and the
//! insertion together.

use crate::app::doc::{Doc, TextEdit};
use crate::i18n::{self, Val};

/// One formatting command, named the way the toolbar and the chords name it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Format {
    Bold,
    Italic,
    Strike,
    Code,
    /// `[text](url)`; `url` comes from the dialog, or is empty for `[](…)`.
    Link,
    /// `# ` … `###### `, toggling when the line already carries that exact level.
    Heading(u8),
    Bullet,
    Ordered,
    /// Flip the `[ ]` / `[x]` of the caret's line: the click on a box in the page lands here.
    TaskToggle,
    /// A `rows × cols` table skeleton, inserted below the caret's line.
    Table {
        rows: usize,
        cols: usize,
    },
    /// A row added below the caret's row, or the caret's row removed.
    TableRow {
        add: bool,
    },
    /// A column added left of the caret's column, or that column removed.
    TableColumn {
        add: bool,
    },
    /// The alignment of the caret's column, written into the table's alignment row.
    TableAlign(crate::configure::Align),
}

impl Format {
    /// The marker a wrapping command puts on both sides, if it is one.
    fn wrap(self) -> Option<&'static str> {
        match self {
            Format::Bold => Some("**"),
            Format::Italic => Some("*"),
            Format::Strike => Some("~~"),
            Format::Code => Some("`"),
            _ => None,
        }
    }
}

/// Apply `format` to the active selection (or the caret's line / position) and report whether the
/// document changed, so the caller knows whether to repaint and whether to save.
pub(crate) fn apply(doc: &mut Doc, format: Format, url: Option<&str>) -> bool {
    let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.caret()));
    match format {
        Format::Link => link(doc, from, to, url.unwrap_or("")),
        // The level is the only thing a heading needs from the caller, so the closure is spelled
        // as a function of both and the row walk stays a plain `fn`.
        Format::Heading(level) => lines(doc, from, to, &|text| heading(text, level)),
        Format::Bullet => lines(doc, from, to, &|text| prefixed(text, "- ")),
        Format::Ordered => lines(doc, from, to, &|text| prefixed(text, "1. ")),
        Format::TaskToggle => super::task::toggle(doc, doc.caret()),
        Format::Table { rows, cols } => table(doc, to, rows, cols),
        Format::TableRow { add } => super::table::row(doc, add),
        Format::TableColumn { add } => super::table::column(doc, add),
        Format::TableAlign(to) => super::table::align(doc, to),
        _ => wrap(doc, from, to, format.wrap().unwrap_or("")),
    }
}

/// Put `marker` on both sides of `from..to`, keeping the same text selected so a second press can
/// take the markers off again by hand — the reader's selection is what they were working on.
fn wrap(doc: &mut Doc, from: usize, to: usize, marker: &str) -> bool {
    if marker.is_empty() {
        return false;
    }
    // A whole-line selection carries the break with it; markers belong around the words, not
    // around the newline, or the next line starts bold too. The break is found one character at
    // a time: asking the rope for the byte before `to` splits a CJK glyph and panics.
    let mut to = to;
    while to > from {
        let previous = doc.prev_char(to);
        let last = doc.bytes_in(previous, to);
        if last == "\n" || last == "\r" {
            to = previous;
        } else {
            break;
        }
    }
    let inner = doc.slice(from, to);
    let width = marker.len();
    let written = format!("{marker}{inner}{marker}");
    if doc.commit_current(&[TextEdit::new(from, to, written)]).is_err() {
        return false;
    }
    doc.move_caret(from + width, false);
    doc.move_caret(to + width, true);
    true
}

/// `[text](url)`: an empty selection becomes the word 链接文本, so the reader can type over it.
fn link(doc: &mut Doc, from: usize, to: usize, url: &str) -> bool {
    let mut text = doc.slice(from, to);
    if text.is_empty() {
        text.push_str(&i18n::t("md-link-text"));
    }
    let written = format!("[{text}]({url})");
    if doc.commit_current(&[TextEdit::new(from, to, written)]).is_err() {
        return false;
    }
    let inner_from = from + 1;
    let inner_to = inner_from + text.len();
    doc.move_caret(inner_from, false);
    doc.move_caret(inner_to, true);
    true
}

/// Write `[text](url)` where the caret is, for the link dialog, which already asked both questions.
///
/// One document-tool commit, so the whole link is one undo step like every other formatting command.
pub(crate) fn apply_link(doc: &mut Doc, text: &str, url: &str) -> bool {
    let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.caret()));
    let text = if text.trim().is_empty() { doc.slice(from, to) } else { text.to_owned() };
    // Nothing selected and nothing typed: leave the words the reader can type over, the same
    // placeholder the plain `Format::Link` path uses.
    let text = if text.is_empty() { i18n::t("md-link-text") } else { text };
    let url = url.trim();
    if url.is_empty() {
        return false;
    }
    let written = format!("[{text}]({url})");
    if doc.commit_current(&[TextEdit::new(from, to, written)]).is_err() {
        return false;
    }
    doc.move_caret(from + 1, false);
    doc.move_caret(from + 1 + text.len(), true);
    true
}

/// Rewrite every line the selection touches as one batch, then reselect the rewritten rows.
fn lines<F>(doc: &mut Doc, from: usize, to: usize, rewrite: &F) -> bool
where
    F: Fn(&str) -> String,
{
    let first = doc.line_col(from).0;
    // A selection that ends exactly at a line start does not touch that line: `0..4` on "a\nb\nc"
    // is `a\nb`, not `a\nb\nc`. Without this the last row grew a marker of its own.
    // The byte before the end is found by walking to the previous character: `to - 1` lands in
    // the middle of a CJK glyph and the rope refuses it.
    let last = if to > from { doc.line_col(doc.prev_char(to)).0 } else { first };
    let mut edits = Vec::new();
    for row in first..=last {
        let start = doc.row_start(row);
        let end = if row + 1 < doc.line_count() { doc.index_of(row + 1, 0) } else { doc.len() };
        // The break is not part of the line's text: rewriting it would eat the newline.
        let text = doc.slice(start, end);
        let body = text.trim_end_matches(['\n', '\r']);
        let break_part = &text[body.len()..];
        let next = rewrite(body);
        if next != body {
            edits.push(TextEdit::new(start, end, format!("{next}{break_part}")));
        }
    }
    if edits.is_empty() || doc.commit_current(&edits).is_err() {
        return false;
    }
    // The commit leaves the caret at the first replacement, and the next command would then act on
    // a different set of lines. Formatting puts the selection back over the rows it just changed,
    // so pressing the same command again takes the markers off the same block instead of one line.
    let back = doc.row_start(first);
    let end = if last + 1 < doc.line_count() { doc.index_of(last + 1, 0) } else { doc.len() };
    let end = end.max(back);
    doc.move_caret(back, false);
    doc.move_caret(end, true);
    true
}

/// `# ` … `###### `, or off when the line already sits at that level.
fn heading(text: &str, level: u8) -> String {
    let level = level.clamp(1, 6);
    let (existing, rest) = split_heading(text);
    if existing == usize::from(level) {
        return rest.to_owned();
    }
    format!("{} {rest}", "#".repeat(usize::from(level)))
}

/// `- ` / `1. `, or off when the line already starts with that marker.
fn prefixed(text: &str, marker: &str) -> String {
    if let Some(rest) = text.strip_prefix(marker) {
        return rest.to_owned();
    }
    format!("{marker}{}", strip_list(text))
}

/// A line without any list marker, so switching from `- ` to `1. ` replaces instead of stacking.
fn strip_list(text: &str) -> &str {
    let trimmed = text.trim_start();
    let after_dash = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* "));
    if let Some(rest) = after_dash {
        return rest;
    }
    let digits: usize = trimmed.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && trimmed[digits..].starts_with(". ") {
        return &trimmed[digits + 2..];
    }
    text
}

/// How many `#` start the line, and the text after them (with the one space removed).
fn split_heading(text: &str) -> (usize, &str) {
    let hashes = text.chars().take_while(|ch| *ch == '#').count();
    if hashes == 0 || hashes > 6 {
        return (0, text);
    }
    let rest = &text[hashes..];
    match rest.strip_prefix(' ') {
        Some(rest) => (hashes, rest),
        None => (0, text),
    }
}

/// A GFM table skeleton below the caret's line, with the header row selected so the reader can
/// type the first column name straight away.
fn table(doc: &mut Doc, at: usize, rows: usize, cols: usize) -> bool {
    let rows = rows.max(2);
    let cols = cols.max(1);
    let mut text = String::new();
    text.push('|');
    for column in 0..cols {
        text.push_str(&format!(
            " {} |",
            i18n::tf("md-column-header", &[("n", Val::Num((column + 1) as f64))])
        ));
    }
    text.push('\n');
    text.push('|');
    for _ in 0..cols {
        text.push_str(" --- |");
    }
    for _ in 1..rows {
        text.push('\n');
        text.push('|');
        for _ in 0..cols {
            text.push_str("  |");
        }
    }
    let (row, _) = doc.line_col(at);
    let insert_at = if row + 1 < doc.line_count() {
        doc.index_of(row + 1, 0)
    } else {
        // The last line has no break after it, so the table needs one of its own.
        text.insert(0, '\n');
        doc.len()
    };
    doc.commit_current(&[TextEdit::new(insert_at, insert_at, text)]).is_ok()
}

#[cfg(test)]
#[path = "format_tests.rs"]
mod tests;
