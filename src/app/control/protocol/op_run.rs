//! Running an [`Op`]: the one place a state-changing intent touches the window.

use super::op::{Op, Reply};
use crate::*;

/// A layer command answers with a line; a line that starts with `error: ` is a failure.
fn layer_reply(answer: String) -> Reply {
    match answer.trim_end().strip_prefix("error: ") {
        Some(reason) => Reply::error(reason.to_owned()),
        None => Reply::ok(answer.trim_end().to_owned()),
    }
}

/// A pack command already knows whether it worked, so its result maps straight onto a reply.
fn pack_reply(result: Result<String, String>) -> Reply {
    match result {
        Ok(text) => Reply::ok(text),
        Err(text) => Reply::error(text),
    }
}

impl App {
    /// How many lines the active tab has, so `goto` can say when it could not go there.
    fn active_rows(&self) -> Option<usize> {
        let doc = self.tabs.get(self.active)?;
        let state = self.state.get(self.active)?;
        if state.file.binary == Some(true) {
            return None;
        }
        let Data::Text(text) = doc.data() else {
            return None;
        };
        // The model may hold the whole file; the window's count is only the loaded part.
        Some(state.edit.editor.as_ref().map_or_else(|| text.line_count(), |doc| doc.line_count()))
    }

    /// Do what the op asks, and say what happened. Every adapter (menu, `--cmd`, MCP) comes here.
    pub(crate) fn run(&mut self, op: Op) -> Reply {
        match op {
            Op::Open(path) => {
                // Opening something that is not there used to answer `ok` and leave an empty tab:
                // a caller could not tell a typo from a file, and the tab list said 4 where the
                // reader had 3. A path that does not exist did not open.
                if !path.exists() {
                    return Reply::error(format!("no such file: {}", path.display()));
                }
                self.open(path);
                Reply::ok(format!("{} tabs", self.tabs.len()))
            }
            Op::Goto(line) => {
                if self.tabs.is_empty() {
                    return Reply::error("no open tab");
                }
                // A line past the end used to be echoed back as if the window had gone there:
                // `goto 99999` answered `line 99999` and moved to the last line (#C4). Say what
                // was actually done.
                let Some(rows) = self.active_rows() else {
                    return Reply::error("this tab has no line numbers, so goto has nowhere to go");
                };
                let target = line.clamp(1, rows.max(1));
                self.jump_to_line(target);
                if target == line {
                    Reply::ok(format!("line {target}"))
                } else {
                    Reply::ok(format!("line {target} ({line} is outside 1–{rows})"))
                }
            }
            Op::Select { start, end } => self.op_select(start, end),
            Op::Insert { row, column, text } => self.op_insert(row, column, &text),
            Op::Replace { query, text } => self.op_replace(&query, &text),
            Op::Config(name) => self.op_config(&name),
            Op::Syntax(language) => self.op_syntax(&language),
            Op::OutlinePanel(open) => {
                self.outline_open = open;
                if open {
                    self.request_outline();
                }
                Reply::ok(format!("outline {}", if open { "on" } else { "off" }))
            }
            Op::Typography(change) => self.op_typography(change),
            Op::Save => self.op_save(),
            Op::Fold(line) => self.op_fold(line),
            Op::Unfold => self.op_unfold(),
            Op::Tab(index) => self.op_tab(index),
            op @ (Op::Undo | Op::Redo) => self.op_undo(matches!(op, Op::Undo)),
            Op::Lang(code) => self.op_lang(&code),
            Op::SettingsSet { key, value } => self.op_setting(&key, &value),
            Op::Attach(name) => layer_reply(self.attach(&name)),
            Op::Detach(name) => layer_reply(self.detach(&name)),
            Op::Remove(name) => layer_reply(self.remove(&name)),
            Op::PackImport(path) => pack_reply(crate::pack::import(std::path::Path::new(&path))),
            Op::PackExport(name, path) => {
                pack_reply(crate::pack::export(&name, std::path::Path::new(&path)))
            }
            Op::PackRemove(name) => pack_reply(crate::pack::remove(&name)),
            Op::Close => {
                if self.tabs.is_empty() {
                    return Reply::error("no open tab");
                }
                // A caller on the control channel cannot answer the window's
                // "unsaved changes" card, so the only honest reply is a refusal: the old code
                // closed the tab and threw the unsaved text away, which is the one thing a
                // file viewer must never do quietly.
                if self.state.get(self.active).is_some_and(|state| state.edit.dirty) {
                    return Reply::error("this tab has unsaved changes; save before closing");
                }
                self.close(self.active);
                Reply::ok("closed")
            }
            Op::Quit => {
                self.quit_requested = true;
                Reply::ok("bye")
            }
        }
    }
}

#[cfg(test)]
#[path = "op_safety_tests.rs"]
mod tests;
