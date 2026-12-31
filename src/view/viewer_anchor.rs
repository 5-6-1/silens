//! The on-screen cell that floating language windows attach to.
//!
//! It reads the same displayed caret and row geometry as the row painter and the caret itself,
//! so a popup cannot drift away when the text scrolls, wraps or moves horizontally.

use egui::{Pos2, Ui};

use super::viewer_cues::CueSettings;
use super::viewer_hit::Canvas;
use super::viewer_settings::ViewSettings;
use crate::doc_model::doc::Doc;
use crate::geometry::coords::{Column, Row};

/// Bottom-left point of the caret's cell, or `None` when this frame draws no caret.
pub(crate) fn caret_anchor(
    ui: &Ui, doc: &Doc, settings: &ViewSettings<'_>, canvas: &Canvas, font: &egui::FontId,
) -> Option<Pos2> {
    if !settings.caret {
        return None;
    }
    let caret = settings.caret_at(ui.ctx(), doc);
    let (line, column) = doc.line_col(caret);
    let visual = settings.mapping().visual_of_doc(doc, Row::of(line), Column::of(column));
    let top = canvas.row_y(visual);
    let x = super::viewer_cues::caret_x(
        ui,
        doc,
        caret,
        settings,
        canvas.long,
        super::viewer_cues::Origin { gutter: canvas.gutter, x_offset: canvas.x_offset },
        font,
    );
    Some(super::complete_view::anchor(x, top, canvas.row_h))
}

/// Draw the built-in completion list at the anchored caret, if it is open.
pub(crate) fn paint_completion(
    ui: &Ui, settings: &ViewSettings<'_>, anchor: Option<Pos2>, canvas: &Canvas,
) {
    super::complete_view::paint_at_caret(
        ui,
        settings.complete.as_deref(),
        anchor,
        canvas.clip,
        canvas.row_h,
    );
}
