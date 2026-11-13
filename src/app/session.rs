//! Session restore and the crash snapshots that back it up.

use crate::{App, CONFIGURES, Data, Document, Mode, Source, TabState, text_hash};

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

            let view = state
                .file
                .view_config
                .map_or_else(String::new, |choice| CONFIGURES[choice].name().to_owned());
            let edit = state
                .file
                .edit_config
                .map_or_else(String::new, |choice| CONFIGURES[choice].name().to_owned());
            out.push(format_session_line(path, state.file.mode, &view, &edit));
        }
        out
    }

    /// Reopen the tabs of the previous session, in order.
    pub(crate) fn restore_session(&mut self) {
        let entries = self.settings.session.clone();
        let mut restored = 0usize;
        for entry in entries.iter().take(16) {
            let Some((path, mode, view, edit)) = parse_session_line(entry) else {
                continue;
            };
            if !path.is_file() {
                continue;
            }
            self.open(path);
            restored += 1;
            let index = self.active;
            if let Some(state) = self.state.get_mut(index) {
                state.file.mode = mode;
            }
            // Size first, then the recorded choice, and both through the one switch: a 150 MB
            // file that was 默认 when the app quit must come back read-only.
            let big = self.tabs.get(index).is_some_and(|doc| doc.size() >= crate::READ_ONLY_BYTES);
            let wanted = if big {
                Some(crate::configure::READ_ONLY_CONFIG)
            } else if matches!(mode, Mode::View) {
                crate::configure::by_name(&view).or_else(|| crate::configure::by_name(&edit))
            } else {
                crate::configure::by_name(&edit).or_else(|| crate::configure::by_name(&view))
            };
            if let Some(index) = wanted {
                self.switch_config(index);
            }
            // The place is asked for last: a configuration switch rebuilds the tab, and the
            // request would be overwritten by the empty model it leaves behind.
            self.land_where_left(index);
        }
        // The tab that was active stays active.
        self.mode = self.state.get(self.active).map_or(Mode::Edit, |state| state.file.mode);
        // A startup trace, so a restore problem is readable from stderr.
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[session] restored {restored} of {} tabs", entries.len());
        }
    }

    /// Every twenty seconds, write the dirty buffers next to the settings. A crash
    /// then costs at most twenty seconds of typing.
    pub(crate) fn snapshot_dirty(&mut self) {
        if let Some(last) = self.last_recovery
            && last.elapsed().as_secs() < 20
        {
            return;
        }
        self.last_recovery = Some(std::time::Instant::now());
        let Some(dir) = recovery_dir() else {
            return;
        };
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let mut keep: Vec<String> = Vec::new();
        for (index, doc) in self.tabs.iter().enumerate() {
            if !self.state.get(index).is_some_and(|state| state.edit.dirty) {
                continue;
            }
            // A recovered tab must not create another recovery: that is how
            // "恢复：恢复：…" appeared.
            if doc.name().starts_with("恢复") {
                continue;
            }
            let Data::Text(text) = doc.data() else {
                continue;
            };
            let key = format!("{:016x}", text_hash(doc.name()));
            let body = dir.join(format!("{key}.txt"));
            let meta = dir.join(format!("{key}.meta"));
            if std::fs::write(&body, &text.text).is_ok() {
                let _ = std::fs::write(&meta, doc.name());
                keep.push(key);
            }
        }
        // Forget snapshots of tabs that are clean again.
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.filter_map(Result::ok) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if let Some(key) = name.split('.').next()
                    && !keep.iter().any(|kept| kept == key)
                {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
    }

    /// Tabs left behind by a crash, as unsaved buffers the reader can keep.
    /// Delete the snapshot of a document, so a discarded change is not offered again.
    pub(crate) fn forget_snapshot(&self, name: &str) {
        let Some(dir) = recovery_dir() else {
            return;
        };
        let key = format!("{:016x}", text_hash(name));
        let _ = std::fs::remove_file(dir.join(format!("{key}.txt")));
        let _ = std::fs::remove_file(dir.join(format!("{key}.meta")));
    }

    pub(crate) fn restore_recovery(&mut self) {
        let Some(dir) = recovery_dir() else {
            return;
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().is_some_and(|extension| extension == "meta") {
                continue;
            }
            let Ok(body) = std::fs::read_to_string(&path) else {
                continue;
            };
            let origin = std::fs::read_to_string(path.with_extension("meta")).unwrap_or_default();
            let name = if origin.trim().is_empty() {
                "恢复的缓冲区".to_owned()
            } else {
                format!("恢复：{}", origin.trim())
            };
            let mut doc = Document::untitled();
            if let Data::Text(text) = doc.data_mut() {
                text.text = body;
                text.eof = true;
                text.rebuild_lines();
            }
            doc.rename_to(std::path::PathBuf::from(&name));
            self.tabs.push(doc);
            let mut state = TabState::default();
            state.edit.dirty = true;
            self.state.push(state);
            let _ = std::fs::remove_file(&path);
            let _ = std::fs::remove_file(path.with_extension("meta"));
        }
    }
}

