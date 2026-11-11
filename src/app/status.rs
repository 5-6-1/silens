//! The status strip: position, file facts, and the two clickable pills.

use crate::configure::Aspect;
use crate::{App, CONFIGURES, Data, Mode};

impl App {
    /// Left and right halves of the status bar: position on the left, file facts
    /// pinned to the right edge.
    pub(crate) fn status_text(&self) -> (String, String) {
        if let Some(message) = self.notice_text() {
            return (message.to_owned(), String::new());
        }
        let Some(doc) = self.tabs.get(self.active) else {
            return ("就绪".to_owned(), String::new());
        };
        let Some(state) = self.state.get(self.active) else {
            return (String::new(), String::new());
        };
        // The model is the truth: the cached pair was never written and read `0:0` always.
        let (mut line, mut column) = state.caret;
        if let Some(doc_state) = state.editor.as_ref() {
            (line, column) = doc_state.line_col(doc_state.caret());
        }
        if self.mode == Mode::View
            && let Some(current) = self.render.as_ref().and_then(|render| render.current_line())
        {
            line = current;
        }
        let dirty = if state.dirty { "未保存  ·  " } else { "" };
        // A read-only configuration shows the text but refuses input, so say why: the reader
        // otherwise presses a key and concludes the viewer is broken.
        let read_only = if CONFIGURES[self.resolved_config()].read_only() {
            let megabytes = doc.size() as f64 / 1_048_576.0;
            format!("只读 · 大文件（{megabytes:.0} MB）  ·  ")
        } else {
            String::new()
        };
        match doc.data() {
            Data::Text(text) => {
                // The model holds the whole file, so there is no "partial" state to report.
                let partial = if doc.size() >= 1_048_576 {
                    format!("{:.1} MB  ·  ", doc.size() as f64 / 1_048_576.0)
                } else {
                    String::new()
                };
                // The model may hold the whole file; the window's count is only the
                // loaded part, which the reader would read as the file's length.
                let total_lines = self
                    .state
                    .get(self.active)
                    .and_then(|state| state.editor.as_ref())
                    .map_or_else(|| text.line_count(), |doc| doc.line_count());
                // A wrapped view builds its index a slice at a time; saying so is the
                // difference between "wrap does not work" and "wrap is measuring".
                let indexing = state
                    .wrap_cache
                    .as_ref()
                    .filter(|map| !map.is_complete())
                    .map(|map| {
                        let done = map.measured() * 100 / map.rows().max(1);
                        format!("  ·  折行索引 {done}%")
                    })
                    .unwrap_or_default();
                // A search over a mapping streams its hits; the count grows and the status line
                // says how far the scan got, so "0 results" is never the last word.
                let finding = match self.find.scan.as_ref() {
                    Some(scan) if !scan.is_done() => {
                        let (scanned, total) = scan.progress();
                        let percent = (scanned * 100).checked_div(total).unwrap_or(100);
                        format!("  ·  搜索 {percent}%")
                    }
                    _ => String::new(),
                };
                // A mapped file's index is still being built for the first second; saying so
                // explains why the line count and the scroll bar keep growing.
                let scanning = self
                    .state
                    .get(self.active)
                    .and_then(|state| state.editor.as_ref())
                    .and_then(|doc| doc.mapped_progress())
                    .map(|percent| format!("  ·  索引 {percent}%"))
                    .unwrap_or_default();
                let left =
                    // 1-based, like the row a search reports and like every editor's status line.
                format!(
                    "{}:{}  ·  {total_lines} 行{indexing}{scanning}{finding}",
                    line + 1,
                    column + 1
                );
                // More than one tab is worth showing: it answers "how many".
                let tabs = if self.tabs.len() > 1 {
                    format!("标签 {}  ·  ", self.tabs.len())
                } else {
                    String::new()
                };
                let right = format!(
                    "{dirty}{read_only}{partial}{tabs}{}  ·  {}  ·  {} B",
                    // The model decoded the whole file; the window's label is only the slice it
                    // reads, which for a large file may not have been decoded at all.
                    self.state
                        .get(self.active)
                        .and_then(|state| state.editor.as_ref())
                        .map_or(text.encoding, |doc| doc.encoding()),
                    if text.crlf { "CRLF" } else { "LF" },
                    doc.size(),
                );
                (left, right)
            }
            Data::Container(container) => {
                (format!("{} 项", container.members.len()), dirty.to_string())
            }
            _ => (String::new(), format!("{dirty}{} B", doc.size())),
        }
    }

