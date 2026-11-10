//! The status strip: position, file facts, and the two clickable pills.

use crate::configure::Aspect;
use crate::{App, CONFIGURES, Data, Mode};

impl App {
    /// Left and right halves of the status bar: position on the left, file facts
    /// pinned to the right edge.
    pub(crate) fn status_text(&self) -> (String, String) {
        if let Some(message) = &self.hint {
            return (message.clone(), String::new());
        }
        let Some(doc) = self.tabs.get(self.active) else {
            return ("就绪".to_owned(), String::new());
        };
        let Some(state) = self.state.get(self.active) else {
            return (String::new(), String::new());
        };
        // The caret used to be read from a cached `(line, column)` that nothing wrote, so the
        // position read `0:0` no matter where the caret was. The model is the truth here too.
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

    /// Switch the buffer between LF and CRLF, marking it modified: the file on disk
    /// keeps whatever it had until the reader saves.
    pub(crate) fn toggle_line_endings(&mut self) {
        let to_crlf = !self.active_uses_crlf();
        // A roped document owns the whole file: convert that, not the loaded window.
        let index = self.active;
        if let Some(model) = self.state.get_mut(index).and_then(|state| state.editor.as_mut()) {
            let text = model.text().into_owned();
            let converted = convert_line_endings(&text, to_crlf);
            if converted != text {
                model.replace_range(0, text.chars().count(), &converted);
                if let Some(state) = self.state.get_mut(index) {
                    state.dirty = true;
                }
            }
            if let Some(doc) = self.tabs.get_mut(index)
                && let Data::Text(data) = doc.data_mut()
            {
                data.crlf = to_crlf;
            }
            self.hint = Some(if to_crlf {
                "换行符：CRLF（保存后生效）".to_owned()
            } else {
                "换行符：LF（保存后生效）".to_owned()
            });
            return;
        }
        let Some(doc) = self.tabs.get_mut(self.active) else {
            return;
        };
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        let converted = convert_line_endings(&text.text, to_crlf);
        if converted == text.text {
            return;
        }
        text.text = converted;
        text.crlf = to_crlf;
        text.rebuild_lines();
        let index = self.active;
        if let Some(state) = self.state.get_mut(index) {
            state.dirty = true;
        }
        self.hint = Some(if to_crlf {
            "换行符：CRLF（保存后生效）".to_owned()
        } else {
            "换行符：LF（保存后生效）".to_owned()
        });
    }

    /// Bring the document in line with the configuration the reader just picked.
    ///
    /// Read-only wants the window, nothing more; an editing configuration wants the whole file
    /// and says so, because that is the moment the reader chose to wait.
    pub(crate) fn reload_for_config(&mut self, index: usize) {
        let read_only = CONFIGURES[index].read_only();
        let editing = CONFIGURES[index].aspect() == Aspect::Edit;
        let mut hint = None;
        if editing && !read_only {
            if let Some(doc) = self.tabs.get_mut(self.active) {
                let size = doc.size();
                let whole = matches!(doc.data(), Data::Text(text) if text.eof);
                let megabytes = size as f64 / 1_048_576.0;
                if !whole && size <= crate::MAX_LOADED_BYTES {
                    let _ = doc.load_text_window(0, crate::MAX_LOADED_BYTES as usize);
                    hint = Some(format!("已可编辑（整篇载入 {megabytes:.1} MB）"));
                } else if !whole {
                    hint = Some(format!(
                        "已可编辑（文件 {megabytes:.0} MB 超过内存护栏，只载入窗口）"
                    ));
                }
            }
        } else if read_only
            && !self
                .tabs
                .get(self.active)
                .is_some_and(|doc| matches!(doc.data(), Data::Text(text) if text.eof))
        {
            hint = Some("只读视图：只保留已载入的窗口".to_owned());
        }
        // The model is rebuilt either way: its text just changed length, or its rules did.
        if let Some(state) = self.state.get_mut(self.active) {
            state.editor = None;
            state.edit_pending = true;
        }
        if let Some(hint) = hint {
            self.hint = Some(hint);
        }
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
        self.hint = Some(format!("配置：{}", CONFIGURES[next].name()));
    }
}

/// Rewrite every line ending to `crlf` or `lf`, leaving lone carriage returns
/// that are not part of a pair untouched.
fn convert_line_endings(text: &str, crlf: bool) -> String {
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
