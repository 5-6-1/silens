//! The one hook the neutral text viewer still asks the shell for: running this frame's input.
//!
//! Selection, caret, helix labels, completion anchor, LSP overlays and the snapshot are drawn by
//! modules in `crate::view` directly. Input still starts from the tab's session and the shell's
//! key settings, so it enters through this narrow trait, implemented by the app-side
//! `ViewSettings`.

use egui::Ui;

use crate::doc_model::doc::Doc;

use super::viewer_hit::Canvas;
use super::wrap;

/// What one frame's input pass did.
pub(crate) struct InputOutcome {
    pub(crate) changed: bool,
    pub(crate) scroll: f32,
    pub(crate) menu: Option<crate::Action>,
    pub(crate) long: Option<(usize, usize, usize, f32)>,
}

pub(crate) trait ViewInput {
    /// Run this frame's input before the document is painted.
    fn run_input(
        &mut self, _ui: &Ui, _doc: &mut Doc, _id: usize, _geometry: &Canvas, _follow: bool,
        _metrics: wrap::Metrics,
    ) -> InputOutcome;
}
