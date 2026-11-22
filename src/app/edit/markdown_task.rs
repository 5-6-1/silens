//! The task boxes: a click on `☐` or `☑` flips the box in the source.
//!
//! The page draws a box in a list item's bullet, and the box is a picture of the two characters
//! `[ ]` or `[x]` inside the item's source line. Toggling is therefore a one-character edit on that
//! line — nothing else about the block changes, which is why the page can stay still.

use crate::app::doc::Doc;

/// Flip the box of the task item that starts at `at` (a source byte on the item's line).
///
/// Returns whether anything changed. The edit is one undo step, like every other command.
pub(crate) fn toggle(doc: &mut Doc, at: usize) -> bool {
    // A caret at the very end sits past the last break; the line it is "on" is the one before it.
    let at = at.min(doc.len().saturating_sub(1));
    let row = doc.line_col(at).0;
    let start = doc.row_start(row);
    let line = doc.line_text(row);
    let Some((open, close)) = box_in(&line) else {
        return false;
    };
    let filled = &line[open + 1..close];
    let next = if filled.trim().eq_ignore_ascii_case("x") { " " } else { "x" };
    let from = start + open + 1;
    doc.session(true);
    doc.replace_range(from, from + filled.len(), next);
    doc.session(false);
    true
}

#[cfg(test)]
#[path = "markdown_task_tests.rs"]
mod tests;

/// The byte range of `[...]` on a task line, brackets included.
///
/// The box has to be the one a list item carries, so the line must open with a bullet or an ordered
/// marker before the bracket: `- [ ]`, `* [x]`, `+ [ ]`, `1. [ ]`.
fn box_in(line: &str) -> Option<(usize, usize)> {
    let body = line.trim_start();
    let marker = body
        .strip_prefix("- ")
        .or_else(|| body.strip_prefix("* "))
        .or_else(|| body.strip_prefix("+ "))
        .or_else(|| {
            let digits = body.bytes().take_while(u8::is_ascii_digit).count();
            (digits > 0).then(|| body[digits..].strip_prefix(". ")).flatten()
        })?;
    let indent = line.len() - body.len() + (body.len() - marker.len());
    let rest = &line[indent..];
    let open = rest.find('[')?;
    let close = rest[open..].find(']')? + open;
    // `[ ]`, `[x]`, `[X]` — anything else is not a box, and a long bracket would be text.
    (close == open + 2).then_some((indent + open, indent + close))
}
