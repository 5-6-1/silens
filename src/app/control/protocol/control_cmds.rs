//! Executing control-channel commands against the live window.
//!
//! A query is answered from the live window right here; anything that changes it is an
//! [`super::op::Op`] and runs through [`App::run`], which is the same door the menu knocks on.
//! Every command answers in one line (or several tab-separated ones) and never panics: a remote
//! caller gets a diagnosis it can act on, not a broken window.

use crate::control::Command;
use crate::*;

impl App {
    /// The language-service state a caller can check without reading pixels: whether the
    /// feature is on, which servers are up, what diagnostics the active file holds, and the
    /// popup waiting for an answer. One tab-separated record per line.
    fn lsp_text(&self) -> String {
        fn flat(text: &str) -> String {
            text.replace(['\r', '\n', '\t'], " ")
        }
        fn escaped(text: &str) -> String {
            text.replace('\\', "\\\\")
                .replace('\r', "\\r")
                .replace('\n', "\\n")
                .replace('\t', "\\t")
        }
        let mut out = format!("enabled\t{}\n", self.lsp.config.enabled);
        for client in &self.lsp.clients {
            out.push_str(&format!(
                "server\t{:?}\t{}\t{}\t{}\t{}\n",
                client.status,
                client.language,
                client.command,
                client.root.display(),
                flat(&client.message),
            ));
        }
        for failure in &self.lsp.failed_starts {
            out.push_str(&format!(
                "failed\t{}\t{}\t{}\t{}\n",
                failure.root.display(),
                failure.language,
                failure.command,
                flat(&failure.message),
            ));
        }
        if let Some(path) = self.file_path_of(self.active)
            && let Some(list) = self.lsp.diagnostics.get(&path)
        {
            for item in list {
                out.push_str(&format!(
                    "activity\t{}\t{}\t{}\n",
                    item.line + 1,
                    item.severity,
                    flat(&item.message),
                ));
            }
        }
        if let Some(popup) = self.lsp_session().and_then(|session| session.popup.as_ref()) {
            out.push_str(&format!(
                "popup\t{:?}\t{}\t{}\t{}\n",
                popup.kind,
                popup.items.len(),
                flat(&popup.text),
                popup.selected,
            ));
            for item in &popup.items {
                let selection = item.selection.map_or("-".to_owned(), |(a, b)| format!("{a}..{b}"));
                out.push_str(&format!(
                    "popup_item\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    flat(&item.label),
                    flat(&item.detail),
                    escaped(&item.insert),
                    selection,
                    item.resolved,
                    item.additional_edits.len(),
                    flat(&item.documentation),
                ));
            }
        }
        if let Some(notice) = &self.lsp.notice {
            out.push_str(&format!("notice\t{}\t{}\n", notice.error, flat(&notice.text)));
        }
        if let Some(signature) = self.lsp_session().and_then(|session| session.signature.as_ref())
            && let Some(active) = signature.signatures.get(signature.active_signature)
        {
            out.push_str(&format!(
                "signature\t{}\t{}\t{}\n",
                signature.active_signature,
                signature.signatures.len(),
                flat(&active.label),
            ));
        }
        if let Some(path) = self.file_path_of(self.active)
            && let Some(hints) = self.lsp.inlay.get(&path)
        {
            for hint in hints {
                out.push_str(&format!(
                    "inlay\t{}\t{}\t{}\t{}\t{}\n",
                    hint.byte,
                    flat(&hint.text),
                    hint.kind,
                    hint.padding_left,
                    hint.padding_right,
                ));
            }
        }
        out
    }

    /// What the find bar is holding, as the rows a caller can parse.
    ///
    /// Shared by `find` (which starts a search first) and `matches` (which only asks), so a host
    /// that subscribed to the search can ask again while a long scan is still walking.
    fn matches_text(&mut self) -> String {
        if self.tabs.is_empty() {
            return "error: no open tab\n".to_owned();
        }
        let scanning = self.find.scan.as_ref().is_some_and(|scan| !scan.is_done())
            || self.find.stepped.as_ref().is_some_and(|step| !step.is_done());
        let hits: Vec<(usize, usize)> = self.current_matches().to_vec();
        let mut out =
            format!("matches\t{}{}\n", hits.len(), if scanning { "\tsearching" } else { "" });
        let active = self.active;
        for (start, _) in hits.iter().take(50) {
            if let Some(state) = self.state.get(active)
                && let Some(doc) = state.edit.editor.as_ref()
            {
                let (row, column) = doc.line_col(*start);
                out.push_str(&format!("{}\t{}\n", row + 1, column));
            }
        }
        out
    }

    /// Answer whatever arrived since the last frame, and say whether anything did.
    ///
    /// The caller has to ask for a repaint when the answer is yes: a command arrives on the
    /// server's thread and moves the caret, and without the repaint the window keeps showing the
    /// pixels from before it — a jump to byte 524 287 700 looked like nothing had happened.
    pub(crate) fn drain_control(&mut self) -> bool {
        let Some(server) = self.control.as_mut() else {
            return false;
        };
        // Collect first, answer after: the reply needs `&mut self`, which the receiver borrow
        // would otherwise hold for the whole loop.
        let mut pending = Vec::new();
        while let Ok(request) = server.requests.try_recv() {
            pending.push(request);
        }
        let answered = !pending.is_empty();
        for request in pending {
            let started = std::time::Instant::now();
            let answer = self.answer(request.command);
            let _ = request.reply.send(answer);
            crate::timing(&format!("control answered in {} ms", started.elapsed().as_millis()));
        }
        answered
    }

