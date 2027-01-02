//! Copying the address of a tab's file.
//!
//! Only a real file on disk has an address to copy. An unsaved tab (even after a rename) and a
//! member of an archive have none, so their menus leave the row out rather than putting a model
//! sentinel or a member name on the clipboard.

use std::path::{Path, PathBuf};

use super::icons::Glyph;
use crate::app::shell_port::ShellPort;
use crate::*;

/// A path as it is normally written in a terminal, Explorer, or another editor.
///
/// Relative paths are resolved against the current directory. Windows adds a `\\?\` prefix when
/// asking for an absolute path; that prefix is an implementation spelling and is removed for the
/// clipboard, including its UNC form.
pub(crate) fn copy_path_text(path: &Path) -> String {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let text = absolute.display().to_string();
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(local) = text.strip_prefix(r"\\?\") {
        local.to_owned()
    } else {
        text
    }
}

impl App {
    /// Whether this tab is backed by a path we can put on the clipboard.
    pub(crate) fn has_file_path(&self, index: usize) -> bool {
        self.state.get(index).is_some_and(|state| !state.file.untitled)
            && matches!(self.tabs.get(index).map(|doc| doc.source()), Some(Source::Direct(_)))
    }

    /// The absolute address of a disk tab, never the sentinel of an unsaved one.
    pub(crate) fn file_path_of(&self, index: usize) -> Option<PathBuf> {
        if !self.has_file_path(index) {
            return None;
        }
        let Some(Source::Direct(path)) = self.tabs.get(index).map(|doc| doc.source()) else {
            return None;
        };
        Some(PathBuf::from(copy_path_text(path)))
    }

    /// Copy one tab's file address and say so in the status strip. False when there is no file.
    pub(crate) fn copy_file_path(&mut self, shell: &dyn ShellPort, index: usize) -> bool {
        let Some(path) = self.file_path_of(index) else {
            return false;
        };
        shell.copy_text(path.to_string_lossy().into_owned());
        self.notice_info(i18n::t("notice-copied-path"));
        true
    }

    /// One row of the File menu: offered only while the active tab has a disk address.
    pub(crate) fn copy_path_row(&self, ui: &mut egui::Ui, picked: &mut Option<Action>) {
        if self.has_file_path(self.active)
            && Self::menu_row_icon(ui, Some(Glyph::Copy), &i18n::t("tab-copy-path"), "")
        {
            *picked = Some(Action::CopyPath);
            ui.close();
        }
    }
}

#[cfg(test)]
#[path = "tab_path_tests.rs"]
mod tests;
