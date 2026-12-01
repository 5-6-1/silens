//! What Enter means on the line the caret is on.
//!
//! A paragraph is one block of lines: Enter ends a line inside it and writes the break the source
//! spells, so that a second Enter on the empty line can turn that break into a paragraph break. A
//! list item, a quote and a heading are structure instead: Enter continues the list, continues the
//! quote and ends the heading, and the line it opens is prose.

use std::ops::Range;

use super::prefix;

/// What Enter asks the file for.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// The key belongs to something else: a table cell, the fence's language row.
    Nothing,
    /// One edit: this span becomes this text.
    Edit(Range<usize>, String),
    /// One edit, with the caret left at `caret` instead of after the text it wrote.
    ///
    /// A line opened above an item is the reader's new line: they stand after its marker, not at
    /// the start of the line the edit pushed down.
    Open(Range<usize>, String, usize),
}

/// The edit Enter makes at `caret`, `shift` meaning "stay inside this item".
pub(super) fn enter(source: &str, caret: usize, shift: bool) -> Answer {
    let mut caret = caret.min(source.len());
    // A press is told to the page in bytes, which can land inside a character.
    while caret > 0 && !source.is_char_boundary(caret) {
        caret -= 1;
    }
    // A table cell is not a line: Enter in one would break the row apart.
    if prefix::in_a_row(source, caret) {
        return Answer::Nothing;
    }
    let start = source[..caret].rfind('\n').map_or(0, |at| at + 1);
    let end = source[caret..].find('\n').map_or(source.len(), |at| caret + at);
    // Inside a fence, and on the fence line itself, a newline is just a newline.
    if fence_line(&source[start..end]) || inside_code(source, caret) {
        return Answer::Edit(caret..caret, "\n".to_owned());
    }
    let head = &source[start..caret];
    let marker = prefix::marker(source, start);
    if head.is_empty() {
        return above(source, start, marker);
    }
    let written = marker.as_ref().map(|span| &source[span.clone()]);
    // Nothing but the marker itself: the reader is done with this list, or with this quote.
    if let Some(written) = written
        && !heading(written)
        && head.trim_end() == written.trim_end()
    {
        let span = marker.expect("the marker this line carries");
        return Answer::Edit(span, "\n".to_owned());
    }
    match written {
        // A heading is one line: what follows it is prose, whatever the caret was doing.
        Some(written) if heading(written) => Answer::Edit(caret..caret, "\n".to_owned()),
        // Inside an item or a quote, Shift+Enter stays in it: the continuation line is indented
        // under the marker so the parser keeps it part of the same block.
        Some(written) => {
            let next = list_next(head).unwrap_or_else(|| written.to_owned());
            let text = match shift {
                true => format!("\\\n{}", " ".repeat(written.len())),
                false => format!("\n{next}"),
            };
            Answer::Edit(caret..caret, text)
        }
        None => Answer::Edit(caret..caret, prose(source, start, end, caret).to_owned()),
    }
}

/// The break a paragraph gets when the caret stands at `caret` on the line `start..end`.
///
/// At the end of the line the break is written as a trailing backslash: a bare newline there would
/// leave a blank line, which ends the paragraph instead of continuing it. In the middle of a line
/// the newline is enough, and the line is split where the reader stands.
fn prose(source: &str, start: usize, end: usize, caret: usize) -> &'static str {
    if caret != end {
        return "\n";
    }
    let line = &source[start..end];
    let already = line.ends_with("  ") || line.ends_with("<br>") || line.ends_with("<br/>");
    match already {
        true => "\n",
        false => "\\\n",
    }
}

/// Enter at the start of a line: open one above it, or close the paragraph.
fn above(source: &str, start: usize, marker: Option<Range<usize>>) -> Answer {
    // Two Enters make a paragraph: the break the first one wrote becomes the blank line between
    // paragraphs, in one edit, so the pair is still one undo.
    // Bytes, not characters: `start` can sit inside a character, and a slice there panics.
    if start >= 2 && &source.as_bytes()[start - 2..start] == b"\\\n" {
        return Answer::Edit(start - 2..start, "\n\n".to_owned());
    }
    let open = marker.as_ref().map(|span| &source[span.clone()]);
    match open {
        // A heading keeps its own line: the line opened above it is blank.
        Some(written) if heading(written) => Answer::Open(start..start, "\n".to_owned(), start),
        // An item opens above with a marker of its own, so the list is not broken in two.
        Some(written) => Answer::Open(start..start, format!("{written}\n"), start + written.len()),
        None => Answer::Open(start..start, "\n".to_owned(), start),
    }
}

/// Whether `written` is a heading's marker, which ends at the line instead of continuing.
fn heading(written: &str) -> bool {
    written.trim_start().starts_with('#')
}

/// Whether this line is a fence's own line, opening or closing.
fn fence_line(line: &str) -> bool {
    let body = line.trim_start();
    body.starts_with("```") || body.starts_with("~~~")
}

/// The marker the next item of `head`'s list should say it with, if `head` is an item.
fn list_next(head: &str) -> Option<String> {
    let indent_len = head.len() - head.trim_start_matches([' ', '\t']).len();
    let indent = &head[..indent_len];
    let rest = &head[indent_len..];
    for sign in ['-', '*', '+'] {
        let open = format!("{sign} [ ] ");
        let done = format!("{sign} [x] ");
        if rest.starts_with(&open) {
            return Some(format!("{indent}{open}"));
        }
        if rest.starts_with(&done) {
            return Some(format!("{indent}{open}"));
        }
        let bullet = format!("{sign} ");
        if rest.starts_with(&bullet) {
            return Some(format!("{indent}{bullet}"));
        }
    }
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 || !rest[digits..].starts_with(['.', ')']) {
        return None;
    }
    let number: u64 = rest[..digits].parse().ok()?;
    let dot = &rest[digits..digits + 1];
    Some(format!("{indent}{}{dot} ", number + 1))
}

/// Whether `caret` sits inside a fenced code block, counted line by line so that one key press
/// does not parse the whole document.
fn inside_code(source: &str, caret: usize) -> bool {
    let mut open = false;
    let mut at = 0;
    for line in source.split('\n') {
        if at > caret {
            break;
        }
        if fence_line(line) {
            open = !open;
        }
        at += line.len() + 1;
    }
    open
}

#[cfg(test)]
#[path = "page_enter_tests.rs"]
mod tests;
