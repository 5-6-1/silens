//! The status strip: position, file facts, and the two clickable pills.

use crate::{App, CONFIGURES, Data, Mode};

impl App {
    /// The three parts of the strip: where you are, what just happened, what the file is.
    ///
    /// The message has its own slot instead of taking the first one: a note about a save must not
    /// make the line and column disappear while it is up.
    pub(crate) fn status_text(&self) -> (String, Option<String>, String) {
        // A load owns the left slot: it is the one thing that is changing.
        if let Some((fraction, megabytes)) = self.active_load() {
            let note = format!("载入整篇 {megabytes:.0} MB · {:.0}%", fraction * 100.0);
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
            Data::Text(text) => text.crlf || text.text.contains("\r\n"),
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

    /// Switch the file's line endings; the next save writes the new style.
    pub(crate) fn toggle_line_endings(&mut self) {
        let to_crlf = !self.active_uses_crlf();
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
            "换行符：CRLF（保存后生效）".to_owned()
        } else {
            "换行符：LF（保存后生效）".to_owned()
        });
        self.note_edit_changed(index);
    }
    /// Switch the active tab to `index`: the one implementation behind picker, banner and CLI.
    /// Switch the tab in front to `index` because the reader asked for it.
    ///
    /// A pick of 只读 is remembered as a choice; without that, every big file the size rule put on
    /// 只读 would look like a deliberate one and would never be read again when it comes forward.
    pub(crate) fn chose_config(&mut self, index: usize) -> usize {
        let index = self.switch_config(index);
        let chosen = CONFIGURES[index].read_only();
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.read_only_by_choice = chosen;
        }
        // Picking an editing configuration on a big file is a request for the whole text: start it
        // here, so the wait has a face, instead of waiting out the automatic delay.
        if !chosen && CONFIGURES[index].aspect().edits() {
            self.start_the_reader_load(self.active);
        }
        index
    }

    pub(crate) fn switch_config(&mut self, index: usize) -> usize {
        let index = self.reload_for_config(index);
        // The side is a property of the configuration chosen, so the switch sets it: a render
        // configuration puts the tab on the view side, and storing it in the *edit* slot (what
        // the old caller did) made the next resolution reject it and fall back to 默认.
        // 只读 means the reader does not want the whole file: stop the read instead of finishing.
        if CONFIGURES[index].read_only() {
            self.loads.retain(|load| load.tab != self.active);
            if let Some(state) = self.state.get_mut(self.active) {
                state.view.pending_load = None;
            }
        }
        // A configuration that can be changed lands on its editing side; only one that cannot be
        // changed at all lands on the view side. Every configuration renders something, so
        // `renders` says nothing about where a switch should put the reader.
        let aspect = CONFIGURES[index].aspect();
        // The side the configuration opens on, which for a page written through its rendered
        // face is the page: it edits, but it opens turned over.
        let editing = aspect.edits() && CONFIGURES[index].opens_editing();
        self.set_mode(if editing { Mode::Edit } else { Mode::View });
        self.focus_editor = matches!(self.mode, Mode::Edit);
        self.render = None;
        // A suffix rule is the tab's own values, recomputed here because a switch can move the
        // tab to a configuration that declares a different set of parameters.
        let suffix = self.suffix_of(self.active);
        let values = super::startup::rule_values(suffix.as_deref(), index, &self.settings);
        let rule = super::fold_rule::Rule::of(suffix.as_deref());
        if let Some(state) = self.state.get_mut(self.active) {
            // The side lives on the tab: `self.mode` is only the active tab's view of it, and a
            // report or a tab switch has to be able to ask each tab for its own. `set_mode`
            // wrote that copy above.
            // A configuration owning both sides is recorded on both, so the source a `.md`
            // reopens on is still Markdown rather than falling back to 默认.
            let aspect = CONFIGURES[index].aspect();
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
        // The session records the side and the configuration of each tab, so a switch has to be
        // written down; persisting only on open left a stale choice for the next launch.
        self.persist();
        index
    }

    /// Returns the configuration that applies afterwards: a refused switch hands back 只读.
    pub(crate) fn reload_for_config(&mut self, index: usize) -> usize {
        let read_only = CONFIGURES[index].read_only();
        let editing = CONFIGURES[index].aspect().edits();
        let mut hint = None;
        let effective = index;
        if editing && !read_only {
            if let Some(doc) = self.tabs.get(self.active) {
                let size = doc.size();
                let whole = matches!(doc.data(), Data::Text(text) if text.eof);
                hint = super::edit_budget::message(&super::edit_budget::plan(size, whole));
            }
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
            hint = Some("只读视图：只保留已载入的窗口".to_owned());
        } // The model is rebuilt either way: its text just changed length, or its rules did.
        if let Some(state) = self.state.get_mut(self.active) {
            // A mapped model is kept when the target is read-only too: it *is* the file, and
            // dropping it made the viewer rebuild from the 64 KB window — a 150 MB tab showed
            // 553 lines after a configuration switch.
            let mapped = state.edit.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_some());
            // Switching 只读 <-> 默认 must not move the reader: the caret is carried over and
            // restored when the rebuilt model appears (see `viewer_body`).
            // The *visible* position, not the byte: the rope holds LF and a mapping holds CRLF,
            // so a byte offset lands ~11k lines off on a 40 MB CRLF file.
            // The model is being replaced, so this only anchors the scroll for the rebuild; the
            // helix selection is re-synced onto the new model by `sync` on the next frame. There is
            // no way to ask for the one caret here, and no need: nothing is drawn from it.
            state.view.keep_caret = state.edit.editor.as_ref().map(|doc| doc.line_col(doc.caret()));
            // A configuration switch changes the rules the text is drawn under, not the text:
            // a buffer that belongs to this tab is kept, so unsaved words survive the switch.
            let keeps_buffer = state.edit.editor.is_some()
                && self
                    .tabs
                    .get(self.active)
                    .is_some_and(|doc| matches!(doc.data(), Data::Text(_)));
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

    pub(crate) fn cycle_config(&mut self) {
        let suffix = self.active_suffix();
        let editing = matches!(self.mode, Mode::Edit);
        let choices: Vec<usize> = (0..CONFIGURES.len())
            .filter(|index| {
                (self.mappings.admits(*index, suffix.as_deref()) || CONFIGURES[*index].any_suffix())
                    && (!editing || CONFIGURES[*index].aspect().edits())
            })
            .collect();
        if choices.len() < 2 {
            return;
        }
        let current = self.resolved_config();
        let next = choices
            .iter()
            .position(|choice| *choice == current)
            .map_or(choices[0], |position| choices[(position + 1) % choices.len()]);
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.edit_config = Some(next);
        }
        self.render = None;
        // A read-only configuration only needs the window in memory; an editing one needs the
        // whole file, up to the guard. Doing that here — once, at the switch — is what keeps
        // "open instantly, edit deliberately" true.
        self.reload_for_config(next);
        self.notice_info(format!("配置：{}", CONFIGURES[next].name()));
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
mod status_tests {
    use super::*;

    #[test]
    fn line_endings_convert_both_ways() {
        assert_eq!(convert_line_endings("a\nb\n", true), "a\r\nb\r\n");
        assert_eq!(convert_line_endings("a\r\nb\r\n", false), "a\nb\n");
        // Already CRLF: converting to CRLF must not double the carriage returns.
        assert_eq!(convert_line_endings("a\r\nb\r\n", true), "a\r\nb\r\n");
    }

    /// A page that is not text says what it is: a bare byte count could be a table or a picture.
    #[test]
    fn a_page_that_is_not_text_names_itself() {
        let dir = std::env::temp_dir().join("just-open-status-page");
        std::fs::create_dir_all(&dir).expect("temp directory");
        let image = dir.join("pic.png");
        std::fs::write(&image, b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\0IEND").expect("fixture");
        let mut app = crate::App::new();
        app.open(image.clone());
        assert_eq!(app.page_name(), "图片", "a picture names its page, not just its size");
        let facts = app.facts_text();
        assert!(facts.contains("图片"), "the facts name the page: {facts}");

        let blob = dir.join("blob.bin");
        std::fs::write(&blob, b"\x00\x01\x02\x03\x00\x00\x10\x20\x30\x40\x00\x00")
            .expect("fixture");
        let mut app = crate::App::new();
        app.open(blob);
        assert_eq!(app.page_name(), "二进制", "bytes nothing can draw are just bytes");
        let facts = app.facts_text();
        assert!(facts.contains("二进制"), "the facts name it: {facts}");

        let mut app = crate::App::new();
        app.open(dir.clone());
        let zip = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/container/sample.zip");
        let mut app = crate::App::new();
        app.open(zip);
        // Until archives get a listing of their own (the container stage), a zip is bytes like
        // any other — but it says so, which is what a caller could not learn before.
        let page = app.page_name();
        assert!(page == "二进制" || page == "压缩包", "an archive says what it is: {page}");
        let facts = app.facts_text();
        assert!(facts.contains(page), "the facts agree with the page name: {facts}");
    }

    #[test]
    fn a_message_keeps_its_own_slot_beside_the_position() {
        let mut app = crate::App::new();
        app.tabs.push(crate::Document::untitled());
        app.state.push(crate::TabState {
            edit: crate::TabEdit {
                editor: Some(crate::app::doc::Doc::new("alpha\nbeta\n".to_owned())),
                ..crate::TabEdit::default()
            },
            ..crate::TabState::default()
        });
        app.active = 0;
        let (position, message, facts) = app.status_text();
        assert!(position.starts_with("1:1"), "position first: {position}");
        assert!(message.is_none(), "no message until one is set");
        assert!(facts.contains("B"), "facts still describe the file: {facts}");
        // The line ending is a clickable pill of its own; saying it again here printed `LF` twice.
        assert!(!facts.contains("LF"), "the facts must not repeat the pill: {facts}");
        // A save's note must not evict the line and column it is next to.
        app.notice_info("已保存");
        let (position, message, _) = app.status_text();
        assert_eq!(position, "1:1  ·  3 行");
        assert_eq!(message.as_deref(), Some("已保存"));
    }

    #[test]
    fn a_tab_rule_sizes_that_tab_and_leaves_the_table_alone() {
        // The bug this pins: a rule used to be merged into `config_values`, so `.log` at 16 stole
        // the size of every plain-text file. It now lives on the tab and must stay there.
        let mut app = crate::App::new();
        app.tabs.push(crate::Document::untitled());
        let mut values = crate::configure::ParameterValues::default();
        values.insert("size", 16.0);
        app.state.push(crate::TabState {
            edit: crate::TabEdit {
                editor: Some(crate::app::doc::Doc::new("one line\n".to_owned())),
                ..crate::TabEdit::default()
            },
            file: crate::TabFile { values: Some(values), ..crate::TabFile::default() },
            ..crate::TabState::default()
        });
        app.active = 0;
        let plain = app.resolved_config();
        let table = app.config_values[plain].get("size").copied();
        assert_eq!(app.body_size(), 16.0, "the tab draws at its own size");
        app.set_parameter("size", 18.0);
        assert_eq!(app.body_size(), 18.0, "a change follows the rule onto the tab");
        assert_eq!(
            app.config_values[plain].get("size").copied(),
            table,
            "the shared table never learns about the rule"
        );
    }

    #[test]
    fn the_strip_lets_go_of_a_message_the_log_keeps() {
        let mut app = crate::App::new();
        app.tabs.push(crate::Document::untitled());
        app.state.push(crate::TabState::default());
        app.notice_info("已保存");
        assert_eq!(app.live_notice(), Some("已保存"));
        // Long enough ago that the strip has stopped showing it.
        app.notice_at -= std::time::Duration::from_secs(30);
        assert!(app.live_notice().is_none(), "the strip is not a shelf");
        assert_eq!(app.notices.len(), 1, "the log still has it");
        let (_, message, _) = app.status_text();
        assert!(message.is_none(), "the strip has moved on");
    }
}
