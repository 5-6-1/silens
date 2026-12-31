//! Shell-side assembly and helix cues for the neutral `ViewSettings`.
//!
//! The tab's view storage (`TabView`) and the active helix selection live in the shell; the
//! neutral settings type and the drawing code that consumes it live in `crate::view`.

use crate::geometry::coords::Visual;
use crate::view::mapping::Mapping;
use crate::view::view_hooks::{InputOutcome, ViewHooks};
use crate::view::view_snapshot::Snapshot;
use crate::view::viewer_cues::CueSettings;
use crate::view::viewer_hit::Canvas;
use crate::view::viewer_settings::{ViewInputs, ViewSettings};
use crate::view::wrap;
use crate::view::wrap_map::WrapMap;
use egui::{FontId, Painter, Pos2, Ui};

impl<'a> ViewSettings<'a> {
    /// Build one frame's view settings from the tab's view and the shell's copied inputs.
    pub(crate) fn assemble(
        view: &'a mut crate::TabView,
        session: Option<&'a mut crate::configure::plain::session::PlainSession>,
        input: ViewInputs<'a>,
    ) -> Self {
        ViewSettings {
            font_size: input.font_size,
            font: input.font,
            palette: crate::theme::active(),
            offset: view.edit_offset,
            x_offset: view.x_offset,
            look: &mut view.scroll_look,
            editable: input.editable,
            // Read-only refuses the change, not the cursor: the reader still has to see where
            // they are before deciding what to do about it.
            caret: input.editable || input.read_only,
            gutter: true,
            highlight: input.highlight,
            matches: input.matches,
            current_match: input.current_match,
            rows: &mut view.rows,
            block_enter: input.block_enter,
            indent: input.indent,
            // No row cap any more: the index is measured a budget at a time, so even a 500 MB
            // file becomes wrap-ready after a few seconds of frames.
            wrap_enabled: input.wrap_on,
            wrap_cache: &mut view.wrap_cache,
            wrap_width: &mut view.wrap_width,
            wrap_pin: Some(&mut view.wrap_pin),
            // A worker fills the index for a mapping; the frame then never blocks on it.
            wrap_measured_elsewhere: view.wrap_tail.is_some(),
            folds: Some(&mut view.folds),
            syntax: Some(&mut view.syntax),
            followed: &mut view.followed_caret,
            woken: Some(&view.caret_woken),
            row_width: Some(&mut view.row_width),
            // Rainbow brackets are built as the view walks down the file, so the index starts
            // empty and knows how many rows it is for on its first frame.
            brackets: Some(view.brackets.get_or_insert_default()),
            // Only a tab the reader can type into offers a list; a mapping has no editor and a
            // read-only page has nothing to complete into.
            complete: (input.editable && !input.lsp_completion).then_some(&mut view.complete),
            symbols: input.symbols,
            keywords: input.keywords,
            diagnostics: input.diagnostics,
            inlays: input.inlays,
            session,
        }
    }
}

impl CueSettings for ViewSettings<'_> {
    fn caret(&self) -> bool {
        self.caret
    }

    fn caret_at(&self, doc: &crate::doc_model::doc::Doc) -> usize {
        super::helix_state::frame_caret(self.session.as_deref(), doc)
    }

    fn mapping(&self) -> Mapping<'_> {
        ViewSettings::mapping(self)
    }

    fn wrap(&self) -> Option<&WrapMap> {
        ViewSettings::wrap(self)
    }
}

impl ViewHooks for ViewSettings<'_> {
    fn run_input(
        &mut self, ui: &Ui, doc: &mut crate::doc_model::doc::Doc, id: usize, geometry: &Canvas,
        follow: bool, metrics: wrap::Metrics,
    ) -> InputOutcome {
        let outcome = super::viewer_input_frame::run(ui, doc, id, self, geometry, follow, metrics);
        InputOutcome {
            changed: outcome.applied.changed,
            scroll: outcome.applied.scroll,
            menu: outcome.applied.menu,
            long: outcome.long,
        }
    }

    fn take_centre(&mut self, _ctx: &egui::Context) -> bool {
        let Some(session) = self.session.as_deref_mut() else {
            return false;
        };
        super::helix_centre::take(session)
    }

    fn take_scroll_rows(&mut self, row_h: f32) -> f32 {
        let Some(session) = self.session.as_deref_mut() else {
            return 0.0;
        };
        crate::configure::viewer_scroll::take(session, row_h)
    }

    fn hscroll(
        &mut self, ui: &Ui, doc: &crate::doc_model::doc::Doc, caret: usize, canvas: &Canvas,
        max_x: f32,
    ) -> f32 {
        super::viewer_caret::hscroll(ui, doc, self, caret, canvas, max_x)
    }

    fn draw_selection(
        &self, ui: &Ui, painter: &Painter, doc: &crate::doc_model::doc::Doc, canvas: &Canvas,
        font: &FontId, first: Visual, last: Visual,
    ) {
        super::viewer_selection::draw(ui, painter, doc, canvas, self, font, first, last);
    }

    fn draw_overlays(
        &self, ui: &Ui, painter: &Painter, doc: &crate::doc_model::doc::Doc, canvas: &Canvas,
        first: Visual, last: Visual,
    ) {
        super::viewer_lsp::draw_overlays(ui, painter, doc, canvas, self, first, last);
    }

    fn capture_snapshot(
        &self, ui: &Ui, doc: &crate::doc_model::doc::Doc, canvas: &Canvas, first: Visual,
        last: Visual,
    ) -> Snapshot {
        super::view_snapshot::capture(ui, doc, canvas, self, first, last)
    }

    fn caret_anchor(
        &self, ui: &Ui, doc: &crate::doc_model::doc::Doc, canvas: &Canvas, font: &FontId,
    ) -> Option<Pos2> {
        super::viewer_anchor::caret_anchor(ui, doc, self, canvas, font)
    }

    fn paint_completion(&self, ui: &Ui, anchor: Option<Pos2>, canvas: &Canvas) {
        super::viewer_anchor::paint_completion(ui, self, anchor, canvas);
    }

    fn paint_helix_label(
        &mut self, ui: &Ui, _painter: &Painter, doc: &crate::doc_model::doc::Doc, font: &FontId,
        canvas: &Canvas, long: Option<(usize, usize, usize, f32)>,
    ) {
        let Some(session) = self.session.take() else {
            return;
        };
        super::helix_label::paint(ui, session, doc, self, font, canvas, long);
        self.session = Some(session);
    }

    fn paint_caret(
        &self, ui: &Ui, painter: &Painter, doc: &crate::doc_model::doc::Doc,
        long: Option<(usize, usize, usize, f32)>, canvas: &Canvas, font: &FontId,
    ) {
        super::viewer_caret::caret(ui, painter, doc, self, long, (canvas, font));
    }
}

#[cfg(test)]
#[path = "../viewer_input/viewer_settings_tests.rs"]
mod viewer_settings_tests;
