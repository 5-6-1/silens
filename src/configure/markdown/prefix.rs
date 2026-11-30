//! The structural marker in front of a block, and how it turns back into text.
//!
//! A heading's `#`, a quote's `>`, a list's `- ` or `1. ` are bytes in the file like any other,
//! but they are not what the reader is reading: the caret stays in the content, and the marker is
//! reached on purpose. Pressing Backspace at the content start is that purpose for a list — the
//! marker is kept as text and the item stops being a list, which is what `- a` → `-a` says.

use super::map::{self, Kind};
use std::ops::Range;

#[cfg(test)]
#[path = "prefix_tests.rs"]
mod prefix_tests;

/// The marker in front of `at`'s line: indentation, the marker itself and the spaces after it.
pub(super) fn marker(shown: &str, at: usize) -> Option<Range<usize>> {
    let mut at = at.min(shown.len());
    // A press is told to the page in bytes, which can land inside a character; the line it means
    // is the one that character belongs to.
    while !shown.is_char_boundary(at) {
        at -= 1;
    }
    let start = shown[..at].rfind('\n').map_or(0, |newline| newline + 1);
    let line_end = shown[start..].find('\n').map_or(shown.len(), |newline| start + newline);
    let line = &shown[start..line_end];
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    let body = &line[indent..];
    let end = heading_end(body).or_else(|| quote_end(body)).or_else(|| list_end(body))?;
    Some(start..start + indent + end)
}

/// `### ` — the hashes a heading opens with and the space that follows them.
fn heading_end(body: &str) -> Option<usize> {
    let hashes = body.len() - body.trim_start_matches('#').len();
    if hashes == 0 {
        return None;
    }
    let rest = &body[hashes..];
    match rest.is_empty() || rest.starts_with(' ') {
        true => Some(hashes + rest.len() - rest.trim_start_matches(' ').len()),
        false => None,
    }
}

/// `> > ` — every bar of a nested quote and the spaces between them.
fn quote_end(body: &str) -> Option<usize> {
    let mut at = 0;
    while body[at..].starts_with('>') {
        at += 1;
        at += body[at..].len() - body[at..].trim_start_matches(' ').len();
    }
    (at > 0).then_some(at)
}

/// `- `, `* `, `1. `, `- [ ] ` — what a list item is written with.
fn list_end(body: &str) -> Option<usize> {
    let sign = body.starts_with(['-', '*', '+']);
    let ordered = body.split_whitespace().next().is_some_and(|word| {
        word.ends_with(['.', ')'])
            && word != "."
            && word != ")"
            && word[..word.len() - 1].bytes().all(|byte| byte.is_ascii_digit())
    });
    if !sign && !ordered {
        return None;
    }
    let task = ["- [ ] ", "- [x] ", "* [ ] ", "* [x] ", "+ [ ] ", "+ [x] "]
        .iter()
        .find(|open| body.starts_with(*open))
        .map(|open| open.len());
    task.or_else(|| body.find(' ').map(|space| space + 1))
}

/// What the marker becomes when the reader presses Backspace in front of the content.
///
/// The marker's own characters stay — they are what the reader wrote — and only the spaces that
/// separated them from the text go, so the line reads as one run of text. When that still parses
/// as the same structure (`>a` is a quote, `- [ ]a` is an item) the first character is escaped,
/// which renders as itself and leaves the line a paragraph.
pub(super) fn surface(marker: &str, rest: &str) -> String {
    let text = marker.trim_end();
    let mut escaped = String::from("\\");
    escaped.push_str(text);
    match structured(&format!("{text}{rest}")) {
        true => escaped,
        false => text.to_owned(),
    }
}

/// Whether `text` — one line, without its newline — still carries a marker of its own.
fn structured(text: &str) -> bool {
    map::blocks(&format!("{text}\n"))
        .first()
        .is_some_and(|block| block.list.is_some() || matches!(block.kind, Kind::Item | Kind::Quote))
}

