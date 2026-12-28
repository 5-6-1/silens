//! Keeping a whole-document formatting reply inside the lines selected by the reader.
//!
//! Some servers, including rust-analyzer, publish only `documentFormattingProvider`. Their
//! whole-document answer is a list of independent edits, so a selection can still be
//! formatted without touching anything outside the lines it covers.

use super::edit::byte_edits;
use serde_json::Value;

/// Expand a non-empty byte selection to every whole line it touches, including the final
/// line ending. A selection already ending just after a newline does not claim the next line.
pub(crate) fn touched_lines(text: &str, selection: (usize, usize)) -> (usize, usize) {
    let (from, to) = (selection.0.min(text.len()), selection.1.min(text.len()));
    if from >= to {
        return (from, to);
    }
    let start = text[..from].rfind('\n').map_or(0, |at| at + 1);
    let end = if text.as_bytes().get(to - 1) == Some(&b'\n') {
        to
    } else {
        text[to..].find('\n').map_or(text.len(), |at| to + at + 1)
    };
    (start, end)
}

/// Drop whole-document edits that would change bytes outside the touched lines. A zero-length
/// insertion at the closing boundary belongs to the following line and is left out.
pub(crate) fn restrict_edits(
    text: &str, edits: &[Value], selection: (usize, usize),
) -> Result<Vec<Value>, String> {
    let (start, end) = touched_lines(text, selection);
    if start >= end {
        return Ok(Vec::new());
    }
    let spans = byte_edits(text, edits)?;
    Ok(edits
        .iter()
        .zip(spans)
        .filter_map(|(edit, (from, to, _))| {
            let insertion_at_end = from == to && from == end;
            (from >= start && to <= end && !insertion_at_end).then(|| edit.clone())
        })
        .collect())
}

#[cfg(test)]
#[path = "formatting_tests.rs"]
mod tests;