    /// Whether the active document's buffer currently uses CRLF.
    pub(crate) fn active_uses_crlf(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|doc| match doc.data() {
            Data::Text(text) => text.crlf || text.text.contains("\r\n"),
            _ => false,
        })
    }

    /// Switch the file's line endings between LF and CRLF; the next save writes the new style.
    ///
    /// The style is a property of the *file*, not of the text: the rope always holds LF and the
    /// save path expands it. Rewriting the text here (the old behaviour) put `\r` into a buffer
    /// that folds it away again, so the toggle could be a no-op while still marking the tab.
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
    /// Bring the document in line with the configuration the reader just picked.
    ///
    /// Read-only wants the window, nothing more; an editing configuration wants the whole file
    /// and says so, because that is the moment the reader chose to wait.
    /// Switch the active tab to `index` and remember the configuration that actually applies.
    ///
    /// Three ways in (the picker, the read-only banner, the `--cmd config` channel) and one
    /// implementation: a second copy is how a switch ends up refused in one place and honoured in
    /// another.
    pub(crate) fn switch_config(&mut self, index: usize) -> usize {
        let index = self.reload_for_config(index);
        // The side is a property of the configuration chosen, so the switch sets it: a render
        // configuration puts the tab on the view side, and storing it in the *edit* slot (what
        // the old caller did) made the next resolution reject it and fall back to 默认.
        self.mode = match CONFIGURES[index].aspect() {
            Aspect::Render => Mode::View,
            Aspect::Edit => Mode::Edit,
        };
        self.focus_editor = matches!(self.mode, Mode::Edit);
        self.render = None;
        if let Some(state) = self.state.get_mut(self.active) {
            // The side lives on the tab: `self.mode` is only the active tab's view of it, and a
            // report or a tab switch has to be able to ask each tab for its own.
            state.mode = self.mode;
            match CONFIGURES[index].aspect() {
                Aspect::Render => state.view_config = Some(index),
                Aspect::Edit => state.edit_config = Some(index),
            }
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
            // Only the cost is reported: the model reads the whole file by itself next frame
            // (`Doc::load`), so there is nothing to pre-load here.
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
            // With a mapping the read-only view still has the whole file's index, so the
            // warning would be describing a limitation that no longer exists.
            && !self
                .state
                .get(self.active)
                .is_some_and(|state| state.mapped.is_some())
        {
            hint = Some("只读视图：只保留已载入的窗口".to_owned());
        } // The model is rebuilt either way: its text just changed length, or its rules did.
        if let Some(state) = self.state.get_mut(self.active) {
            // A mapped model is kept when the target is read-only too: it *is* the file, and
            // dropping it made the viewer rebuild from the 64 KB window — a 150 MB tab showed
            // 553 lines after a configuration switch.
            let mapped = state.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_some());
            // Switching 只读 <-> 默认 must not move the reader: the caret is carried over and
            // restored when the rebuilt model appears (see `viewer_body`).
            // The *visible* position, not the byte: the rope holds LF and a mapping holds CRLF,
            // so a byte offset lands ~11k lines off on a 40 MB CRLF file.
            state.keep_caret = state.editor.as_ref().map(|doc| doc.line_col(doc.caret()));
            if !(mapped && read_only) {
                state.editor = None;
            }
            state.edit_pending = true;
        }
        if let Some(hint) = hint {
            self.notice_info(hint);
        }
        effective
    }

    /// Switch a big read-only tab to the configuration it would have opened with.
    ///
    /// The load happens one frame later, so the window is already on screen when the reader is
    /// waiting; the notice names the cost rather than hiding it.
    pub(crate) fn upgrade_large_tab(&mut self) {
        let index = self.active;
        let Some(target) = self.state.get_mut(index).and_then(|state| state.upgrade_to.take())
        else {
            return;
        };
        let Some(size) = self.tabs.get(index).map(|doc| doc.size()) else {
            return;
        };
        let plan = super::edit_budget::plan(size, false);
        self.switch_config(target);
        self.notice_info(format!(
            "已按{}载入整篇（{:.0} MB）· 需要保持只读请选只读",
            CONFIGURES[target].name(),
            size as f64 / 1_048_576.0
        ));
        let _ = plan;
    }

    /// Step to the next configuration this side can use, remembering the choice.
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
                state.edit_config = Some(next);
            } else {
                state.view_config = Some(next);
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
}
