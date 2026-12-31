//! Session restore and the crash snapshots that back it up.

use crate::i18n::{self, Val};
use crate::{App, CONFIGURES, Mode, Source, configure};

#[cfg(test)]
use super::session_line::format_session_line;
use super::session_line::{format_session_with_readonly, parse_session_line, session_readonly};

/// How many tabs one restore will open; see [`App::restore_session`].
const MAX_RESTORED: usize = 200;

impl App {
    /// Every file worth offering: the sidebar's cached listings plus open tabs.
    /// The tabs to reopen next time: path, mode, and the configuration of each side.
    pub(crate) fn session_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        // Restore reads the last line as the tab that was in front. Keep that promise here:
        // persistence used to write raw strip order, so clicking an earlier tab and quitting
        // reopened the last *opened* file instead of the active one.
        let mut order: Vec<usize> = (0..self.tabs.len()).collect();
        if let Some(position) = order.iter().position(|index| *index == self.active) {
            let active = order.remove(position);
            order.push(active);
        }
        for index in order {
            let doc = &self.tabs[index];
            let Source::Direct(path) = doc.source() else {
                continue;
            };
            let Some(state) = self.state.get(index) else {
                continue;
            };

            let edit = state
                .file
                .edit_config
                .map_or_else(String::new, |choice| configure(choice).name().to_owned());
            // One configuration per tab, so both columns carry it: the file's shape has a reader in
            // the field, and a session written by an older build still parses.
            // The mode is a per-window state ("may change this time"), not something a tab owns:
            // writing it down made every restored tab come back read-only when the last session
            // ended on a rendered one. The column stays so old files still parse.
            out.push(format_session_with_readonly(
                path,
                Mode::Edit,
                &edit,
                &edit,
                state.file.readonly == Some(true),
            ));
        }
        out
    }

    /// Reopen the tabs of the previous session, in order.
    ///
    /// A shell costs a path, a configuration and a place — not a byte of the file — so the old
    /// limit of sixteen was pure loss: a reader with twenty files open came back to sixteen of
    /// them and was never told. The cap now only guards a hand-edited session file, and anything
    /// dropped on the way (over the cap, no longer on disk) is said out loud.
    pub(crate) fn restore_session(&mut self) {
        let entries = self.settings.session.clone();
        let offered = entries.len();
        let parsed: Vec<_> = entries
            .iter()
            .take(MAX_RESTORED)
            .filter_map(|entry| {
                parse_session_line(entry).map(|line| (line, session_readonly(entry)))
            })
            .collect();
        let listed = parsed.len();
        let mut entries: Vec<_> =
            parsed.into_iter().filter(|((path, ..), _)| path.is_file()).collect();
        let missing = listed - entries.len();
        let over = offered - offered.min(MAX_RESTORED);
        let mut losses = Vec::new();
        if over > 0 {
            losses.push(i18n::tf(
                "session-over-limit",
                &[("over", Val::Num(over as f64)), ("max", Val::Num(MAX_RESTORED as f64))],
            ));
        }
        if missing > 0 {
            losses
                .push(i18n::tf("session-missing-files", &[("missing", Val::Num(missing as f64))]));
        }
        if !losses.is_empty() {
            self.notice_info(i18n::tf(
                "session-some-lost",
                &[
                    ("count", Val::Num((over + missing) as f64)),
                    ("list", Val::Str(losses.join(&i18n::t("list-sep")))),
                ],
            ));
        }
        // The tab that was in front is the last one the session recorded, and it comes back the
        // way a normal open comes back: read, read-only when it is big, filled in the background.
        // The rest are shells — a path, a configuration, a place, and not one byte read — until
        // the reader switches to them.
        let of = entries.len();
        let in_front = entries.pop();
        let mut restored = 0usize;
        for ((path, _mode, view, edit), readonly) in entries {
            self.add_shell(
                path,
                crate::configure::handler_by_name(&view),
                crate::configure::handler_by_name(&edit),
            );
            if readonly {
                if let Some(state) = self.state.get_mut(self.active) {
                    state.file.readonly = Some(true);
                }
                self.persist();
            }
            restored += 1;
        }
        if let Some(((path, _mode, view, edit), readonly)) = in_front {
            self.open(path);
            restored += 1;
            let index = self.active;
            if let Some(state) = self.state.get_mut(index) {
                state.file.mode = Mode::Edit;
                if readonly {
                    state.file.readonly = Some(true);
                    state.view.pending_load = None;
                }
            }
            if readonly {
                self.persist();
            }
            // Size first, then the recorded choice, and both through the one switch. A big file
            // keeps whatever `open` resolved: it is read-only for its first screen and reads
            // itself into the editor afterwards, and asking for the recorded 只读 here would
            // cancel that read — the tab then sat in 只读 for the rest of the session.
            let big = self.tabs.get(index).is_some_and(|doc| doc.size() >= crate::READ_ONLY_BYTES);
            let wanted = if big {
                None
            } else {
                crate::configure::handler_by_name(&edit)
                    .or_else(|| crate::configure::handler_by_name(&view))
            };
            if let Some(index) = wanted {
                self.switch_config(index);
            }
            // The place is asked for last: a configuration switch rebuilds the tab, and the
            // request would be overwritten by the empty model it leaves behind.
            self.land_where_left(index);
            // A restore is not a request to look at a rendered page: the tab comes back the way
            // an open would put it, so the reader can type without hunting for a switch. A
            // configuration that is written *through* its page still comes back as that page —
            // that is its face, not a read-only stand-in.
            let side = self.state.get(index).map_or(Mode::Edit, |state| {
                let choice = state.file.edit_config.or(state.file.view_config);
                let opens_editing = choice.is_none_or(|choice| configure(choice).opens_editing());
                if opens_editing { Mode::Edit } else { Mode::View }
            });
            self.set_mode(side);
        }
        // The tab that was active stays active.
        self.mode = self.state.get(self.active).map_or(Mode::Edit, |state| state.file.mode);
        // A startup trace, so a restore problem is readable from stderr.
        if std::env::var_os("SILENS_TIMING").is_some() {
            eprintln!("[session] restored {restored} of {of} tabs");
        }
    }
}

