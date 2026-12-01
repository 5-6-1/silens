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
    // At the very start of a line that carries a marker, a Backspace would join the two lines and
    // eat the marker with them: structure survives, so nothing happens.
    let line = source[..at].rfind('\n').map_or(0, |break_at| break_at + 1);
    if at == line && marker(source, at).is_some() {
        return Some((at..at, String::new()));
    }
    if let Some(break_at) = written_break(source, at) {
        // The line above ended with a written break: taking the break away is what a reader means,
        // and it takes the backslash (or the two spaces, or the `<br>`) with it instead of leaving
        // it behind at the end of the joined line.
        return Some((break_at..at, String::new()));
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

/// Where the written break that ended the line above starts, if the line above ended with one.
///
/// A backslash, two spaces, or a `<br>` are all the same break to a reader, so a Backspace at the
/// start of the line they opened takes the break away rather than joining the two lines around it.
fn written_break(source: &str, at: usize) -> Option<usize> {
    let line_end = at.checked_sub(1)?;
    if source.get(line_end..at)? != "\n" {
        return None;
    }
    if line_end >= 1 && source.get(line_end - 1..line_end)? == "\\" {
        return Some(line_end - 1);
    }
    let line = source[..line_end].rfind('\n').map_or(0, |break_at| break_at + 1);
    let text = &source[line..line_end];
    let trimmed = text.trim_end();
    if text.len() >= trimmed.len() + 2 {
        return Some(line + trimmed.len());
    }
    for tag in ["<br/>", "<br>"] {
        if let Some(head) = trimmed.strip_suffix(tag) {
            return Some(line + head.len());
        }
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

/// The first character of the next cell, when the caret sits in a table row.
///
/// A row is a line that starts with a bar and holds at least two of them; the caret moves to the
/// character after the next bar. On the row's last cell it moves to the next row's first cell,
/// because that is where a reader typing a table expects the caret to be.
pub(super) fn cell_after(source: &str, at: usize) -> Option<usize> {
    let (line, row) = row_at(source, at)?;
    if let Some(offset) = next_cell(row, at - line)? {
        return Some(line + offset);
    }
    // The row is done: the caret goes to the first cell of the next row that holds one.
    let mut next = line + row.len() + 1;
    while next < source.len() {
        let (line, row) = row_at(source, next)?;
        if !is_separator(row) {
            return Some(line + next_cell(row, 0)?.unwrap_or(0));
        }
        next = line + row.len() + 1;
    }
    None
}

/// The first character of the cell before the caret's own, inside a table row.
pub(super) fn cell_before(source: &str, at: usize) -> Option<usize> {
    let (line, row) = row_at(source, at)?;
    let here = (at - line).min(row.len());
    let bars: Vec<usize> = row.match_indices('|').map(|(index, _)| index).collect();
    let opening = *bars.iter().rev().find(|index| **index < here)?;
    if opening == 0 {
        return None;
    }
    let previous = *bars.iter().rev().find(|index| **index < opening)?;
    let cell = &row[previous + 1..opening];
    let lead = cell.len() - cell.trim_start().len();
    Some(line + previous + 1 + lead)
}

/// Whether a table row is the `| --- | --- |` line that only sets the columns.
fn is_separator(row: &str) -> bool {
    row.chars().any(|glyph| glyph == '-')
        && row.chars().all(|glyph| matches!(glyph, '|' | '-' | ':' | ' ' | '\t'))
}

/// The line the caret is on, if that line is a table row: its start byte and its text.
fn row_at(source: &str, at: usize) -> Option<(usize, &str)> {
    // A caret asked for mid-character still has to answer: fall back to that character's start.
    let mut at = at.min(source.len());
    while at > 0 && !source.is_char_boundary(at) {
        at -= 1;
    }
    let line = source[..at].rfind('\n').map_or(0, |end| end + 1);
    let row = source[line..].split('\n').next().unwrap_or("");
    let trimmed = row.trim_start();
    (trimmed.starts_with('|') && row.matches('|').count() > 1).then_some((line, row))
}

/// The offset of the next cell's first character inside one row, or `None` on its last cell.
fn next_cell(row: &str, from: usize) -> Option<Option<usize>> {
    let from = from.min(row.len());
    let bar = row[from..].find('|')? + from;
    let after = &row[bar + 1..];
    let cell = after.split('|').next().unwrap_or("");
    if cell.is_empty() && !after.contains('|') {
        return Some(None);
    }
    let lead = cell.len() - cell.trim_start().len();
    Some(Some(bar + 1 + lead))
}

/// The whole lines a selection of table rows covers, so deleting it takes the rows away.
///
/// A reader who selects a row means the row, not the characters in it: the span grows to its
/// lines and keeps the break, or the table would be left with an empty row.
pub(super) fn whole_row(source: &str, selected: &Range<usize>) -> Option<Range<usize>> {
    if selected.is_empty() || selected.end > source.len() {
        return None;
    }
    let start = source[..selected.start].rfind('\n').map_or(0, |end| end + 1);
    let end = source[selected.end..].find('\n').map_or(source.len(), |gap| selected.end + gap + 1);
    let rows = &source[start..end];
    let lines: Vec<&str> = rows.lines().collect();
    if lines.is_empty() || !lines.iter().all(|line| row_at(line, 0).is_some()) {
        return None;
    }
    // Only what is left outside the selection may be whitespace: half a row is a text edit.
    let before = &source[start..selected.start];
    let after = source[selected.end..end].trim_end_matches('\n');
    if !before.trim().is_empty() || !after.trim().is_empty() {
        return None;
    }
    Some(start..end)
}

/// Whether the caret sits in a table row, even at the last cell of the last row.
pub(super) fn in_a_row(source: &str, at: usize) -> bool {
    row_at(source, at).is_some()
}

/// An item whose content is gone shows its marker as text: the line is still in the file, and a
/// bullet alone would say the file holds an item that it no longer does.
pub(super) fn surface_item(block: &mut super::map::Block, source: &str) {
    let Some(marker) = marker(source, block.source.start) else {
        return;
    };
    // No escape check here: it would parse the text again, and an empty item would parse to
    // itself forever. A marker alone is not structure, so nothing needs escaping.
    let text = source[marker.clone()].trim_end().replacen(' ', "", 1);
    block.kind = super::map::Kind::Paragraph;
    // The box goes with the item it belonged to: `- [ ]` with nothing after it is a line of text
    // again, and a box drawn beside the `-[ ]` it was written from would say the line is both.
    block.task = None;
    block.runs.push(super::map::Run {
        text,
        source: marker,
        style: crate::configure::markdown::map::Style::Plain,
        url: None,
        picture: None,
    });
}
