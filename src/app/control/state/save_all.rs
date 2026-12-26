//! Saving every dirty tab at once, for the "有未保存的修改" card.
//!
//! Split out of `src/app/control/files/files.rs`, which sits on its line budget.

use crate::App;
use crate::i18n::{self, Val};

impl App {
    /// Save every dirty tab; false when one of them could not be written.
    ///
    /// A batch that stops silently is worse than no batch: the card closes, the window goes, and
    /// the tab whose save failed is the one the reader never hears about. So the loop checks the
    /// dirty mark after each save and names the file that is still unsaved.
    pub(crate) fn save_all_dirty(&mut self) -> bool {
        for index in 0..self.tabs.len() {
            let (dirty, untitled) = match self.state.get(index) {
                Some(state) => (state.edit.dirty, state.file.untitled),
                None => continue,
            };
            if !dirty {
                continue;
            }
            self.focus_tab(index);
            self.render = None;
            if untitled {
                self.save_as();
            } else {
                self.save();
            }
            if self.state.get(index).is_some_and(|state| state.edit.dirty) {
                let name =
                    self.tabs.get(index).map(|doc| doc.name().to_owned()).unwrap_or_default();
                let reason = self.notice_text().map(str::to_owned).unwrap_or_default();
                let said = if reason.is_empty() {
                    i18n::tf("save-failed-unsaved", &[("name", Val::Str(name.clone()))])
                } else {
                    i18n::tf(
                        "save-failed-reason",
                        &[("name", Val::Str(name.clone())), ("reason", Val::Str(reason.clone()))],
                    )
                };
                self.notice_error(said);
                return false;
            }
        }
        true
    }
}