/// One session entry: `path<TAB>mode<TAB>view config<TAB>edit config`.
fn format_session_line(path: &std::path::Path, mode: Mode, view: &str, edit: &str) -> String {
    let mode = match mode {
        Mode::Edit => "edit",
        Mode::View => "view",
    };
    format!("{}\t{mode}\t{view}\t{edit}", path.display())
}

/// The inverse of [`format_session_line`]; a missing side configuration is empty.
fn parse_session_line(entry: &str) -> Option<(std::path::PathBuf, Mode, String, String)> {
    let mut parts = entry.split('\t');
    let path = parts.next().filter(|part| !part.is_empty())?;
    let mode = match parts.next() {
        Some("view") => Mode::View,
        _ => Mode::Edit,
    };
    let view = parts.next().unwrap_or_default().to_owned();
    let edit = parts.next().unwrap_or_default().to_owned();
    Some((std::path::PathBuf::from(path), mode, view, edit))
}

/// Where crash snapshots live: under the user's local app data.
fn recovery_dir() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).or_else(|| {
        std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".cache"))
    })?;
    Some(base.join("just-open").join("recovery"))
}

impl App {
    /// Each configuration's typography as `字体码,字号,折行`, for the settings file.
    ///
    /// Only a configuration that was actually changed is written. Writing all seven every time
    /// turned the file into a full snapshot of the defaults, so a value the reader never touched
    /// — wrap, usually — came back as if they had chosen it.
    pub(crate) fn typography_lines(&self) -> std::collections::BTreeMap<String, String> {
        let parameters = crate::configure::typography::typography_parameters();
        let default_of = |key: &str| {
            parameters
                .iter()
                .find(|parameter| parameter.key == key)
                .map_or(0.0, |parameter| parameter.default)
        };
        let (default_font, default_size, default_wrap) =
            (default_of("font"), default_of("size"), default_of("wrap"));
        let mut out = std::collections::BTreeMap::new();
        for (index, configure) in CONFIGURES.iter().enumerate() {
            let Some(values) = self.config_values.get(index) else {
                continue;
            };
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

    #[test]
    fn a_session_line_round_trips() {
        let path = std::path::PathBuf::from(r"D:\spike\one-task.md");
        let line = format_session_line(&path, Mode::View, "Markdown", "高亮");
        let (parsed, mode, view, edit) = parse_session_line(&line).expect("parse");
        assert_eq!(parsed, path);
        assert_eq!(mode, Mode::View);
        assert_eq!(view, "Markdown");
        assert_eq!(edit, "高亮");
    }

    #[test]
    fn a_line_without_configurations_still_parses() {
        let line = format_session_line(std::path::Path::new("x.txt"), Mode::Edit, "", "");
        let (_, mode, view, edit) = parse_session_line(&line).expect("parse");
        assert_eq!(mode, Mode::Edit);
        assert!(view.is_empty() && edit.is_empty());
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