/// The edit that turns a list marker into text, when a Backspace at `at` asks for it.
///
/// Only a list does this. A quote keeps its bar (`>a` is still a quote, so the whole block would
/// jump), and a heading is the document's skeleton: both are changed on purpose instead.
pub(super) fn degrade(shown: &str, at: usize) -> Option<(Range<usize>, String)> {
    let prefix = marker(shown, at)?;
    if at != prefix.end || heading_end(&shown[prefix.clone()]).is_some() {
        return None;
    }
    let text = &shown[prefix.clone()];
    if !is_list(text) {
        return None;
    }
    let line_end =
        shown[prefix.end..].find('\n').map_or(shown.len(), |newline| prefix.end + newline);
    Some((prefix.clone(), surface(text, &shown[prefix.end..line_end])))
}

/// Whether this marker is a list's, rather than a heading's or a quote's.
fn is_list(marker: &str) -> bool {
    marker.starts_with(['-', '*', '+']) || marker.starts_with(|c: char| c.is_ascii_digit())
}

/// What a Backspace at `at` turns back into text, whether that is a list's marker or a link's
/// brackets, or whether it removes a picture whole.
///
/// A picture goes in one piece: its address can be a `data:` blob of thousands of characters, and
/// surfacing that as text would pour the base64 into the reader's page.
///
/// The answer comes from the source alone, never from the projected runs: a block that is being
/// edited is drawn literally, and its runs then carry no address to recognise.
pub(super) fn backspace(source: &str, at: usize) -> Option<(Range<usize>, String)> {
    if let Some(edit) = degrade(source, at) {
        return Some(edit);
    }
    if let Some(picture) = picture_at(source, at) {
        // A picture alone on its line is a block: taking it away should not leave a blank line
        // behind, so the break that ended it goes too - and one of the two around it, or the
        // paragraph gap survives the deletion.
        let line = source[..picture.start].rfind('\n').map_or(0, |at| at + 1);
        let alone = source[line..picture.start].trim().is_empty()
            && source[picture.end..].split('\n').next().is_some_and(|rest| rest.trim().is_empty());
        if !alone {
            return Some((picture, String::new()));
        }
        let after =
            source[picture.end..].find('\n').map_or(picture.end, |gap| picture.end + gap + 1);
        let start = match source[..line].ends_with("\n\n") {
            true => line - 1,
            false => line,
        };
        return Some((start..after, String::new()));
    }
    if at_a_cell_start(source, at) {
        // The bar belongs to the table, not to the cell: taking it away would take a column with
        // it, so nothing happens here - the cell's own text is edited instead.
        return Some((at..at, String::new()));
    }
    let bracket = at.checked_sub(1)?;
    if source.get(bracket..at) == Some("[") && source[at..].contains("](") {
        // The bracket stops being syntax and becomes the character it was written as.
        return Some((bracket..bracket, "\\".to_owned()));
    }
    None
}

/// The whole `![alt](address)` the caret sits inside or just after, if there is one.
fn picture_at(source: &str, at: usize) -> Option<Range<usize>> {
    let mut search = 0;
    while let Some(found) = source[search..].find("![") {
        let start = search + found;
        search = start + 1;
        let close = source[start..].find("](").map(|gap| start + gap)?;
        let end = source[close..].find(')').map(|gap| close + gap + 1)?;
        if (start..end).contains(&at) || at == end {
            return Some(start..end);
        }
    }
    None
}

/// Whether the caret sits on the first character of a table cell.
fn at_a_cell_start(source: &str, at: usize) -> bool {
    let line = source[..at].rfind('\n').map_or(0, |end| end + 1);
    let row = &source[line..];
    if !row.starts_with('|') && !row.trim_start().starts_with('|') {
        return false;
    }
    let before = source[line..at].trim_end();
    before.ends_with('|') && row.matches('|').count() > 1
}
