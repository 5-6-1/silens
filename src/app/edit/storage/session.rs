//! Session restore and the crash snapshots that back it up.

use crate::i18n::{self, Val};
use crate::{App, CONFIGURES, Mode, Source, configure};

use super::session_line::{format_session_line, parse_session_line};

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
            out.push(format_session_line(path, Mode::Edit, &edit, &edit));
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
            .filter_map(|entry| parse_session_line(entry))
            .collect();
        let listed = parsed.len();
        let mut entries: Vec<_> = parsed.into_iter().filter(|(path, ..)| path.is_file()).collect();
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
        for (path, _mode, view, edit) in entries {
            self.add_shell(
                path,
                crate::configure::handler_by_name(&view),
                crate::configure::handler_by_name(&edit),
            );
            restored += 1;
        }
        if let Some((path, _mode, view, edit)) = in_front {
            self.open(path);
            restored += 1;
            let index = self.active;
            if let Some(state) = self.state.get_mut(index) {
                state.file.mode = Mode::Edit;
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
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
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
            if let Some(line) =
                crate::configure::typography::saved_line(values, &configure.parameters())
            {
                out.insert(configure.name().to_owned(), line);
            }
        }
        out
    }
}
#[cfg(test)]
mod session_tests {
    use super::*;

    /// A session line written by a build that still recorded the mode must not make the tab
    /// read-only: the mode belongs to the window, so a restore always comes back editable.
    ///
    /// The side it comes back on is the configuration's own: `默认` edits, so it lands on the
    /// source.
    /// A tab whose file has gone is dropped, and the reader is told instead of counting silently.
    #[test]
    fn a_tab_whose_file_is_gone_is_reported() {
        let dir = std::env::temp_dir().join("silens-session-missing");
        std::fs::create_dir_all(&dir).expect("temp directory");
        let there = dir.join("there.txt");
        std::fs::write(&there, "body\n").expect("fixture");
        let gone = dir.join("gone.txt");
        let _ = std::fs::remove_file(&gone);
        let mut app = crate::App::new();
        app.settings.session = vec![
            format_session_line(&there, Mode::Edit, "", ""),
            format_session_line(&gone, Mode::Edit, "", ""),
        ];
        app.restore_session();
        assert_eq!(app.tabs.len(), 1, "only the file that is still there came back");
        let said = app.notice.as_ref().map(|notice| notice.text.clone()).unwrap_or_default();
        let expected = i18n::tf("session-missing-files", &[("missing", Val::Num(1.0))]);
        assert!(said.contains(&expected), "the loss is said out loud: {said:?}");
    }

    #[test]
    fn a_restored_tab_comes_back_editable() {
        let dir = std::env::temp_dir().join("silens-session-mode");
        std::fs::create_dir_all(&dir).expect("temp directory");
        let path = dir.join("back.txt");
        std::fs::write(&path, "plain body\n").expect("fixture");
        let mut app = crate::App::new();
        app.settings.session = vec![format_session_line(&path, Mode::View, "", "")];
        app.restore_session();
        assert_eq!(app.tabs.len(), 1, "the tab came back");
        assert_eq!(app.state[0].file.mode, Mode::Edit, "the tab is not read-only");
        assert_eq!(app.mode, Mode::Edit, "the window is not read-only");
        assert!(app.editable(), "a restored tab must take an edit");
    }

    /// A restored Markdown tab comes back as its page, still editable: the page is the face of
    /// that configuration, not a read-only stand-in.
    #[test]
    fn a_restored_page_comes_back_as_its_page() {
        let dir = std::env::temp_dir().join("silens-session-mode");
        std::fs::create_dir_all(&dir).expect("temp directory");
        let path = dir.join("restored-page.md");
        std::fs::write(&path, "# Head\n\nbody\n").expect("fixture");
        let mut app = crate::App::new();
        app.settings.session = vec![format_session_line(&path, Mode::View, "Markdown", "Markdown")];
        app.restore_session();
        assert_eq!(app.tabs.len(), 1, "the tab came back");
        assert_eq!(app.mode, Mode::View, "the page, not the source");
        assert_eq!(
            app.state[0].file.edit_config,
            crate::configure::by_name("Markdown"),
            "the tab is still edited as Markdown (got {:?})",
            app.state[0].file.edit_config
        );
        // Turned over, the same tab is the source and takes a keystroke: opening on the page
        // costs nothing in editability.
        app.set_mode(Mode::Edit);
        assert!(app.editable(), "a restored page is still edited as a text");
    }

