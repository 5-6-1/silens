//! The status strip: position, file facts, and the two clickable pills.

use crate::configure::Aspect;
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
        self.recompute_dirty(index);
    }
    /// Switch the active tab to `index`: the one implementation behind picker, banner and CLI.
    pub(crate) fn switch_config(&mut self, index: usize) -> usize {
        let index = self.reload_for_config(index);
        // The side is a property of the configuration chosen, so the switch sets it: a render
        // configuration puts the tab on the view side, and storing it in the *edit* slot (what
        // the old caller did) made the next resolution reject it and fall back to 默认.
        // 只读 means the reader does not want the whole file: stop the read instead of finishing.
        if CONFIGURES[index].read_only() {
            self.loads.retain(|load| load.tab != self.active);
            self.pending_load = false;
        }
        self.mode = match CONFIGURES[index].aspect() {
            Aspect::Render => Mode::View,
            Aspect::Edit => Mode::Edit,
        };
        self.focus_editor = matches!(self.mode, Mode::Edit);
        self.render = None;
        // A suffix rule is the tab's own values, recomputed here because a switch can move the
        // tab to a configuration that declares a different set of parameters.
        let suffix = self.suffix_of(self.active);
        let values = super::startup::rule_values(suffix.as_deref(), index, &self.settings);
        let rule = super::fold_rule::Rule::of(suffix.as_deref());
        if let Some(state) = self.state.get_mut(self.active) {
            // The side lives on the tab: `self.mode` is only the active tab's view of it, and a
            // report or a tab switch has to be able to ask each tab for its own.
            state.file.mode = self.mode;
            match CONFIGURES[index].aspect() {
                Aspect::Render => state.file.view_config = Some(index),
                Aspect::Edit => state.file.edit_config = Some(index),
            }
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
        let editing = CONFIGURES[index].aspect() == Aspect::Edit;
        let mut hint = None;
        let effective = index;
        if editing && !read_only {
            if let Some(doc) = self.tabs.get(self.active) {
                let size = doc.size();
                let whole = matches!(doc.data(), Data::Text(text) if text.eof);
                hint = super::edit_budget::message(&super::edit_budget::plan(size, whole));
            }
        } else if read_only
            && !self
                .tabs
                .get(self.active)
                .is_some_and(|doc| matches!(doc.data(), Data::Text(text) if text.eof))
            && !self.state.get(self.active).is_some_and(|state| state.file.mapped.is_some())
        {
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
            state.view.keep_caret = state.edit.editor.as_ref().map(|doc| doc.line_col(doc.caret()));
            if !(mapped && read_only) {
                state.edit.editor = None;
            }
            state.view.edit_pending = true;
        }
        if let Some(hint) = hint {
            self.notice_info(hint);
        }
        effective
    }

    pub(crate) fn start_big_load(&mut self) {
        let tab = self.active;
        let Some(path) = self.tabs.get(tab).and_then(|doc| match doc.source() {
            crate::Source::Direct(path) => Some(path.clone()),
            _ => None,
        }) else {
            return;
        };
        let own = crate::app::startup::resolve_config(
            self.active_suffix().as_deref(),
            0,
            &self.settings.config_for,
        );
        if CONFIGURES[own].aspect() != Aspect::Edit || CONFIGURES[own].read_only() {
            return;
        }
        let encoding = self
            .state
            .get(tab)
            .and_then(|state| state.edit.editor.as_ref())
            .map_or("UTF-8", |doc| doc.encoding());
        self.loads.retain(|load| load.tab != tab);
        let crlf = self.tabs.get(tab).is_some_and(|doc| match doc.data() {
            Data::Text(text) => text.crlf,
            _ => false,
        });
        self.loads.push(super::big_load::BigLoad::start(tab, path, own, encoding, crlf));
    }

    pub(crate) fn poll_big_loads(&mut self) -> bool {
        let mut pending = Vec::new();
        for mut load in std::mem::take(&mut self.loads) {
            match load.poll() {
                Some(Ok((doc, saved))) => {
                    let started = std::time::Instant::now();
                    self.finish_big_load(load.tab, load.target, doc, saved);
                    crate::timing(&format!(
                        "install big load: {} ms",
                        started.elapsed().as_millis()
                    ));
                }
                Some(Err(error)) => self.notice_error(format!("载入整篇失败：{error}")),
                None => pending.push(load),
            }
        }
        self.loads = pending;
        !self.loads.is_empty()
    }

    fn finish_big_load(
        &mut self, tab: usize, target: usize, doc: super::doc::Doc, saved: crate::Snapshot,
    ) {
        if tab >= self.tabs.len() || Some(tab) != Some(self.active) {
            return;
        }
        let keep = self
            .state
            .get(tab)
            .and_then(|state| state.edit.editor.as_ref())
            .map(|doc| doc.line_col(doc.caret()));
        if let Some(state) = self.state.get_mut(tab) {
            state.edit.editor = Some(doc);
            state.edit.saved = saved;
            state.view.keep_caret = keep;
            state.edit.dirty = false;
            state.edit.hash_job = None;
            state.view.edit_pending = true;
        }
        self.mode = Mode::Edit;
        self.focus_editor = true;
        if let Some(state) = self.state.get_mut(tab) {
            state.file.mode = Mode::Edit;
            state.file.edit_config = Some(target);
        }
        self.render = None;
        self.notice_info(format!("已载入整篇 · {}", CONFIGURES[target].name()));
    }
    pub(crate) fn cycle_config(&mut self) {
        let suffix = self.active_suffix();
        let editing = matches!(self.mode, Mode::Edit);
        let choices: Vec<usize> = (0..CONFIGURES.len())
            .filter(|index| {
                (self.mappings.admits(*index, suffix.as_deref()) || CONFIGURES[*index].any_suffix())
                    && (!editing || CONFIGURES[*index].aspect() == Aspect::Edit)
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
            if editing {
                state.file.edit_config = Some(next);
            } else {
                state.file.view_config = Some(next);
            }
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
