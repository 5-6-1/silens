//! Right-to-left rows in the plain page: the text as drawn, and the mirror for the pointer.
//!
//! egui lays out left to right, so a row of Arabic or Hebrew is reversed here and drawn flush
//! right. Every horizontal measurement that has to agree with that drawing — the click, the
//! caret, the selection band — comes through this file, so the mirror is written once.

use super::doc::Doc;

/// Whether rows may be drawn backwards at all.
///
/// Wrap off: a wrapped right-to-left row is cut into chunks by width, and cutting from the right
/// is its own pass. No grammar: a coloured row is a `LayoutJob` whose sections ride in logical
/// order, so reversing its text would reverse the colouring with it.
pub(crate) fn allowed(wrap: bool, has_grammar: bool) -> bool {
    !wrap && !has_grammar
}

/// The text of one row as it is drawn, or `None` when the row keeps its own order.
///
/// `bound` is how much of the row the caller could read: a row cut at that bound is not the whole
/// row, and reversing a cut is not a reversal.
pub(crate) fn drawn(row: &str, bound: usize) -> Option<String> {
    if row.chars().count() >= bound {
        return None;
    }
    crate::text::bidi::reorder(row)
}

/// The width of everything drawn before a logical slot: the row's tail from that slot, reversed.
fn tail_width(ui: &egui::Ui, row: &str, column: usize, font: &egui::FontId) -> f32 {
    let tail: String = row.chars().skip(column).collect();
    let flipped: String = tail.chars().rev().collect();
    super::viewer_metrics::width(ui, &flipped, font)
}

/// x of a logical caret slot in a reversed row, measured from the row's right edge.
pub(crate) fn caret_x(
    ui: &egui::Ui, doc: &Doc, line: usize, column: usize, font: &egui::FontId, right: f32,
    bound: usize,
) -> Option<f32> {
    let row = doc.line_prefix(line, bound);
    if row.chars().count() >= bound {
        // Longer than what the painter reverses, so it is drawn left to right: no answer here.
        return None;
    }
    crate::text::bidi::reorder(&row)?;
    Some(right - tail_width(ui, &row, column, font))
}

/// The band of a reversed row between two logical columns, as `(left, right)` screen x.
pub(crate) fn band(
    ui: &egui::Ui, row: &str, (lo, hi): (usize, usize), font: &egui::FontId, right: f32,
) -> (f32, f32) {
    // The glyphs before a slot are the row's tail from it, reversed; a later column has a shorter
    // tail, so its edge sits further right.
    let left = right - tail_width(ui, row, lo, font);
    let end = right - tail_width(ui, row, hi, font);
    if end >= left { (left, end) } else { (end, left) }
}

/// The logical slot a visual slot means in a reversed row of `chars` characters.
///
/// The first glyph drawn is the last character, so visual slot 0 (before everything) is logical
/// slot `chars` (after everything), and the two ends swap.
pub(crate) fn mirror(chars: usize, visual: usize) -> usize {
    chars.saturating_sub(visual.min(chars))
}

/// Where a pointer at `x` lands, as a logical column: the mirror of the visual hit.
pub(crate) fn column_at(
    ui: &egui::Ui, reversed: &str, font: &egui::FontId, right: f32, x: f32,
) -> usize {
    let visual = super::viewer_metrics::column_at(ui, reversed, font, right - x);
    mirror(reversed.chars().count(), visual)
}

#[cfg(test)]
#[path = "viewer_rtl_tests.rs"]
mod tests;
