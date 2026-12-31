//! Status facts and the tab-wide switches behind the strip's three pills: line endings, encoding,
//! and configuration. The strip itself is drawn by `configure::plain::strip::status_strip`.

use crate::{App, CONFIGURES, Data, ForcedReadOnly, Mode, Source, configure};

use crate::i18n::{self, Val};

impl App {
    /// The three parts of the strip: where you are, what just happened, what the file is.
    ///
    /// The message has its own slot instead of taking the first one: a note about a save must not
    /// make the line and column disappear while it is up.
    pub(crate) fn status_text(&self) -> (String, Option<String>, String) {
        // A load owns the left slot: it is the one thing that is changing.
        if let Some((fraction, megabytes)) = self.active_load() {
            let note = i18n::tf(
                "status-load",
                &[("mb", Val::Num(megabytes)), ("pct", Val::Num(f64::from(fraction) * 100.0))],
            );
            return (self.position_text(), Some(note), String::new());
        }
        // The strip lets go of a message after a while; the log keeps it for the reader.
        if let Some(message) = self.live_notice() {
            return (self.position_text(), Some(message.to_owned()), String::new());
        }
        (self.position_text(), None, self.facts_text())
    }

    pub(crate) fn active_uses_crlf(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|doc| match doc.data() {
            Data::Text(text) => text.crlf,
            _ => false,
        })
    }

    /// Whether this tab has text at all, so a fact about line endings means something.
    ///
    /// A picture's `LF` pill was a fact about a newline that does not exist: the strip read as
    /// though the PNG had a line ending. Same for a zip and for bytes nothing decodes.
    pub(crate) fn active_has_text(&self) -> bool {
        let Some(doc) = self.tabs.get(self.active) else {
            return false;
        };
        let binary =
            self.state.get(self.active).is_some_and(|state| state.file.binary == Some(true));
        matches!(doc.data(), Data::Text(_)) && !binary
    }

    /// The active text tab's encoding, as the strip's pill writes it.
    pub(crate) fn active_encoding_label(&self) -> Option<&'static str> {
        match self.tabs.get(self.active).map(|doc| doc.data()) {
            Some(Data::Text(text)) => Some(text.encoding),
            _ => None,
        }
    }

    /// Read the file again with `label` as its encoding, or, when re-reading would throw away
    /// edits or there is no file, keep the name for the next save.
    ///
    /// The two cases are not a shortcut: a file that was mis-detected is the common one (a GBK
    /// page read as UTF-8 with damage), and the answer there must be a fresh read; a file that has
    /// been edited has no bytes on disk that describe what is on the screen, so the honest answer
    /// is that the name applies when it is written.
    pub(crate) fn set_encoding(&mut self, label: &'static str) {
        let index = self.active;
        let current = match self.tabs.get(index).map(|doc| doc.data()) {
            Some(Data::Text(text)) => text.encoding,
            _ => return,
        };
        if current == label {
            return;
        }
        let dirty = self.state.get(index).is_some_and(|state| state.edit.dirty);
        let file = match self.tabs.get(index).map(|doc| (doc.is_untitled(), doc.source())) {
            Some((false, Source::Direct(path))) => Some(path.clone()),
            _ => None,
        };
        if !dirty && let Some(path) = file {
            let modified = std::fs::metadata(&path)
                .and_then(|meta| meta.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            if self.reload_tab_as(index, &path, modified, Some(label)) {
                self.notice_info(i18n::tf(
                    "status-encoding-read",
                    &[("name", Val::Str(label.to_owned()))],
                ));
                return;
            }
        }
        if let Some(Data::Text(text)) = self.tabs.get_mut(index).map(|doc| doc.data_mut()) {
            text.encoding = label;
        }
        self.notice_info(i18n::tf(
            "status-encoding-save-as",
            &[("name", Val::Str(label.to_owned()))],
        ));
    }

    /// Write the file's line endings as `crlf`, whatever they were: the strip's menu names both
    /// styles, so the answer is the choice and not a flip of the current one.
    pub(crate) fn set_line_endings(&mut self, crlf: bool) {
        if self.active_uses_crlf() == crlf {
            return;
        }
        let to_crlf = crlf;
        let index = self.active;
        let Some(doc) = self.tabs.get_mut(index) else {
            return;
        };
        if let Data::Text(data) = doc.data_mut() {
            data.crlf = to_crlf;
        } else {
            return;
        }
        self.notice_info(if to_crlf {
            i18n::t("status-needs-crlf")
        } else {
            i18n::t("status-needs-lf")
        });
        self.note_edit_changed(index);
    }
    /// Switch the active tab to `index`: the one implementation behind picker, banner and CLI.
    /// Switch the tab in front to `index` because the reader asked for it.
    ///
    /// Picking an editing configuration on a large file is a request to load the whole text; the
    /// guard stays until the load lands.
    pub(crate) fn chose_config(&mut self, index: usize) -> usize {
        let index = self.switch_config(index);
        if configure(index).aspect().edits() {
            self.start_the_reader_load(self.active);
        }
        index
    }

    pub(crate) fn switch_config(&mut self, index: usize) -> usize {
        let index = self.reload_for_config(index);
        // The side is a property of the configuration chosen, so the switch sets it: a render
        // configuration puts the tab on the view side, and storing it in the *edit* slot (what
        // the old caller did) made the next resolution reject it and fall back to 默认.
        // A configuration that can be changed lands on its editing side; only one that cannot be
        // changed at all lands on the view side. Every configuration renders something, so
        // `renders` says nothing about where a switch should put the reader.
        let aspect = configure(index).aspect();
        // The side the configuration opens on, which for a page written through its rendered
        // face is the page: it edits, but it opens turned over.
        let editing = aspect.edits() && configure(index).opens_editing();
        self.set_mode(if editing { Mode::Edit } else { Mode::View });
        self.focus_editor = matches!(self.mode, Mode::Edit);
        self.release_instance(self.active);
        // A suffix rule is the tab's own values, recomputed here because a switch can move the
        // tab to a configuration that declares a different set of parameters.
        let suffix = self.suffix_of(self.active);
        let values = super::startup::rule_values(suffix.as_deref(), index, &self.settings);
        let rule = crate::folds::fold_rule::Rule::of(suffix.as_deref());
        if let Some(state) = self.state.get_mut(self.active) {
            // The side lives on the tab: `self.mode` is only the active tab's view of it, and a
            // report or a tab switch has to be able to ask each tab for its own. `set_mode`
            // wrote that copy above.
            // A configuration owning both sides is recorded on both, so the source a `.md`
            // reopens on is still Markdown rather than falling back to 默认.
            let aspect = configure(index).aspect();
            // A page configuration owns no editing side, so its pick has to be written where
            // resolution looks for it: `resolved_config_for` reads `edit_config.or(view_config)`,
            // and leaving both empty for 十六进制 fell straight back to 默认 — the banner offered
            // the page, the picker accepted it, and the tab kept drawing the text.
            state.file.view_config = Some(index);
            state.file.edit_config = if aspect.edits() { Some(index) } else { None };
            // The picker is one choice for one tab, so a picked configuration names the tab. The
            // old per-side field is left untouched from here on; it is only read for sessions
            // written before the two were one.
            state.file.values = values;
            // A block is spelled differently per language, so the tab folds by its suffix's rule.
            state.view.folds.use_rule(rule);
        }
        // A tab the configuration refuses (a guard, or its own readonly parameter) does not
        // want the whole file: stop the read instead of finishing.
        if self.read_only_for(self.active) {
            self.loads.retain(|load| load.tab != self.active);
            if let Some(state) = self.state.get_mut(self.active) {
                state.view.pending_load = None;
            }
        }
        // The session records the side and the configuration of each tab, so a switch has to be
        // written down; persisting only on open left a stale choice for the next launch.
        self.persist();
        self.sync_settings_open();
        index
    }

    /// Returns the configuration that applies afterwards: a refused switch hands back 只读.
    pub(crate) fn reload_for_config(&mut self, index: usize) -> usize {
        let read_only = self.state.get(self.active).is_some_and(|state| {
            state.file.forced_read_only != ForcedReadOnly::None
                || (state.file.readonly == Some(true)
                    && configure(index)
                        .parameters()
                        .iter()
                        .any(|parameter| parameter.key == "readonly"))
        }) || !configure(index).editable();
        let editing = configure(index).aspect().edits();
        let mut hint = None;
        let effective = index;
        if editing
            && !read_only
            && let Some(doc) = self.tabs.get(self.active)
            && let Data::Text(text) = doc.data()
        {
            // Only text has a loading cost to announce. An archive opened in a reading
            // configuration is a member list with no editing buffer behind it, so saying
            // "editable now" there describes a load that will never happen.
            hint = super::edit_budget::message(&super::edit_budget::plan(doc.size(), text.eof));
        } else if read_only
            && self.tabs.get(self.active).is_some_and(|doc| matches!(doc.data(), Data::Text(_)))
            && !self
                .tabs
                .get(self.active)
                .is_some_and(|doc| matches!(doc.data(), Data::Text(text) if text.eof))
            && !self.state.get(self.active).is_some_and(|state| state.file.mapped.is_some())
        {
            // Only a text window that is not whole needs the warning: an archive has no text to
            // load at all, and saying "只保留已载入的窗口" about it describes nothing.
            hint = Some(i18n::t("status-read-only-window"));
        } // The model is rebuilt either way: its text just changed length, or its rules did.
        let has_text_document =
            self.state.tabs.get(self.active).is_some_and(|doc| matches!(doc.data(), Data::Text(_)));
        if let Some(state) = self.state.get_mut(self.active) {
            // Extra cursors are editing state of the plain key table; a switch leaves them behind
            // with the configuration instance rather than carrying them into another renderer.
            if let Some(doc) = state.edit.editor.as_mut() {
                doc.clear_multi();
            }
            // A mapped model is kept when the target is read-only too: it *is* the file, and
            // dropping it made the viewer rebuild from the 64 KB window — a 150 MB tab showed
            // 553 lines after a configuration switch.
            let mapped = state.edit.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_some());
            // Switching configurations must not move the reader: the caret is carried over and
            // restored when the rebuilt model appears (see `viewer_body`).
            // The *visible* position, not the byte: the rope holds LF and a mapping holds CRLF,
            // so a byte offset lands ~11k lines off on a 40 MB CRLF file.
            // The model is being replaced, so this only anchors the scroll for the rebuild; the
            // helix selection is re-synced onto the new model by `sync` on the next frame. There is
            // no way to ask for the one caret here, and no need: nothing is drawn from it.
            state.view.keep_caret = state.edit.editor.as_ref().map(|doc| doc.line_col(doc.caret()));
            // A configuration switch changes the rules the text is drawn under, not the text:
            // a buffer that belongs to this tab is kept, so unsaved words survive the switch.
            let keeps_buffer =
                state.edit.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_none())
                    && has_text_document;
            if !(mapped && read_only) && !keeps_buffer {
                state.edit.editor = None;
            }
            state.view.edit_pending = true;
        }
        if let Some(hint) = hint {
            self.notice_info(hint);
        }
        effective
    }

    /// The configurations this tab may switch to: the ones its suffix admits, and — in edit mode
    /// — only the ones that can edit. The strip's menu and the cycle both ask this, so they can
    /// not disagree about what is on offer.
    pub(crate) fn config_choices(&self) -> Vec<usize> {
        let suffix = self.active_suffix();
        let editing = matches!(self.mode, Mode::Edit);
        (0..CONFIGURES.len())
            .filter(|index| {
                (self.mappings.admits(*index, suffix.as_deref()) || CONFIGURES[*index].any_suffix())
                    && (!editing || CONFIGURES[*index].aspect().edits())
            })
            .collect()
    }

    /// Switch the active tab to configuration `index`: the one door behind the menu beside the
    /// reader and the cycle a key binding uses.
    pub(crate) fn choose_config(&mut self, index: usize) {
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.edit_config = Some(index);
        }
        self.release_instance(self.active);
        // A tab that will not edit only needs the window in memory; an editing one needs the
        // whole file, up to the guard. Doing that here — once, at the switch — is what keeps
        // "open instantly, edit deliberately" true.
        self.reload_for_config(index);
        let shown = crate::configure::display_name(configure(index).name());
        self.notice_info(i18n::tf("status-config", &[("name", Val::Text(&shown))]));
    }
}

/// Rewrite every line ending to CRLF or LF; lone carriage returns stay as they are.
///
/// The one implementation: the save path calls it, and so does anything that needs a converted
/// copy. Two versions of this is how a `\r` got written twice.
pub(crate) fn convert_line_endings(text: &str, crlf: bool) -> String {
    let lf_only = text.replace("\r\n", "\n");
    if crlf { lf_only.replace('\n', "\r\n") } else { lf_only }
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod status_tests;
