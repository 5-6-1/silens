//! Shell hooks used by the neutral text viewer.
//!
//! The viewer owns scroll, wrap, row painting and hit geometry. Actions that still belong to the
//! shell (input dispatch, helix decorations, completion overlay and LSP overlays) enter through
//! this trait, implemented by the app-side `ViewSettings`; tests and non-shell callers get the
//! conservative default behaviour.

use egui::{FontId, Painter, Pos2, Ui};

use crate::doc_model::doc::Doc;
use crate::geometry::coords::Visual;

use super::view_snapshot::Snapshot;
use super::viewer_hit::Canvas;
use super::wrap;

/// What one frame's input pass did.
pub(crate) struct InputOutcome {
    pub(crate) changed: bool,
    pub(crate) scroll: f32,
    pub(crate) menu: Option<crate::Action>,
    pub(crate) long: Option<(usize, usize, usize, f32)>,
}

pub(crate) trait ViewHooks {
    /// Run this frame's input before the document is painted.
    fn run_input(
        &mut self, _ui: &Ui, _doc: &mut Doc, _id: usize, _geometry: &Canvas, _follow: bool,
        _metrics: wrap::Metrics,
    ) -> InputOutcome {
        InputOutcome { changed: false, scroll: 0.0, menu: None, long: None }
    }

    /// A pending request to centre the caret (helix search navigation).
    fn take_centre(&mut self, _ctx: &egui::Context) -> bool {
        false
    }

    /// Rows a key asked to scroll this frame, converted to points.
    fn take_scroll_rows(&mut self, _row_h: f32) -> f32 {
        0.0
    }

    /// Horizontal scroll that brings the caret's cell into the window.
    fn hscroll(
        &mut self, _ui: &Ui, _doc: &Doc, _caret: usize, canvas: &Canvas, _max_x: f32,
    ) -> f32 {
        canvas.x_offset
    }

    /// Draw selection ranges behind the text.
    #[allow(clippy::too_many_arguments)]
    fn draw_selection(
        &self, _ui: &Ui, _painter: &Painter, _doc: &Doc, _canvas: &Canvas, _font: &FontId,
        _first: Visual, _last: Visual,
    ) {
    }

    /// Draw diagnostics and inlay hints over the rows.
    fn draw_overlays(
        &self, _ui: &Ui, _painter: &Painter, _doc: &Doc, _canvas: &Canvas, _first: Visual,
        _last: Visual,
    ) {
    }

    /// Record the painted window for `--cmd view`.
    fn capture_snapshot(
        &self, _ui: &Ui, _doc: &Doc, _canvas: &Canvas, _first: Visual, _last: Visual,
    ) -> Snapshot {
        Snapshot::default()
    }

    /// Bottom-left point of the caret cell for floating lists.
    fn caret_anchor(&self, _ui: &Ui, _doc: &Doc, _canvas: &Canvas, _font: &FontId) -> Option<Pos2> {
        None
    }

    /// Draw the built-in completion list at its anchor.
    fn paint_completion(&self, _ui: &Ui, _anchor: Option<Pos2>, _canvas: &Canvas) {}

    /// Draw helix jump labels.
    fn paint_helix_label(
        &mut self, _ui: &Ui, _painter: &Painter, _doc: &Doc, _font: &FontId, _canvas: &Canvas,
        _long: Option<(usize, usize, usize, f32)>,
    ) {
    }

    /// Draw the caret and helix selections.
    fn paint_caret(
        &self, _ui: &Ui, _painter: &Painter, _doc: &Doc, _long: Option<(usize, usize, usize, f32)>,
        _canvas: &Canvas, _font: &FontId,
    ) {
    }
}