    /// Choosing a configuration says what the tab is, not that it is finished with.
    ///
    /// `默认` is the case: it edits, so a switch to it lands on the editing side. A configuration
    /// that opens turned over — Markdown shows its page first — is still editable, and its own
    /// case pins that side.
    #[test]
    fn choosing_a_configuration_leaves_the_tab_editable() {
        let dir = std::env::temp_dir().join("silens-session-mode");
        std::fs::create_dir_all(&dir).expect("temp directory");
        let path = dir.join("switch.txt");
        std::fs::write(&path, "plain words\n").expect("fixture");
        let mut app = crate::App::new();
        app.open(path);
        let plain = crate::configure::by_name("默认").expect("the plain configuration");
        app.switch_config(plain);
        assert_eq!(
            app.mode,
            Mode::Edit,
            "choosing an editable configuration must not make the tab read-only"
        );
        assert!(app.editable(), "the reader can still type after a switch");
    }

    /// Opening a page from the sidebar is the same question as restoring one.
    ///
    /// The directory path used to force the edit side, so a markdown file the strip called
    /// `Markdown` came up as its source; the side belongs to the configuration, not to the door
    /// the file came through.
    #[test]
    fn a_file_opened_from_the_directory_comes_up_as_its_page() {
        let dir = std::env::temp_dir().join("silens-open-side");
        std::fs::create_dir_all(&dir).expect("temp directory");
        let path = dir.join("opened-page.md");
        std::fs::write(&path, "# Head\n\nbody\n").expect("fixture");
        let mut app = crate::App::new();
        app.settings.config_for.insert("md".to_owned(), "Markdown".to_owned());
        app.open(path);
        assert_eq!(app.mode, Mode::View, "the page, not the source");
        assert_eq!(
            app.state[0].file.edit_config,
            crate::configure::by_name("Markdown"),
            "the tab is edited as Markdown (got {:?})",
            app.state[0].file.edit_config
        );
    }

    /// The settings file must start empty of typography: nothing was changed yet.
    #[test]
    fn an_untouched_install_writes_no_typography() {
        let app = crate::App::new();
        assert!(
            app.typography_lines().is_empty(),
            "a fresh window wrote {:?}",
            app.typography_lines()
        );
    }

    /// Changing one configuration writes that one and only that one.
    #[test]
    fn only_the_configuration_that_changed_is_written() {
        let mut app = crate::App::new();
        app.set_parameter("size", 16.0);
        let written = app.typography_lines();
        assert_eq!(written.len(), 1, "wrote {written:?}");
        let (name, value) = written.iter().next().expect("one entry");
        assert_eq!(name, configure(app.resolved_config()).name());
        // Only what changed is written, and it says which knob it was: adding one later does not
        // need a new format or a positional guess about which slot it sits in.
        assert_eq!(value, "size=16");
    }

    /// Wrapping is the window's, so it is not written into a configuration's line at all.
    #[test]
    fn wrapping_is_not_written_into_a_configurations_line() {
        let mut app = crate::App::new();
        app.set_parameter("wrap", 1.0);
        let written = app.typography_lines();
        for (name, value) in &written {
            assert!(!value.contains("wrap"), "{name} wrote {value}");
        }
    }

    #[test]
    fn the_active_tab_is_recorded_last_and_restored_in_front() {
        let dir =
            std::env::temp_dir().join(format!("silens-session-active-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp directory");
        let paths: Vec<_> = ["plain.txt", "goto.txt", "find.txt"]
            .into_iter()
            .map(|name| {
                std::fs::write(dir.join(name), name).expect("temp file");
                dir.join(name)
            })
            .collect();
        let mut app = App::new();
        for path in &paths {
            app.open(path.clone());
        }
        app.activate(1);
        let lines = app.session_lines();
        assert!(lines.last().is_some_and(|line| line.contains("goto.txt")), "{lines:?}");
        let mut next = App::new();
        next.settings.session = lines;
        next.restore_session();
        assert!(
            matches!(next.tabs[next.active].source(), Source::Direct(path) if path == &paths[1]),
            "the tab that was in front before quitting must still be in front"
        );
    }
}
