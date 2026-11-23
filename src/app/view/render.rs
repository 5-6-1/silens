//! The render side: pick a configuration, hand it a view, drain its commands.

use crate::*;

use crate::configure::Aspect;

impl App {
    /// Which side the active configuration belongs to.
    pub(crate) fn active_aspect(&self) -> Aspect {
        CONFIGURES[self.resolved_config()].aspect()
    }

    /// Whether any configuration of `aspect` presents this file's suffix.
    pub(crate) fn has_config(&self, aspect: Aspect) -> bool {
        let suffix = self.active_suffix();
        CONFIGURES.iter().any(|configure| {
            configure.aspect().presents(aspect) && configure.admits(suffix.as_deref())
        })
    }

    /// Keep the side honest: a file with no render configuration has no render side, so a tab
    /// that somehow sits there is moved to the edit side. This is what makes "the render side
    /// is never an editable text view" true by construction.
    pub(crate) fn ensure_side(&mut self) {
        // Asking `resolved_config` keeps the reader's stored choice: a `.txt` set to Markdown
        // resolves to a render configuration, so the tab stays on the view side. Checking
        // "does any render config admit this suffix" threw that choice away and dropped the tab
        // back to 默认 the next time it was opened.
        if matches!(self.mode, Mode::View)
            && !CONFIGURES[self.resolved_config()].aspect().renders()
            // A binary file has no side to be on: its configuration may say edit, and yet
            // there is nothing to put a caret in.
            && !self.state.get(self.active).is_some_and(|state| state.file.binary == Some(true))
        {
            self.mode = Mode::Edit;
            self.focus_editor = true;
            self.render = None;
            if let Some(state) = self.state.get_mut(self.active) {
                state.file.mode = self.mode;
            }
        }
    }

