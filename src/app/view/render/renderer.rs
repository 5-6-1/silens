//! The renderer path: give the configuration a view and drain its commands.
//!
//! It lives beside the dispatch rather than in it: `render_body` is the one place that splits the
//! `App` borrows by hand, and keeping it apart from the configuration bookkeeping leaves both files
//! inside the line budget.

use crate::*;

impl App {
    pub(crate) fn render_body(&mut self, ui: &mut egui::Ui) {
        // A page drawn from the file on disk would show the reader yesterday's text. The buffer is
        // the truth, so hand the renderer what it holds — one source, not a copy of it.
        let source = self.tabs.get(self.active).and_then(|_| {
            self.state
                .get(self.active)
                .and_then(|state| state.edit.editor.as_ref())
                .map(|doc| doc.text().into_owned())
        });
        // The caret the reader sees is the editor's, not a second one a page keeps: read it here,
        // before the borrows are split, and hand it to whatever draws this tab.
        let (caret, selection) = self
            .state
            .get(self.active)
            .and_then(|state| state.edit.editor.as_ref())
            .map_or((0, None), |doc| (doc.caret(), doc.selection()));
        let index = self.active;
        let config = self.resolved_config();
        let width = ui.available_width();
        let params = self.config_values.get(config).cloned().unwrap_or_default();
        let palette = theme::active();

        if self.render.is_none() {
            let Some(doc) = self.tabs.get(index) else {
                return;
            };
            self.render = CONFIGURES[config].render(doc);
        }

        let (offset, pending) = self
            .state
            .get(index)
            .map_or((0.0, false), |state| (state.view.render_offset, state.view.render_pending));
        if let Some(state) = self.state.get_mut(index) {
            state.view.render_pending = false;
        }

        // The renderer, the document, and the cache live in different fields, so the
        // borrows are split by hand instead of fighting the borrow checker.
        // Read what `&self` can give before the borrow split.
        let body_font = self.body_font();
        let find_advance = self.find_advance;
        // The grammar the reader's settings give this file, so the source column beside a page
        // wears the same colours the plain body would.
        let grammar = self.active_highlight_suffix();
        // What the find card is looking for, so a renderer with its own layout can mark it. A card
        // that has been closed keeps its query for the next time it opens; an empty one is the
        // honest answer once it is gone.
        let query = match self.find.open {
            true => self.find.query.clone(),
            false => String::new(),
        };
        // The one boolean a renderer may use to decide whether a keystroke changes the
        // document: the shell's mode, and whether the configuration is an editing one.
        let editable = matches!(self.mode, Mode::Edit) && self.active_aspect().edits();
        // The page's own answer, read from the same table every other knob of it comes from: a
        // document and a grid each remember whether they mirror their bytes.
        let compare = self.active_value("compare").is_some_and(|value| value >= 0.5);
        let App { tabs, state, render, cache, .. } = self;
        let (Some(doc), Some(renderer)) = (tabs.get_mut(index), render.as_mut()) else {
            return;
        };
        let mut commands = Vec::new();
        let scroll;
        // The live buffer and the companion column's caches live on the same tab as the offsets,
        // borrowed as two fields so one `get_mut` can hand out both.
        // A read-only tab (JSON, a table, a drawing) keeps its text in the document, not in an
        // editor. The source column still has to show those bytes, so a thin buffer is made for
        // the frame; a big one is left alone rather than cloned on every paint.
        const LOAN_LIMIT: usize = 4 << 20;
        let mut loaned: Option<crate::app::edit::doc::Doc> = None;
        let (editor, side) = match state.get_mut(index) {
            Some(state) => {
                // The companion column only exists while the reader asked for it: one `Pane` per
                // tab, made on first use so a tab that never opens it pays nothing.
                if compare {
                    state.view.side.get_or_insert_with(Default::default);
                }
                let crate::app::edit::tab_state::TabState { edit, view, .. } = state;
                (edit.editor.as_mut(), view.side.as_deref_mut())
            }
            None => (None, None),
        };
        if compare
            && editor.is_none()
            && let Data::Text(text) = doc.data()
            && text.text.len() <= LOAN_LIMIT
        {
            loaned = Some(crate::app::edit::doc::Doc::new(text.text.clone()));
        }
        let editor = editor.or(loaned.as_mut());
        let (reached_end, edited) = {
            let mut view = configure::View {
                editor,
                side,
                source: source.as_deref(),
                font: body_font,
                find_advance,
                grammar,
                doc,
                width,
                scroll_offset: offset,
                scroll_pending: pending,
                reached_end: false,
                edited: false,
                editable,
                params: &params,
                query,
                cache,
                palette,
                caret,
                selection,
                commands: &mut commands,
            };
            renderer.draw(ui, &mut view);
            scroll = view.scroll_offset;
            (view.reached_end, view.edited)
        };

        if let Some(state) = state.get_mut(index) {
            state.view.render_offset = scroll;
            if edited {
                state.edit.dirty = true;
            }
        }
        if reached_end {
            let source = tabs.get(index).map(|doc| doc.source().clone());
            if let Some(source) = source {
                self.maybe_extend(index, &source);
            }
        }
        for command in commands {
            self.run_command(command);
        }
        // A command can ask the page for a new projection, and that request lands after this
        // frame has been drawn. Ask for the frame that will honour it: an idle window does not
        // paint on its own, so without this the page keeps the picture from before the keystroke.
        let wants = self.render.as_ref().is_some_and(|render| render.wants_repaint());
        if wants {
            ui.ctx().request_repaint();
        }
    }
}
