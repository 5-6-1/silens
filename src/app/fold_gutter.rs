//! The fold controls: an arrow in the gutter, and the click that folds a block away.
//!
//! The arrow gets its own column left of the numbers, so a click on a number still places the
//! caret and a click on the arrow never does. It is drawn as a triangle rather than a glyph:
//! that keeps it sharp at any font size and independent of which fonts the system happens to
//! have. A row is only a candidate when the cheap brace scan says a block closes below it, so a
//! line in the middle of a 150 MB file costs one cached lookup, not a search.

use egui::{Color32, Painter, Pos2, Shape, Stroke, pos2};

use super::doc::Doc;
use super::folds::Folds;
use super::viewer_hit::Canvas;

/// Width of the arrow column, in points.
pub(crate) const WIDTH: f32 = 13.0;

/// The visual line under the pointer when the pointer is over the arrow column.
pub(crate) fn hovered(ui: &egui::Ui, canvas: &Canvas) -> Option<usize> {
    let at = ui.input(|input| input.pointer.hover_pos())?;
    let left = canvas.clip.left();
    if at.x < left || at.x > left + WIDTH || !canvas.clip.contains(at) {
        return None;
    }
    let mut visual = canvas.first;
    // The rows are measured the same way they are drawn, so the arrow and the number beside it
    // can never end up a line apart.
    while visual < canvas.lines {
        let top = canvas.row_y(visual);
        if at.y < top {
            return None;
        }
        if at.y < top + canvas.row_h {
            return Some(visual);
        }
        if top > canvas.clip.bottom() {
            return None;
        }
        visual += 1;
    }
    None
}

/// The row a click in the arrow column would fold or unfold, if there is one there.
///
/// A row that is already folded toggles back open; any other row toggles only when the scan finds
/// a block that closes below it.
pub(crate) fn toggle_target(
    ui: &egui::Ui, canvas: &Canvas, folds: &mut Folds, doc: &Doc, wrap_on: bool,
) -> Option<usize> {
    if wrap_on {
        // A wrapped view has no folds: the arrow column is empty there.
        return None;
    }
    let row = folds.row_at(hovered(ui, canvas)?);
    if folds.is_header(row) || folds.covering(row).is_some() {
        return Some(row);
    }
    folds.block_end(doc, row).map(|_| row)
}

/// Fold or unfold whatever the pointer clicked in the arrow column, if anything.
pub(crate) fn click_toggle(
    ui: &egui::Ui, canvas: &Canvas, settings: &mut super::viewer_settings::ViewSettings<'_>,
    doc: &Doc,
) -> Option<usize> {
    if !ui.input(|input| input.pointer.primary_clicked()) {
        return None;
    }
    let wrap_on = settings.wrap_enabled;
    let folds = &mut **settings.folds.as_mut()?;
    toggle_target(ui, canvas, folds, doc, wrap_on)
}

/// Draw the arrows for the visible rows.
///
/// `hover` is the visual line under the pointer inside the arrow column: only that row shows the
/// arrow for a block it could fold, so the gutter stays quiet while reading.
pub(crate) fn arrows(
    painter: &Painter, canvas: &Canvas, folds: &mut Folds, doc: &Doc, hover: Option<usize>,
    closed: Color32, open: Color32,
) {
    // The folded headers first: those arrows are known without looking at the text.
    for i in 0..folds.len() {
        let fold = folds.at(i);
        let visual = folds.visible(fold.start);
        if visual < canvas.first {
            continue;
        }
        let top = canvas.row_y(visual);
        if top > canvas.clip.bottom() {
            break;
        }
        let centre = pos2(canvas.clip.left() + WIDTH * 0.5, top + canvas.row_h * 0.5);
        // Folded: the arrow points right, the way the hidden text opens.
        let colour = if hover == Some(visual) { open } else { closed };
        arrow(painter, centre, canvas.row_h * 0.24, false, colour);
    }
    // Then the row under the pointer, if it opens a block that can be folded.
    let Some(visual) = hover else {
        return;
    };
    let row = folds.row_at(visual);
    if folds.is_header(row) || folds.block_end(doc, row).is_none() {
        return;
    }
    let top = canvas.row_y(visual);
    let centre = pos2(canvas.clip.left() + WIDTH * 0.5, top + canvas.row_h * 0.5);
    // About to fold: the arrow points down, the way the block would fall shut.
    arrow(painter, centre, canvas.row_h * 0.24, true, open);
}

/// One triangle, `half` points from the centre to its corners.
fn arrow(painter: &Painter, centre: Pos2, half: f32, down: bool, colour: Color32) {
    let half = half.max(2.5);
    let points = if down {
        vec![
            pos2(centre.x - half, centre.y - half * 0.55),
            pos2(centre.x + half, centre.y - half * 0.55),
            pos2(centre.x, centre.y + half * 0.75),
        ]
    } else {
        vec![
            pos2(centre.x - half * 0.5, centre.y - half),
            pos2(centre.x - half * 0.5, centre.y + half),
            pos2(centre.x + half * 0.75, centre.y),
        ]
    };
    painter.add(Shape::convex_polygon(points, colour, Stroke::NONE));
}

/// The marker a folded block leaves at the end of its header row.
pub(crate) fn marker(
    painter: &Painter, at: Pos2, hidden: usize, font: egui::FontId, colour: Color32,
) {
    let text = format!("⋯ {hidden} 行");
    let galley = painter.layout_no_wrap(text, font, colour);
    let height = galley.size().y;
    painter.galley(pos2(at.x, at.y - height * 0.5), galley, colour);
}

/// Keeps the marker off the row's last glyph.
pub(crate) const MARKER_GAP: f32 = 10.0;
