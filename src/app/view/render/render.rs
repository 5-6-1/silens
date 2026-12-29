//! The render side: pick a configuration, hand it a view, drain its commands.

use crate::*;

use crate::configure::{Aspect, configure};

mod instance;
mod renderer;

impl App {
    /// Which side the active configuration belongs to.
    pub(crate) fn active_aspect(&self) -> Aspect {
        configure(self.resolved_config()).aspect()
    }

    /// The key mode the active tab is *typed* with: the configuration's answer, or the reader's
    /// setting when it leaves the choice open.
    ///
    /// One place answers this, so the body that publishes the mode and the four places that draw
    /// as though the mode decided cannot disagree — a strip reading `NOR` over a page whose keys
    /// are ordinary is exactly that disagreement.
    pub(crate) fn active_key_mode(&self) -> crate::settings::KeyMode {
        configure(self.resolved_config()).key_mode().unwrap_or(self.settings.key_mode)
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
            && !configure(self.resolved_config()).aspect().renders()
            // A configuration that opens on its page is allowed to sit there even though its
            // aspect is the editing one: the page is its face, not a renderer's stand-in.
            && configure(self.resolved_config()).opens_editing()
            // A binary file has no side to be on: its configuration may say edit, and yet
            // there is nothing to put a caret in.
            && !self.state.get(self.active).is_some_and(|state| state.file.binary == Some(true))
        {
            self.mode = Mode::Edit;
            self.focus_editor = true;
            let active = self.active;
            self.release_instance(active);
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
        // Say what is being drawn before anything is: `--cmd view` must not hand back the rows of
        // the text tab this one replaced.
        let page = self.page_name();
        if let Some(state) = self.state.get_mut(self.active) {
            state.view.report.note_page(&page);
        }
        if self.active_is_dir() {
            self.folder_body(ui);
            return;
        }
        // An editing configuration always has a buffer, whichever body it draws: the page and the
        // source are one document. This used to sit in the renderer path, where it read as though
        // only a rendered page needed a buffer. Settings are the exception: their page edits the
        // one settings file directly, field by field, so there is no second text copy to keep.
        if configure(self.resolved_config()).editable() {
            self.ensure_buffer();
        }
        if !self.body_from_the_configuration(ui) {
            // A configuration that paints but does not draw through the host: the page path.
            self.render_body(ui);
        }
    }

    /// Let the active configuration draw the body when it needs the host to do it.
    ///
    /// The tab's own instance is taken out of its slot for the call: `body` needs the whole shell
    /// as host, and the shell cannot lend that out while it still borrows the slot. It goes back
    /// afterwards unless the call switched configuration or already created a fresh instance.
    fn body_from_the_configuration(&mut self, ui: &mut egui::Ui) -> bool {
        let index = self.active;
        self.ensure_instance_for(index);
        let Some(mut instance) = self.state.get_mut(index).and_then(|state| state.instance.take())
        else {
            return false;
        };
        let editable = matches!(self.mode, crate::Mode::Edit) && self.editable();
        let handled = instance.render.body(ui, self, editable);
        let still_current = self.resolved_config_for(index) == instance.config;
        if still_current
            && let Some(state) = self.state.get_mut(index)
            && state.instance.is_none()
        {
            state.instance = Some(instance);
        }
        handled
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
        self.resolved_config_for(self.active)
    }

    /// The configuration for one tab, so a report can describe a tab that is not active without
    /// pretending it is.
    ///
    /// There is one answer per tab: the window's mode says whether the reader may change the text
    /// this time, and never which configuration describes it.
    pub(crate) fn resolved_config_for(&self, index: usize) -> usize {
        let suffix = self.suffix_of(index);
        let stored = self
            .state
            .get(index)
            .and_then(|state| state.file.edit_config.or(state.file.view_config));
        // A stored choice is the reader's, so only the aspect is checked: `admits` is the rule
        // for *automatic* resolution, and gating a manual pick by it silently switched a .txt
        // set to Markdown back to 默认 — the picker offered it, then ignored it.
        if let Some(index) = stored {
            return index;
        }
        // A user mapping wins over the built-in order: that is the point of writing one.
        if let Some(mapping) = self.mappings.get(suffix.as_deref()) {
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
        if CONFIGURES[offered].admits(suffix.as_deref()) {
            return offered;
        }
        // Nothing admits the suffix: fall back to the plain text configuration.
        CONFIGURES
            .iter()
            .position(|configure| configure.admits(suffix.as_deref()))
            .unwrap_or(PLAIN_CONFIG)
    }

    /// Body size comes from the active configuration's parameters, not from a
    /// global zoom control.
    /// One parameter of the active tab: the suffix's own rule first, then the configuration's
    /// table. A rule describes *this* file kind, so it must not be written into the shared table
    /// where the next tab of another suffix would read it.
    pub(crate) fn active_value(&self, key: &str) -> Option<f32> {
        if key == "readonly" {
            let state = self.state.get(self.active)?;
            if state.file.forced_read_only != ForcedReadOnly::None {
                return Some(1.0);
            }
            return Some(if state.file.readonly.unwrap_or(false) { 1.0 } else { 0.0 });
        }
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
        if key == "readonly" {
            self.set_readonly_parameter(value >= 0.5);
            return;
        }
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

    /// Whether the shell refuses input on one tab: a large-file or member guard, or the
    /// per-file `readonly` parameter of an editing configuration.
    pub(crate) fn read_only_for(&self, index: usize) -> bool {
        let Some(state) = self.state.get(index) else {
            return false;
        };
        if state.file.forced_read_only != ForcedReadOnly::None {
            return true;
        }
        let configure = configure(self.resolved_config_for(index));
        if !configure.aspect().edits() {
            return false;
        }
        if !configure.editable() {
            return true;
        }
        configure.parameters().iter().any(|parameter| parameter.key == "readonly")
            && state.file.readonly.unwrap_or(false)
    }

    /// Whether input may change the active document at the body's door.
    pub(crate) fn is_read_only(&self) -> bool {
        self.read_only_for(self.active)
    }

    /// The reader pressed the default configuration's `readonly` switch. On an unguarded tab
    /// this sets the file's own parameter; on a large file asking to edit only starts loading
    /// it, and the guard stays until the whole file is in. An archive member cannot be released.
    fn set_readonly_parameter(&mut self, on: bool) {
        let Some(state) = self.state.get_mut(self.active) else {
            return;
        };
        match state.file.forced_read_only {
            ForcedReadOnly::None => {
                let was = state.file.readonly.unwrap_or(false);
                state.file.readonly = on.then_some(true);
                if was && !on {
                    // A read-only tab paints from a mapping when it has no whole buffer; the
                    // moment it becomes editable again, put the rope back.
                    let mapped =
                        state.edit.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_some());
                    if mapped {
                        state.edit.editor = None;
                    }
                    state.view.edit_pending = true;
                    self.release_instance(self.active);
                }
            }
            ForcedReadOnly::Large if !on => self.start_the_reader_load(self.active),
            _ => {}
        }
    }

    /// The body font of the active configuration: family and size together.
    pub(crate) fn body_font(&self) -> egui::FontId {
        // The window names the family; a configuration that still declares `font` overrides it,
        // the way `rule.<后缀>.font` writes one page's own choice.
        let code = self.active_value("font").unwrap_or(self.settings.font as f32);
        super::typography::Family::from_code(code).font_id(self.body_size())
    }

    /// Whether rows wrap: one property of the window, the same for every page.
    ///
    /// It used to be a configuration parameter as well, so `[window] wrap` was only a fallback
    /// and a saved `typography.<配置> = wrap=1` silently outranked the switch the reader pressed.
    ///
    /// The one per-tab exception is a row the index cannot cover: that tab scrolls sideways until
    /// the reader turns wrapping on again, and the window's own switch is left as it was.
    pub(crate) fn body_wrap(&self) -> bool {
        self.settings.wrap && !self.state.get(self.active).is_some_and(|state| state.view.nowrap)
    }

    pub(crate) fn body_size(&self) -> f32 {
        self.active_value("size").unwrap_or(self.settings.font_size)
    }
}
