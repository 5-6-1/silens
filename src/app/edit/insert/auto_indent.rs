//! What pressing Enter does to the indentation, and what a closing bracket does on its way in.
//!
//! Only for files the highlighter knows as code: prose and logs carry no indentation worth
//! copying, and a Markdown file that gains four spaces on every Enter is worse than one that
//! does not. The rule is therefore "a syntax grammar owns this row", decided by the caller, and
//! the unit itself is the reader's choice (`tab_width` / `indent_tabs`).
//!
//! The second half is the one that makes it feel like an editor: a row ending in an opening
//! bracket gets one more level, and a closing bracket typed at the margin gives that level back.

use super::doc::Doc;
use crate::app::doc::TextEdit;

/// One opening character that promises a level, and the ones that give it back.
fn opens(text: &str) -> bool {
    text.chars().last().is_some_and(|ch| matches!(ch, '{' | '[' | '(' | ':'))
}

/// The leading whitespace of one line, as far as `prefix` can see it.
fn leading(prefix: &str) -> &str {
    let end = prefix.find(|ch: char| ch != ' ' && ch != '\t').unwrap_or(prefix.len());
    &prefix[..end]
}

/// Insert a newline, carrying the indentation this row has.
///
/// `unit` is `None` when the reader is looking at prose: then this is a plain newline.
pub(crate) fn enter(doc: &mut Doc, unit: Option<&str>) {
    let range = doc.selection().unwrap_or((doc.caret(), doc.caret()));
    let Some(unit) = unit else {
        let _ = doc.commit_structural(TextEdit::new(range.0, range.1, "\n"));
        return;
    };
    let (row, column) = doc.line_col(doc.caret());
    let before = doc.row_chunk(row, 0, column).0;
    // The row's own indentation, even when the row is empty: Enter twice inside a block stays at
    // that block's level. It cannot drift, because the indent is copied, not added to.
    let indent = leading(&before);
    let deeper = if opens(before.trim_end()) { unit } else { "" };
    let _ = doc.commit_structural(TextEdit::new(range.0, range.1, format!("\n{indent}{deeper}")));
}

/// Take one level back when a closing bracket is typed at the margin.
///
/// Called before the character goes in, and only does something when the row before the caret is
/// nothing but indentation: `    }` typed on an indented blank row lines up with its opener.
pub(crate) fn before_typing(doc: &mut Doc, text: &str, unit: Option<&str>) {
    let Some(unit) = unit else {
        return;
    };
    if !matches!(text, "}" | "]" | ")") {
        return;
    }
    let (row, column) = doc.line_col(doc.caret());
    if column == 0 {
        return;
    }
    let before = doc.row_chunk(row, 0, column).0;
    if !before.chars().all(|ch| ch == ' ' || ch == '\t') || before.len() < unit.len() {
        return;
    }
    let from = doc.row_start(row) + before.len() - unit.len();
    let _ = doc.commit_typing(TextEdit::new(from, doc.caret(), ""));
}

#[cfg(test)]
#[path = "auto_indent_tests.rs"]
mod tests;