    fn answer(&mut self, command: Command) -> String {
        match command {
            // The window as the last frame drew it: visible rows, what is selected, where the
            // cursors are. A drawing bug is a `view` away from being a failing test.
            Command::View => {
                // A tab that is not text has no frame worth handing back. The old answer
                // repeated whatever the last text tab had drawn, which read as success (#C2).
                if self.tabs.get(self.active).is_none() {
                    "error: no open tab\n".to_owned()
                } else if !self.active_has_text() {
                    "error: this tab is not text, so view has nothing to show; use tabs or status to see what it is\n"
                        .to_owned()
                } else {
                    self.view_report()
                }
            }
            Command::Tabs => {
                let mut out = String::new();
                for (index, tab) in self.tabs.iter().enumerate() {
                    let dirty = self.state.get(index).is_some_and(|state| state.edit.dirty);
                    // A `*` marks the active tab: without it a host cannot tell a tab switch
                    // from a dirty flag, and the MCP notifications would be guesses.
                    let mark = if index == self.active { "*" } else { "" };
                    // Each row describes its own tab; the active tab's answer for every row hid
                    // the mistake this column exists to show.
                    let config =
                        crate::configure::configure(self.resolved_config_for(index)).name();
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
                    out.push_str("0\tno open tab\n");
                }
                out
            }
            Command::Status => self.status_row(),
            Command::History(count) => {
                // Newest first, and the same list the panel draws: one source for both readers.
                let limit = count.unwrap_or(20);
                let mut out = String::new();
                for entry in self.notices.newest_first().take(limit) {
                    let level = match entry.level {
                        crate::app::notice::Level::Error => "error",
                        crate::app::notice::Level::Info => "info",
                    };
                    out.push_str(&format!("{level}\t{}\n", entry.text));
                }
                if out.is_empty() {
                    out.push_str("0\tno messages yet\n");
                }
                out
            }
            // The effective text, layers included: a host asking what the window is doing should
            // see the values in force, not just the reader's own half of them.
            Command::Settings => {
                // The effective text, plus the one fact the render leaves out: which of these
                // values a mounted layer supplied (#C17). Written as comments so a `key = value`
                // line still parses.
                let mut out = self.settings.render_effective();
                if !self.settings.sources.is_empty() {
                    out.push_str("\n# from presets:\n");
                    for (key, from) in &self.settings.sources {
                        out.push_str(&format!("# {key} from {from}\n"));
                    }
                }
                out
            }
            Command::Profiles => self.profiles_text(),
            // The colours in force, one `name\t#rrggbb` per line. A name read here is safe to
            // write into a pack file unchanged: both sides read the one table (`theme::fields`).
            Command::Theme(name) => match name {
                Some(name) => match crate::theme::fields::get(crate::theme::active(), &name) {
                    Some(colour) => format!("{name}\t{}\n", hex(colour)),
                    None => format!("error: no such colour: {name}; run `theme` for the list\n"),
                },
                None => {
                    let mut out = String::new();
                    for (key, colour) in crate::theme::fields::entries(crate::theme::active()) {
                        out.push_str(&format!("{key}\t{}\n", hex(colour)));
                    }
                    out
                }
            },
            // The icon set by name: the list an icon cannot be drawn without being on.
            Command::Icons => {
                let mut out = format!("icons\t{}\n", crate::app::ui::icons_names::ALL.len());
                for glyph in crate::app::ui::icons_names::ALL {
                    out.push_str(glyph.name());
                    out.push('\n');
                }
                out
            }
            Command::Syntaxes => crate::syntax_packs::report(),
            Command::Packs => crate::pack::report(),
            Command::Lsp => self.lsp_text(),
            Command::Read(from, to) => self.read_lines(from, to),
            // A value a profile supplied says so, after a tab: the first field is still the value,
            // so a script that splits on whitespace keeps working.
            Command::SettingsGet(key) => match self.settings.get(&key) {
                Some(value) => match self.settings.sources.get(&key) {
                    Some(from) => format!("{value}\t{from}\n"),
                    None => format!("{value}\n"),
                },
                None => format!("error: no such setting: {key}\n"),
            },
            Command::Find(query) => {
                if self.tabs.is_empty() {
                    return "error: no open tab\n".to_owned();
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
                self.matches_text()
            }
            Command::Matches => self.matches_text(),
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
            Command::Usage(text) => format!("error: {text}\n"),
            Command::Unknown(line) => format!("error: unknown command: {line}\n"),
            // Typing is not a state change: the keys are queued and fed one per frame, so a key
            // that opens a prompt has its next key land in the next frame, like a reader's.
            Command::Keys(spec) => match super::control_keys::parse(&spec) {
                Ok(events) => {
                    self.pending_keys.extend(events);
                    format!("ok\t{}\n", self.pending_keys.len())
                }
                Err(message) => format!("error: {message}\n"),
            },
            // Everything else changes the window, and it changes it where the menu does.
            other => match super::op::Op::from_command(&other) {
                Some(op) => self.run(op).to_line(),
                None => format!("error: {other:?} gave no reply\n"),
            },
        }
    }
}

/// `#rrggbb`, or `#rrggbbaa` when the colour is not opaque — the shape a pack file takes.
fn hex(colour: egui::Color32) -> String {
    let [r, g, b, a] = colour.to_array();
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}