impl App {
    /// Each configuration's saved parameters, as the settings file spells them.
    ///
    /// Only values that differ from *this* configuration's own defaults are written. Writing all
    /// of them every time turned the file into a snapshot of the defaults, so a value the reader
    /// never touched — wrap, usually — came back as if they had chosen it. The baseline is the
    /// configuration's own defaults rather than one shared set, because a preview may start in a
    /// serif face while the editor starts in the monospace one.
    ///
    /// The line is `key=value` pairs so a knob added later needs no new format: the column switch
    /// a page offers would otherwise have had nowhere to live. Older builds wrote the positional
    /// `字体码,字号,折行`, which reads back through the same parser.
    pub(crate) fn typography_lines(&self) -> std::collections::BTreeMap<String, String> {
        let mut out = std::collections::BTreeMap::new();
        for (index, configure) in CONFIGURES.iter().enumerate() {
            let Some(values) = self.config_values.get(index) else {
                continue;
            };
            // Every declared template parameter persists here; `readonly` is per-file and
            // `helix` lives in the keyboard section, so neither belongs in this line.
            let declared: Vec<_> = configure
                .parameters()
                .into_iter()
                .filter(|parameter| {
                    parameter.key != crate::configure::READONLY_PARAMETER.key
                        && parameter.key != crate::configure::HELIX_PARAMETER.key
                })
                .collect();
            if let Some(line) = crate::configure::typography::saved_line(values, &declared) {
                out.insert(configure.name().to_owned(), line);
            }
        }
        out
    }
}
#[cfg(test)]
#[path = "session_tests.rs"]
mod session_tests;
