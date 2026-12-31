//! Everything drawn after the text rows: LSP marks, indent guides, the snapshot, completion,
//! helix labels, the caret and the IME underline.
//!
//! Kept apart from `viewer` so the one view function stays inside the file line budget; the order
//! here is the paint order, back to front.

use egui::{FontId, Painter, Pos2, Ui};

use super::view_snapshot::{self, Snapshot};
use super::viewer_anchor;
use super::viewer_caret;
use super::viewer_cue_marks as marks;
use super::viewer_hit::Canvas;
use super::viewer_lsp;
use super::viewer_settings::ViewSettings;
use crate::configure::plain::keys::helix_label;
use crate::doc_model::doc::Doc;
use crate::geometry::coords::Visual;

/// Paint the layers over the rows; return what this frame put on screen and the completion anchor.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint(
    ui: &Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, settings: &mut ViewSettings<'_>,
    font: &FontId, first: Visual, last: Visual, long: Option<(usize, usize, usize, f32)>,
) -> (Snapshot, Option<Pos2>) {
    viewer_lsp::draw_overlays(ui, painter, doc, canvas, settings, first, last);
    if settings.editable {
        marks::indent_guides(ui, painter, doc, canvas, font, first, last, settings);
    }
    // What this frame put on the rows, for `--cmd view` to read back: the same mapping and the
    // same ranges the painters above used, so a script can assert the screen instead of the model.
    let snapshot = view_snapshot::capture(ui, doc, canvas, settings, first, last);
    // The completion list hangs under the caret's row: it is about what is not in the document
    // yet, so it floats instead of pushing rows around while it is open.
    let caret_anchor = viewer_anchor::caret_anchor(ui, doc, settings, canvas, font);
    viewer_anchor::paint_completion(ui, settings, caret_anchor, canvas);
    // Labels last, so a jump's badges sit over the text they name.
    if let Some(session) = settings.session.take() {
        helix_label::paint(ui, session, doc, settings, font, canvas, long);
        settings.session = Some(session);
    }
    viewer_caret::caret(ui, painter, doc, settings, long, (canvas, font));
    marks::composition_underline(
        ui,
        painter,
        doc,
        canvas,
        font,
        settings,
        first,
        last,
        settings.palette.accent,
    );
    (snapshot, caret_anchor)
}
