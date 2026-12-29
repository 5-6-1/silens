//! Tabs the last session brought back, and the moment one of them is finally read.
//!
//! A reader who leaves eight documents open should not pay for eight files at startup: a
//! restored tab remembers its path, its configuration and its place, and nothing else. The
//! bytes arrive the first time the tab comes to the front — the same path a fresh open takes,
//! so a big file still opens read-only and reads itself in the background.

use crate::{App, CONFIGURES, Document, Mode, Source, TabState};

impl App {
    /// Put a tab from the last session on the strip without reading its bytes.
    ///
    /// The configuration is resolved exactly as `open` resolves it (suffix, then size, then the
    /// reader's table); the recorded choice is applied on top unless the size rule has a say.
    pub(crate) fn add_shell(
        &mut self, path: std::path::PathBuf, view: Option<usize>, edit: Option<usize>,
    ) {
        let Ok(doc) = Document::open(&path) else {
            return;
        };
        self.tabs.push(doc);
        self.state.push(TabState::default());
        let index = self.tabs.len() - 1;
        self.focus_tab(index);
        let suffix = self.active_suffix();
        let size = self.tabs[index].size();
        let chosen =
            crate::app::startup::resolve_config(suffix.as_deref(), size, &self.settings.config_for);
        let has_editor = CONFIGURES.iter().any(|configure| {
            (configure.admits(suffix.as_deref()) || configure.any_suffix())
                && configure.aspect().edits()
                && configure.loads_text()
        });
        self.mode = if has_editor { Mode::Edit } else { Mode::View };
        self.switch_config(chosen);
        let by_size = size >= crate::READ_ONLY_BYTES;
        // One configuration per tab: an older session carried the choice in the view column too.
        let choice = edit.or(view);
        if let Some(state) = self.state.get_mut(index) {
            state.file.unread = true;
            state.file.mode = Mode::Edit;
            if !by_size {
                state.file.edit_config = choice;
            }
            let stamp = std::fs::metadata(&path).ok();
            state.file.mtime = stamp.as_ref().and_then(|meta| meta.modified().ok());
            state.file.disk_len = stamp.as_ref().map_or(0, std::fs::Metadata::len);
        }
        // A restored tab comes back editable: the mode describes this window, not the file.
        self.set_mode(Mode::Edit);
        self.land_where_left(index);
        self.persist();
    }

    /// Bring a tab to the front, reading it first if it was only a shell.
    pub(crate) fn activate(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        // Coming back to a document means leaving the special settings tab, just as clicking
        // between documents normally switches the foreground.  Any unfinished recording ends.
        self.leave_settings();
        if !self.state.get(index).is_some_and(|state| state.file.unread) {
            self.focus_tab(index);
            self.sync_settings_open();
            return;
        }
        let Some(state) = self.state.get(index) else {
            return;
        };
        let (view, edit) = (state.file.view_config, state.file.edit_config);
        let readonly = state.file.readonly;
        // One configuration per tab: a session written before that carried the choice in the view
        // column, so read the pair as one answer.
        let choice = edit.or(view);
        let Source::Direct(path) = self.tabs[index].source().clone() else {
            return;
        };
        // The shell holds the same path, so `open` recognises it and fills that slot instead of
        // appending a second tab for one file.
        self.open(path.clone());
        let filled = self
            .tabs
            .get(index)
            .is_some_and(|doc| matches!(doc.source(), Source::Direct(open) if open == &path));
        if !filled {
            // The file is gone: leave the shell as it is, and say why on the next paint.
            self.focus_tab(index);
            return;
        }
        if let Some(state) = self.state.get_mut(index) {
            state.file.unread = false;
            // A recorded mode describes the window that saved it, not what this tab is for: coming
            // back to a tab hands it over ready to be changed, and a switch below says otherwise
            // only when the configuration itself cannot be edited.
            state.file.mode = Mode::Edit;
            if let Some(value) = readonly {
                state.file.readonly = Some(value);
                if value {
                    state.view.pending_load = None;
                }
            }
        }
        // `open` already put the tab on the side its configuration opens on; forcing the edit
        // side here turned a restored markdown page back into its source.
        self.ensure_side();
        // Same rule as `restore_session`: for a big file the size decides, and re-applying a
        // recorded 只读 would stop the read `open` has just started.
        let big = self.tabs.get(index).is_some_and(|doc| doc.size() >= crate::READ_ONLY_BYTES);
        if let Some(choice) = choice
            && !big
        {
            self.switch_config(choice);
        }
        self.ensure_side();
        self.land_where_left(index);
    }
}

#[cfg(test)]
#[path = "tabs_lazy_tests.rs"]
mod tests;
