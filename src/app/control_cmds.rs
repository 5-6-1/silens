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
                let config = CONFIGURES[self.resolved_config()].name();
                for (index, tab) in self.tabs.iter().enumerate() {
                    let dirty = self.state.get(index).is_some_and(|state| state.dirty);
                    out.push_str(&format!(
                        "{index}\t{}\t{}\t{}\n",
                        if dirty { "dirty" } else { "clean" },
                        config,
                        match tab.source() {
                            Source::Direct(path) => path.display().to_string(),
                            _ => tab.name().to_owned(),
                        }
                    ));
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
                let hits = self.current_matches().len();
                if hits == 0 {
                    // A mapping is scanned by a worker: give it a moment before saying none.
                    for _ in 0..200 {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                        if !self.current_matches().is_empty() {
                            break;
                        }
                    }
                }
                let hits: Vec<(usize, usize)> = self.current_matches().to_vec();
                let mut out = format!("matches\t{}\n", hits.len());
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
            Command::Save => {
                self.save();
                "ok saved\n".to_owned()
            }
            Command::Close => {
                if self.tabs.is_empty() {
                    return "error: 没有打开的标签\n".to_owned();
                }
                self.close(self.active);
                "ok closed\n".to_owned()
            }
            Command::Unknown(line) => format!("error: 不认识这条命令：{line}\n"),
        }
    }
}
