//! hx's page motions: `C-b` and `C-f` move a page, `C-u` and `C-d` half of one.
//!
//! hx scrolls the view and only pulls the cursor into it when the cursor fell outside
//! (`scroll` in `helix-term/src/commands.rs`); this editor always keeps the cursor in view, so a
//! page here moves the cursor by the rows a page shows instead. hx counts visual rows while this
//! counts document rows, which only differs on a wrapped line.

use super::doc::Doc;

/// Rows one of the four chords moves: a page, or half of it, never zero.
fn distance(page: usize, half: bool) -> usize {
    let page = page.max(1);
    if half { (page / 2).max(1) } else { page }
}

/// The caret's byte index `rows` rows away, keeping its column.
fn target(doc: &Doc, rows: usize, down: bool) -> usize {
    let (line, column) = doc.line_col(doc.caret());
    let line = if down { line.saturating_add(rows) } else { line.saturating_sub(rows) };
    doc.index_of(line, column)
}

/// Whether the four page chords are hx's, whatever they end up doing.
///
/// Read before the frame acts: `C-f` on the last page moves nowhere, and it still must not fall
/// through to the classic table, where `C-f` is find.
pub(crate) fn owns(key: egui::Key) -> bool {
    matches!(key, egui::Key::B | egui::Key::F | egui::Key::U | egui::Key::D)
}

/// Whether the chord this frame carries moves the caret, and by how far.
///
/// `page` is the number of rows the view shows; `C-b`/`C-f` take all of them, `C-u`/`C-d` half.
pub(crate) fn keys(ui: &egui::Ui, doc: &mut Doc, page: usize) -> bool {
    let chord = ui.input(|input| {
        input.events.iter().find_map(|event| match event {
            egui::Event::Key { key, pressed: true, modifiers, .. } if modifiers.ctrl => match key {
                egui::Key::B => Some((false, false)),
                egui::Key::F => Some((false, true)),
                egui::Key::U => Some((true, false)),
                egui::Key::D => Some((true, true)),
                _ => None,
            },
            _ => None,
        })
    });
    let Some((half, down)) = chord else {
        return false;
    };
    let to = target(doc, distance(page, half), down);
    if to == doc.caret() {
        return false;
    }
    doc.move_caret(to, false);
    true
}

#[cfg(test)]
#[path = "helix_page_tests.rs"]
mod tests;
