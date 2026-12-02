//! Session restore and the crash snapshots that back it up.

use crate::{App, CONFIGURES, Mode, Source};

use super::session_line::{format_session_line, parse_session_line};

/// How many tabs one restore will open; see [`App::restore_session`].
const MAX_RESTORED: usize = 200;

impl App {
    /// Every file worth offering: the sidebar's cached listings plus open tabs.
    /// The tabs to reopen next time: path, mode, and the configuration of each side.
    pub(crate) fn session_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (index, doc) in self.tabs.iter().enumerate() {
            let Source::Direct(path) = doc.source() else {
                continue;
            };
            let Some(state) = self.state.get(index) else {
                continue;
            };

            let edit = state
                .file
                .edit_config
                .map_or_else(String::new, |choice| CONFIGURES[choice].name().to_owned());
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
            losses.push(format!("{over} 个标签超出 {MAX_RESTORED} 的上限"));
        }
        if missing > 0 {
            losses.push(format!("{missing} 个标签的文件已经不在了"));
        }
        if !losses.is_empty() {
            self.notice_info(format!(
                "上次的会话少了 {} 个标签：{}",
                over + missing,
                losses.join("，")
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
                crate::configure::by_name(&view),
                crate::configure::by_name(&edit),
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
                crate::configure::by_name(&edit).or_else(|| crate::configure::by_name(&view))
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
                let opens_editing = choice.is_none_or(|choice| CONFIGURES[choice].opens_editing());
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
    /// Each configuration's typography as `字体码,字号,折行`, for the settings file.
    ///
    /// Only a configuration that was actually changed is written. Writing all seven every time
    /// turned the file into a full snapshot of the defaults, so a value the reader never touched
    /// — wrap, usually — came back as if they had chosen it.
    pub(crate) fn typography_lines(&self) -> std::collections::BTreeMap<String, String> {
        let mut out = std::collections::BTreeMap::new();
        for (index, configure) in CONFIGURES.iter().enumerate() {
            let Some(values) = self.config_values.get(index) else {
                continue;
            };
            // The baseline is *this* configuration's own defaults: a preview may start in a
            // serif face while the editor starts in the monospace one, and comparing every
            // file type against a single set of numbers would write down a choice the
            // reader never made.
            let parameters = configure.parameters();
            let default_of = |key: &str| {
                parameters
                    .iter()
                    .find(|parameter| parameter.key == key)
                    .map_or(0.0, |parameter| parameter.default)
            };
            let (default_font, default_size, default_wrap) =
                (default_of("font"), default_of("size"), default_of("wrap"));
            let font = values.get("font").copied().unwrap_or(default_font);
            let size = values.get("size").copied().unwrap_or(default_size);
            let wrap = values.get("wrap").copied().unwrap_or(default_wrap);
            if font == default_font && size == default_size && wrap == default_wrap {
                continue;
            }
            out.insert(configure.name().to_owned(), format!("{font},{size},{wrap}"));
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
        let dir = std::env::temp_dir().join("just-open-session-missing");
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
        assert!(said.contains("1 个标签"), "the loss is said out loud: {said:?}");
    }

    #[test]
    fn a_restored_tab_comes_back_editable() {
        let dir = std::env::temp_dir().join("just-open-session-mode");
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
        let dir = std::env::temp_dir().join("just-open-session-mode");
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
        let dir = std::env::temp_dir().join("just-open-session-mode");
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
        let dir = std::env::temp_dir().join("just-open-open-side");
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
        assert_eq!(name, CONFIGURES[app.resolved_config()].name());
        assert_eq!(value, "0,16,0");
    }

    /// Wrapping is a choice, and a choice is written even when it is the only change.
    #[test]
    fn wrapping_on_is_a_choice_worth_writing() {
        let mut app = crate::App::new();
        app.set_parameter("wrap", 1.0);
        let written = app.typography_lines();
        let (_, value) = written.iter().next().expect("one entry");
        assert_eq!(value, "0,13,1");
    }
}
