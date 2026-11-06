//! The render side: pick a configuration, hand it a view, drain its commands.

use crate::*;

impl App {
    /// Whether the active document is text drawn in place by the shared viewer.
    pub(crate) fn draws_text_in_place(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|doc| matches!(doc.data(), Data::Text(_)))
            && CONFIGURES[self.resolved_config()].render_is_text()
    }

    /// The text body: one viewer, read-only on the render side.
    pub(crate) fn text_body(&mut self, ui: &mut egui::Ui) {
        let editable =
            matches!(self.mode, Mode::Edit) && CONFIGURES[self.resolved_config()].editable();
        self.viewer_body(ui, editable);
    }

    /// The renderer path: give the configuration a view and drain its commands.
    pub(crate) fn render_body(&mut self, ui: &mut egui::Ui) {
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
            .map_or((0.0, false), |state| (state.render_offset, state.render_pending));
        if let Some(state) = self.state.get_mut(index) {
            state.render_pending = false;
        }

        // The renderer, the document, and the cache live in different fields, so the
        // borrows are split by hand instead of fighting the borrow checker.
        let App { tabs, state, render, cache, .. } = self;
        let (Some(doc), Some(renderer)) = (tabs.get_mut(index), render.as_mut()) else {
            return;
        };
        let mut commands = Vec::new();
        let scroll;
        let (reached_end, edited) = {
            let mut view = configure::View {
                doc,
                width,
                scroll_offset: offset,
                scroll_pending: pending,
                reached_end: false,
                edited: false,
                params: &params,
                highlights: &[],
                cache,
                palette,
                commands: &mut commands,
            };
            renderer.draw(ui, &mut view);
            scroll = view.scroll_offset;
            (view.reached_end, view.edited)
        };

        if let Some(state) = state.get_mut(index) {
            state.render_offset = scroll;
            if edited {
                state.dirty = true;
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
    }
    /// The syntax to colour with, when the active configuration is the highlighting
    /// one. Plain text and the format renderers return `None`.
    pub(crate) fn active_highlight_suffix(&self) -> Option<String> {
        let config = self.resolved_config();
        if config == PLAIN_CONFIG {
            return None;
        }
        match self.tabs.get(self.active).map(|doc| doc.ty()) {
            Some(Ty::Suffix(suffix)) => Some(suffix.clone()),
            _ => None,
        }
    }
    /// Draw the body of the active tab.
    pub(crate) fn body(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.tabs.is_empty() {
            self.empty_body(ui, ctx);
            return;
        }
        if self.active_is_dir() {
            self.folder_body(ui);
        } else if self.draws_text_in_place() {
            // One viewer draws and edits text, at any size.
            self.text_body(ui);
        } else if matches!(self.mode, Mode::Edit) {
            self.editor_body(ui);
        } else {
            self.render_body(ui);
        }
    }
    pub(crate) fn active_path(&self) -> Option<PathBuf> {
        self.tabs.get(self.active).and_then(|doc| match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        })
    }

    pub(crate) fn active_suffix(&self) -> Option<String> {
        self.tabs.get(self.active).and_then(|doc| match doc.ty() {
            Ty::Suffix(suffix) => Some(suffix.clone()),
            _ => None,
        })
    }

    /// The configuration that governs the active tab: a manual pick, else the
    /// first configuration admitting the suffix, else plain text.
    pub(crate) fn resolved_config(&self) -> usize {
        let suffix = self.active_suffix();
        let editing = matches!(self.mode, Mode::Edit);
        let stored = self
            .state
            .get(self.active)
            .and_then(|state| if editing { state.edit_config } else { state.view_config });
        if let Some(index) = stored
            && CONFIGURES[index].admits(suffix.as_deref())
            && (!editing || CONFIGURES[index].editable())
        {
            return index;
        }
        // No stored choice for this side: the edit side wants the first
        // configuration with an editor, the render side the first that presents
        // the format.
        CONFIGURES
            .iter()
            .position(|configure| {
                configure.admits(suffix.as_deref()) && (!editing || configure.editable())
            })
            .unwrap_or(PLAIN_CONFIG)
    }

    /// Body size comes from the active configuration's parameters, not from a
    /// global zoom control.
    /// The body font of the active configuration: family and size together.
    pub(crate) fn body_font(&self) -> egui::FontId {
        let index = self.resolved_config();
        let code = self
            .config_values
            .get(index)
            .and_then(|values| values.get("font").copied())
            .unwrap_or(0.0);
        super::typography::Family::from_code(code).font_id(self.body_size())
    }

    /// Whether rows wrap for the active configuration.
    pub(crate) fn body_wrap(&self) -> bool {
        let index = self.resolved_config();
        self.config_values
            .get(index)
            .and_then(|values| values.get("wrap").copied())
            .map_or(self.wrap, |value| value >= 0.5)
    }

    pub(crate) fn body_size(&self) -> f32 {
        let index = self.resolved_config();
        self.config_values
            .get(index)
            .and_then(|values| values.get("size").copied())
            .unwrap_or(self.font_size)
    }
}