    /// Move the window to one side and record it on the tab.
    ///
    /// Two fields, one meaning: `self.mode` is the active tab's side as the window is showing it,
    /// and `state.file.mode` is what the tab comes back to. Writing only the first left a tab
    /// whose side disagreed with its own record — a binary file opened on the view side kept
    /// `Edit` on the tab, so switching away and back resolved its suffix on the edit side and a
    /// PNG came back as 默认 (its bytes under a text configuration) instead of 图片.
    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.mode = mode;
        }
    }

    /// Whether the active document is text drawn in place by the shared viewer: the edit
    /// side is exactly "a text document with an edit configuration".
    pub(crate) fn draws_text_in_place(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|doc| matches!(doc.data(), Data::Text(_)))
            && matches!(self.mode, Mode::Edit)
            && self.active_aspect().edits()
    }

    /// The text body: one viewer, read-only on the render side.
    pub(crate) fn text_body(&mut self, ui: &mut egui::Ui) {
        // Reaching here means the resolved configuration is an edit configuration; the side
        // only says whether its input is live.
        let editable = matches!(self.mode, Mode::Edit) && self.editable();
        self.viewer_body(ui, editable);
    }

    /// The renderer path: give the configuration a view and drain its commands.
    pub(crate) fn render_body(&mut self, ui: &mut egui::Ui) {
        // The page and the source are one document: the buffer exists on both sides.
        self.ensure_buffer();
        // A page drawn from the file on disk would show the reader yesterday's text. The buffer is
        // the truth, so hand the renderer what it holds — one source, not a copy of it.
        let source = self.tabs.get(self.active).and_then(|_| {
            self.state
                .get(self.active)
                .and_then(|state| state.edit.editor.as_ref())
                .map(|doc| doc.text().into_owned())
        });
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
        // The one boolean a renderer may use to decide whether a keystroke changes the
        // document: the shell's mode, and whether the configuration is an editing one.
        let editable = matches!(self.mode, Mode::Edit) && self.active_aspect().edits();
        let App { tabs, state, render, cache, .. } = self;
        let (Some(doc), Some(renderer)) = (tabs.get_mut(index), render.as_mut()) else {
            return;
        };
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
                params: &params,
                highlights: &[],
                query: String::new(),
                cache,
                palette,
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
    }
    /// Forget what was shaped and repaint: a colour change has to show on the next frame.
    pub(crate) fn refresh_highlight(&mut self) {
        self.next_gen = self.next_gen.wrapping_add(1);
        if let Some(state) = self.state.get_mut(self.active) {
            state.edit.generation = self.next_gen;
            state.view.rows = crate::app::viewer_cache::RowCache::default();
            state.view.edit_pending = true;
        }
    }

    /// The syntax to colour with: the suffix, or the file's own name when it has none.
    ///
    /// There is no plain-text configuration to opt out of highlighting any more — a file
    /// nothing knows how to colour draws as plain text by definition.
    pub(crate) fn active_highlight_suffix(&self) -> Option<String> {
        let doc = self.tabs.get(self.active)?;
        let name = doc.name().to_owned();
        let suffix = self.suffix_of(self.active);
        // The reader's own choice comes first: it may force a language or refuse colour. It is
        // keyed by suffix, or by name for a file that has no suffix at all.
        let chosen = suffix
            .as_ref()
            .and_then(|suffix| self.settings.syntax.get(suffix))
            .or_else(|| self.settings.syntax.get(&name.to_ascii_lowercase()))
            .map_or("", String::as_str);
        crate::configure::syntax_hint(chosen, suffix.as_deref(), Some(&name)).or_else(|| {
            // Last resort: a file with no useful name asks its first line (`#!/usr/bin/env lua`,
            // `# -*- mode: ruby -*-`). Only the grammar's own `first_line_match` can answer it.
            let first = match doc.data() {
                crate::Data::Text(text) => text.text.lines().next().unwrap_or_default().to_owned(),
                _ => String::new(),
            };
            crate::syntax_packs::first_line_hint(&first)
        })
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
        self.suffix_of(self.active)
    }

    /// The suffix of one tab, whatever tab is active.
    pub(crate) fn suffix_of(&self, index: usize) -> Option<String> {
        self.tabs.get(index).and_then(|doc| match doc.ty() {
            Ty::Suffix(suffix) => Some(suffix.clone()),
            _ => None,
        })
    }

    /// The configuration that governs the active tab: a manual pick, else the
    /// first configuration admitting the suffix, else plain text.
    pub(crate) fn resolved_config(&self) -> usize {
        self.resolved_config_for(self.active, self.mode)
    }

    /// The configuration for one tab on one side, so a report can describe a tab that is not
    /// active without pretending it is.
    pub(crate) fn resolved_config_for(&self, index: usize, mode: Mode) -> usize {
        let suffix = self.suffix_of(index);
        let editing = matches!(mode, Mode::Edit);
        let stored = self.state.get(index).and_then(|state| {
            if editing { state.file.edit_config } else { state.file.view_config }
        });
        // The side and the configuration's aspect must agree; a stored choice that belongs
        // to the other side is ignored rather than shown under the wrong name.
        let wanted = if editing { Aspect::Edit } else { Aspect::Render };
        // A stored choice is the reader's, so only the aspect is checked: `admits` is the rule
        // for *automatic* resolution, and gating a manual pick by it silently switched a .txt
        // set to Markdown back to 默认 — the picker offered it, then ignored it.
        if let Some(index) = stored
            && CONFIGURES[index].aspect().presents(wanted)
        {
            return index;
        }
        // A user mapping wins over the built-in order: that is the point of writing one.
        if let Some(mapping) = self.mappings.get(suffix.as_deref())
            && CONFIGURES[mapping.engine].aspect().presents(wanted)
        {
            return mapping.engine;
        }
        // No usable choice: ask the resolver the open path uses, so the size rule (a file over
        // the threshold opens read-only) applies here too. Deriving the answer from the suffix
        // alone made a 500 MB file load whole on the first frame.
        let offered = crate::app::startup::resolve_config(
            suffix.as_deref(),
            self.tabs.get(index).map_or(0, |doc| doc.size()),
            &self.settings.config_for,
        );
        if CONFIGURES[offered].aspect().presents(wanted) {
            // A type that owns both sides must not take the source away from the configuration
            // that only edits: `.md` still opens on 语法 under 默认, and Markdown's own source is
            // used once the reader picks Markdown (which stores it as the tab's edit choice).
            if editing
                && CONFIGURES[offered].aspect() == crate::configure::Aspect::Both
                && let Some(plain) = CONFIGURES
                    .iter()
                    .position(|c| c.admits(suffix.as_deref()) && c.aspect() == Aspect::Edit)
            {
                return plain;
            }
            return offered;
        }
        // The side and the resolved configuration disagree; fall back to this side's default.
        CONFIGURES
            .iter()
            .position(|configure| {
                configure.admits(suffix.as_deref()) && configure.aspect().presents(wanted)
            })
            .unwrap_or(PLAIN_CONFIG)
    }

    /// Body size comes from the active configuration's parameters, not from a
    /// global zoom control.
    /// One parameter of the active tab: the suffix's own rule first, then the configuration's
    /// table. A rule describes *this* file kind, so it must not be written into the shared table
    /// where the next tab of another suffix would read it.
    pub(crate) fn active_value(&self, key: &str) -> Option<f32> {
        if let Some(value) = self
            .state
            .get(self.active)
            .and_then(|state| state.file.values.as_ref())
            .and_then(|values| values.get(key).copied())
        {
            return Some(value);
        }
        self.config_values.get(self.resolved_config()).and_then(|values| values.get(key).copied())
    }

    /// Write a parameter for the active tab: a tab carrying its own rule keeps the change there,
    /// so the rule still describes the suffix on the next launch.
    pub(crate) fn set_parameter(&mut self, key: &'static str, value: f32) {
        let index = self.resolved_config();
        if let Some(values) =
            self.state.get_mut(self.active).and_then(|state| state.file.values.as_mut())
            && values.contains_key(key)
        {
            values.insert(key, value);
            return;
        }
        if let Some(values) = self.config_values.get_mut(index) {
            values.insert(key, value);
        }
    }

    /// The body font of the active configuration: family and size together.
    pub(crate) fn body_font(&self) -> egui::FontId {
        let code = self.active_value("font").unwrap_or(0.0);
        super::typography::Family::from_code(code).font_id(self.body_size())
    }

    /// Whether rows wrap for the active configuration.
    pub(crate) fn body_wrap(&self) -> bool {
        self.active_value("wrap").map_or(self.settings.wrap, |value| value >= 0.5)
    }

    pub(crate) fn body_size(&self) -> f32 {
        self.active_value("size").unwrap_or(self.settings.font_size)
    }
}
