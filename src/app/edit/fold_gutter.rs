//! The fold controls: an arrow in the gutter, and the click that folds a block away.
//!
//! The arrow has no column of its own. When the pointer is over the gutter, the row underneath
//! swaps its number for a triangle for that frame — so the text never shifts, nothing marks the
//! file while it is being read, and the number a click would need is still where the eye expects
//! it. A folded header keeps its triangle, because a fold that cannot be seen cannot be opened.
//!
//! The triangle is drawn rather than typed: that keeps it sharp at any font size and independent
//! of which fonts the machine happens to have. A row is only a candidate when its text ends in an
//! opening brace, so a window of rows costs one line read each, not a search.

use egui::{Color32, Painter, Pos2, Shape, Stroke, pos2};

use super::doc::Doc;
use super::folds::Folds;
use super::viewer_hit::Canvas;
use crate::i18n::{self, Val};

/// The visual line under the pointer when the pointer is over the gutter.
pub(crate) fn hovered(ui: &egui::Ui, canvas: &Canvas) -> Option<super::coords::Visual> {
    let at = ui.input(|input| input.pointer.hover_pos())?;
    let left = canvas.clip.left();
    // The whole gutter, not a hair-thin strip: a target has to be reachable.
    if at.x < left || at.x > canvas.gutter || !canvas.clip.contains(at) {
        return None;
    }
    let mut visual = canvas.first;
    // The rows are measured the same way they are drawn, so the arrow and the number beside it
    // can never end up a line apart.
    while visual.get() < canvas.lines {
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
        visual = visual + 1;
    }
    None
}

/// The row a click in the arrow column would fold or unfold, if there is one there.
///
/// A row that is already folded toggles back open; any other row toggles only when the scan finds
/// a block that closes below it.
pub(crate) fn toggle_target(
    ui: &egui::Ui, canvas: &Canvas, folds: &mut Folds, doc: &Doc,
    wrap: Option<&super::wrap_map::WrapMap>,
) -> Option<usize> {
    let visual = hovered(ui, canvas)?;
    // The pointer counts visual lines, the folds count rows: the mapping is the only place that
    // knows how they line up, and with wrap on it is one row to several lines.
    let row = {
        let mapping = super::mapping::Mapping::new(wrap, Some(&*folds));
        mapping.row(visual)
    };
    folds.can_toggle(doc, row.get()).then_some(row.get())
}

/// Fold or unfold whatever the pointer clicked in the arrow column, if anything.
pub(crate) fn click_toggle(
    ui: &egui::Ui, canvas: &Canvas, settings: &mut super::viewer_settings::ViewSettings<'_>,
    doc: &Doc,
) -> Option<usize> {
    let wrap = if settings.wrap_enabled { settings.wrap_cache.as_ref() } else { None };
    let folds = &mut **settings.folds.as_mut()?;
    let target = toggle_target(ui, canvas, folds, doc, wrap);
    if target.is_some() {
        // The gutter is a control here, not text: the pointer says so before the click does.
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if !ui.input(|input| input.pointer.primary_clicked()) {
        return None;
    }
    target
}

/// Draw the arrows for the visible rows.
///
/// A folded header keeps its arrow; the row under the pointer shows one when it opens a block, in
/// the number's place. Nothing else is drawn: the gutter stays a gutter until it is touched.
pub(crate) struct Arrows<'a> {
    pub painter: &'a Painter,
    pub canvas: &'a Canvas,
    pub folds: &'a Folds,
    pub doc: &'a Doc,
    /// The visual line under the pointer in the gutter, if any.
    pub hover: Option<super::coords::Visual>,
    /// Whether that line opens a block the reader can fold.
    pub hover_folds: bool,
    /// The wrap index, when the tab is wrapped: the folds are counted in rows, the screen in lines.
    pub wrap: Option<&'a super::wrap_map::WrapMap>,
    pub closed: Color32,
    pub open: Color32,
}

pub(crate) fn arrows(arrows: Arrows<'_>) {
    let Arrows { painter, canvas, folds, doc, hover, hover_folds, wrap, closed, open } = arrows;
    let mapping = super::mapping::Mapping::new(wrap, Some(folds));
    // The folded headers first: a fold must stay visible, or it cannot be found again.
    for i in 0..folds.len() {
        let fold = folds.at(i);
        let visual = mapping.visual_of_doc(
            doc,
            super::coords::Row::of(fold.start),
            super::coords::Column::ZERO,
        );
        if visual < canvas.first {
            continue;
        }
        let top = canvas.row_y(visual);
        if top > canvas.clip.bottom() {
            break;
        }
        let centre = number_slot(canvas, top);
        // Folded: the arrow points right, the way the hidden text opens.
        let colour = if hover == Some(visual) { open } else { closed };
        arrow(painter, centre, canvas.row_h * 0.24, false, colour);
    }
    // Then the row under the pointer, when it opens a block: the arrow points down, the way the
    // block would fall shut.
    let Some(visual) = hover else {
        return;
    };
    if !hover_folds {
        return;
    }
    arrow(painter, number_slot(canvas, canvas.row_y(visual)), canvas.row_h * 0.24, true, open);
}

/// Where the row number would be: one digit in from the number's right edge.
fn number_slot(canvas: &Canvas, top: f32) -> Pos2 {
    pos2(canvas.gutter - 6.0 - canvas.font_size * 0.31, top + canvas.row_h * 0.5)
}

/// Whether this row paints an arrow instead of its number.
pub(crate) fn takes_the_number(
    folds: Option<&Folds>, hover: Option<usize>, visual: usize, row: usize,
) -> bool {
    hover == Some(visual) || folds.is_some_and(|folds| folds.is_header(row))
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
    let text = i18n::tf("fold-marker", &[("hidden", Val::Num(hidden as f64))]);
    let galley = painter.layout_no_wrap(text, font, colour);
    let height = galley.size().y;
    painter.galley(pos2(at.x, at.y - height * 0.5), galley, colour);
}

/// Keeps the marker off the row's last glyph.
pub(crate) const MARKER_GAP: f32 = 10.0;
