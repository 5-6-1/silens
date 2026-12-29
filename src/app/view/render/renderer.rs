//! The renderer path: give the configuration a view and drain its commands.
//!
//! It lives beside the dispatch rather than in it: `render_body` is the one place that splits the
//! `App` borrows by hand, and keeping it apart from the configuration bookkeeping leaves both files
//! inside the line budget.

use crate::*;

impl App {
    pub(crate) fn render_body(&mut self, ui: &mut egui::Ui) {
        let index = self.active;
        // The instance belongs to the tab: created on first use and replaced only when the
        // tab's configuration or document no longer matches it.
        self.ensure_instance();
        let config = self.resolved_config();
        // A page drawn from the file on disk would show the reader yesterday's text. The buffer is
        // the truth, so hand the renderer what it holds — but only to a page that reads it: the
        // plain viewer and the hex dump draw straight from the document, and copying a megabyte
        // of text for them every frame was pure waste.
        let source = if configure(config).reads_source() {
            self.state
                .get(index)
                .and_then(|state| state.edit.editor.as_ref())
                .map(|doc| doc.text().into_owned())
        } else {
            None
        };
        // The caret the reader sees is the editor's, not a second one a page keeps: read it here,
        // before the borrows are split, and hand it to whatever draws this tab.
        let (caret, selection) = self
            .state
            .get(self.active)
            .and_then(|state| state.edit.editor.as_ref())
            .map_or((0, None), |doc| (doc.caret(), doc.selection()));
        let width = ui.available_width();
        let palette = theme::active();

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
        let App { tabs, state, cache, config_values, .. } = self;
        // The parameters are read, never written, by a renderer: hand them over by reference
        // instead of cloning the table into a fresh map on every frame.
        let none = crate::configure::ParameterValues::default();
        let params = config_values.get(config).unwrap_or(&none);
        let Some(doc) = tabs.get_mut(index) else {
            return;
        };
        let Some(tab_state) = state.get_mut(index) else {
            return;
        };
        let Some(instance) = tab_state.instance.as_mut() else {
            return;
        };
        let renderer = &mut instance.render;
        let mut commands = Vec::new();
        let scroll;
        let (reached_end, edited) = {
            let mut view = configure::View {
                source: source.as_deref(),
                font: body_font,
                find_advance,
                doc,
                width,
                scroll_offset: offset,
                scroll_pending: pending,
                reached_end: false,
                edited: false,
                editable,
                params,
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

        tab_state.view.render_offset = scroll;
        if edited {
            tab_state.edit.dirty = true;
        }
        if reached_end {
            let source = tabs.get(index).map(|doc| doc.source().clone());
            if let Some(source) = source {
                self.maybe_extend(index, &source);
            }
        }
        let mut parameter_changed = false;
        for command in commands {
            parameter_changed |= matches!(command, configure::Command::Parameter { .. });
            self.run_command(command);
        }
        if parameter_changed {
            // The frame that saw the drag still drew the old width; show the new state now.
            ui.ctx().request_repaint();
        }
        // A command can ask the page for a new projection, and that request lands after this
        // frame has been drawn. Ask for the frame that will honour it: an idle window does not
        // paint on its own, so without this the page keeps the picture from before the keystroke.
        let wants = self.instance().is_some_and(|render| render.wants_repaint());
        if wants {
            ui.ctx().request_repaint();
        }
    }
}
