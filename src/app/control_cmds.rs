//! Executing control-channel commands against the live window.
//!
//! Every command answers in one line (or several tab-separated ones) and never panics: a
//! remote caller gets a diagnosis it can act on, not a broken window.

use crate::control::Command;
use crate::*;

impl App {
    /// Answer whatever arrived since the last frame.
    pub(crate) fn drain_control(&mut self) {
        let Some(server) = self.control.as_mut() else {
            return;
        };
        // Collect first, answer after: the reply needs `&mut self`, which the receiver borrow
        // would otherwise hold for the whole loop.
        let mut pending = Vec::new();
        while let Ok(request) = server.requests.try_recv() {
            pending.push(request);
        }
        for request in pending {
            let answer = self.answer(request.command);
            let _ = request.reply.send(answer);
        }
    }

    fn answer(&mut self, command: Command) -> String {
        match command {
            Command::Tabs => {
                let mut out = String::new();
                for (index, tab) in self.tabs.iter().enumerate() {
                    let dirty = self.state.get(index).is_some_and(|state| state.dirty);
                    // A `*` marks the active tab: without it a host cannot tell a tab switch
                    // from a dirty flag, and the MCP notifications would be guesses.
                    let mark = if index == self.active { "*" } else { "" };
                    // Each row describes its own tab; the active tab's answer for every row hid
                    // the mistake this column exists to show.
                    let mode = self.state.get(index).map_or(self.mode, |state| state.mode);
                    let config = CONFIGURES[self.resolved_config_for(index, mode)].name();
                    out.push_str(&format!(
                        "{mark}{index}\t{}\t{}\t{}\n",
                        if dirty { "dirty" } else { "clean" },
                        config,
                        match tab.source() {
                            Source::Direct(path) => path.display().to_string(),
                            _ => tab.name().to_owned(),
                        }
                    ));
                }
                // Always a first line: an empty answer is indistinguishable from a dead window.
                if out.is_empty() {
                    out.push_str("0\t没有打开的标签\n");
                }
                out
            }
            Command::Status => {
                let (left, right) = self.status_text();
                format!("{left}\t{right}\n")
            }
            Command::Open(path) => {
                self.open(path);
                format!("ok {} tabs\n", self.tabs.len())
            }
            Command::Goto(line) => {
                if self.tabs.is_empty() {
                    return "error: 没有打开的标签\n".to_owned();
                }
                self.jump_to_line(line);
                format!("ok line {line}\n")
            }
            Command::Find(query) => {
                if self.tabs.is_empty() {
                    return "error: 没有打开的标签\n".to_owned();
                }
                self.find.open = true;
                self.find.query = query.clone();
                self.find.deep = true;
                self.find.pending = None;
                self.find.searched = (usize::MAX, String::new(), false, false, 0);
                // A mapping is scanned by a worker. Waiting for it happens on the UI thread, so
                // it is capped: a big file answers with what it has and says it is still going.
                let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
                while self.current_matches().is_empty() && std::time::Instant::now() < deadline {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                let scanning = self.find.scan.as_ref().is_some_and(|scan| !scan.is_done())
                    || self.find.stepped.as_ref().is_some_and(|step| !step.is_done());
                let hits: Vec<(usize, usize)> = self.current_matches().to_vec();
                let mut out =
                    format!("matches\t{}{}\n", hits.len(), if scanning { "\t搜索中" } else { "" });
                let active = self.active;
                for (start, _) in hits.iter().take(50) {
                    if let Some(state) = self.state.get(active)
                        && let Some(doc) = state.editor.as_ref()
                    {
                        let (row, column) = doc.line_col(*start);
                        out.push_str(&format!("{}\t{}\n", row + 1, column));
                    }
                }
                out
            }
            Command::Select(start, end) => {
                let active = self.active;
                let Some(doc) = self.state.get_mut(active).and_then(|state| state.editor.as_mut())
                else {
                    return "error: 没有打开的标签\n".to_owned();
                };
                let end = end.min(doc.len());
                let start = start.min(end);
                doc.move_caret(start, false);
                doc.move_caret(end, true);
                format!("ok selected {start}..{end}\n")
            }
            Command::Insert(row, column, text) => {
                let active = self.active;
                let dirty = active;
                let Some(doc) = self.state.get_mut(active).and_then(|state| state.editor.as_mut())
                else {
                    return "error: 没有打开的标签\n".to_owned();
                };
                // A 1-based row, as `find` and `goto` report it.
                let offset = doc.index_of(row.saturating_sub(1), column);
                if doc.mapped_arc().is_some() {
                    return "error: 这个文件是只读的（大文件），不能用 insert\n".to_owned();
                }
                doc.replace_range(offset, offset, &text);
                let caret = doc.caret();
                if let Some(state) = self.state.get_mut(dirty) {
                    state.dirty = true;
                    state.edit_pending = true;
                }
                // Anything derived from the text is stale; the frame will notice the length
                // change, but the line index and the search must be told now.
                self.render = None;
                format!("ok inserted at {offset}, caret {caret}\n")
            }
            Command::Replace(query, text) => {
                let active = self.active;
                let Some(doc) = self.state.get_mut(active).and_then(|state| state.editor.as_mut())
                else {
                    return "error: 没有打开的标签\n".to_owned();
                };
                if doc.mapped_arc().is_some() {
                    return "error: 这个文件是只读的（大文件），不能用 replace\n".to_owned();
                }
                let hits = doc.find(&query, false);
                if hits.is_empty() {
                    return "ok replaced 0\n".to_owned();
                }
                let count = hits.len();
                // Back to front, so earlier offsets stay valid.
                for (start, end) in hits.iter().rev() {
                    doc.replace_range(*start, *end, &text);
                }
                if let Some(state) = self.state.get_mut(active) {
                    state.dirty = true;
                    state.edit_pending = true;
                }
                self.render = None;
                format!("ok replaced {count}\n")
            }
            Command::Config(name) => {
                let Some(index) = configure::by_name(&name) else {
                    return format!("error: 没有这个配置：{name}\n");
                };
                let index = self.switch_config(index);
                // Same memory the picker keeps: a choice made here is a choice made by the reader.
                if let Some(suffix) = self.active_suffix() {
                    self.settings.config_for.insert(suffix, CONFIGURES[index].name().to_owned());
                    self.settings.save();
                }
                format!("ok {}\n", CONFIGURES[index].name())
            }
            Command::Syntax(language) => {
                let Some(suffix) = self.active_suffix() else {
                    return "error: 这个标签没有后缀，无法指定语法\n".to_owned();
                };
                if language.is_empty() {
                    self.settings.syntax.remove(&suffix);
                } else {
                    self.settings.syntax.insert(suffix.clone(), language.clone());
                }
                self.settings.save();
                self.refresh_highlight();
                format!(
                    "ok {suffix} -> {}\n",
                    if language.is_empty() { "自动".to_owned() } else { language }
                )
            }
            Command::Outline => {
                let entries = self.active_outline();
                let mut out = format!("outline\t{}\n", entries.len());
                for entry in entries.iter().take(200) {
                    out.push_str(&format!(
                        "{}\t{}\t{}\n",
                        entry.line,
                        entry.kind.label(),
                        entry.text
                    ));
                }
                out
            }
            Command::OutlinePanel(open) => {
                self.outline_open = open;
                if open {
                    self.request_outline();
                }
                format!("ok outline {}\n", if open { "on" } else { "off" })
            }
            Command::Undo | Command::Redo => {
                // One implementation with the Ctrl+Z path, or the two drift and only one of
                // them re-derives the modified mark.
                let undo = matches!(command, Command::Undo);
                self.undo_in_model(undo);
                let caret = self
                    .state
                    .get(self.active)
                    .and_then(|state| state.editor.as_ref())
                    .map_or(0, |doc| doc.caret());
                let dirty = self.state.get(self.active).is_some_and(|state| state.dirty);
                format!(
                    "ok {} caret {caret} {}\n",
                    if undo { "undo" } else { "redo" },
                    if dirty { "dirty" } else { "clean" }
                )
            }
            Command::Typography(change) => {
                let index = self.resolved_config();
                if let Some((key, value)) = change {
                    // The configuration's parameter is the truth; nothing else is written. The
                    // keys are `'static` because the parameters are declared at compile time.
                    let key = match key.as_str() {
                        "size" => "size",
                        "wrap" => "wrap",
                        other => return format!("error: 没有这个参数：{other}\n"),
                    };
                    if let Some(values) = self.config_values.get_mut(index) {
                        values.insert(key, value);
                    }
                    self.typography_changed = true;
                    self.persist();
                    self.render = None;
                }
                let values = self.config_values.get(index).cloned().unwrap_or_default();
                let get = |key: &str| values.get(key).copied().unwrap_or(f32::NAN);
                format!(
                    "ok {} size {} wrap {}\n",
                    CONFIGURES[index].name(),
                    get("size"),
                    get("wrap")
                )
            }
            Command::Save => {
                // The save path can refuse once (an external change it has not been told about
                // yet); report its hint rather than a canned success.
                self.notice = None;
                self.save();
                // A failed save is a caller's failure too: reporting `ok` while the file was
                // untouched is how this stayed invisible for so long.
                let answer = super::notice::answer_for(self.notice.as_ref());
                if answer == "ok\n" { "ok saved\n".to_owned() } else { answer }
            }
            Command::Fold(line) => {
                let active = self.active;
                let Some(state) = self.state.get_mut(active) else {
                    return "error: 没有打开的标签\n".to_owned();
                };
                let Some(doc) = state.editor.as_mut() else {
                    return "error: 没有打开的标签\n".to_owned();
                };
                let row = match line {
                    Some(line) => line - 1,
                    None => doc.line_col(doc.caret()).0,
                };
                if row >= doc.line_count() {
                    return format!("error: 没有第 {} 行\n", row + 1);
                }
                state.folds.toggle(doc, row);
                self.render = None;
                format!(
                    "ok folds {} rows hidden {}\n",
                    state.folds.len(),
                    state.folds.hidden_total()
                )
            }
            Command::Unfold => {
                let Some(state) = self.state.get_mut(self.active) else {
                    return "error: 没有打开的标签\n".to_owned();
                };
                let closed = state.folds.len();
                state.folds.clear();
                self.render = None;
                format!("ok unfolded {closed}\n")
            }
            Command::Close => {
                if self.tabs.is_empty() {
                    return "error: 没有打开的标签\n".to_owned();
                }
                self.close(self.active);
                "ok closed\n".to_owned()
            }
            Command::Quit => {
                // The reply is sent by the caller; the window closes on the same frame.
                self.quit_requested = true;
                "ok bye\n".to_owned()
            }
            Command::Unknown(line) => format!("error: 不认识这条命令：{line}\n"),
        }
    }
}
