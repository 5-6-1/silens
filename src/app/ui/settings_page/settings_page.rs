//! The settings page: an editable view of a `.conf` file, drawn from its parsed document.
//!
//! Controls edit a draft of the file's text. Nothing reaches the live settings until Save
//! checks the whole draft and writes it atomically.

pub(crate) use super::conf_form::{ConfForm as SettingsPage, ConfFormFrame, FormIntent};
use crate::settings::Settings;
use crate::settings::settings::draft::Draft;
use crate::*;
impl App {
    /// The settings directory follows the same per-configuration parameter as Markdown's outline.
    pub(crate) fn settings_outline_on(&self) -> bool {
        self.active_value("outline").unwrap_or(1.0) >= 0.5
    }

    /// The two settings commands act on values, never on the menu itself.
    pub(crate) fn settings_action(&mut self, action: Action) {
        match action {
            Action::ReloadSettings => {
                if self.reload_settings() {
                    self.notice_info(i18n::t("save-settings-reloaded"));
                } else {
                    self.notice_info(i18n::t("settings-reload-failed"));
                }
            }
            Action::RestoreDefaultSettings => {
                self.open_settings();
                self.settings_page.confirm_defaults = true;
            }
            Action::RepairSettings => self.repair_settings(),
            _ => {}
        }
    }

    /// Build the form's working copy from the active tab's canonical text.
    ///
    /// The document buffer is the one source of truth. Reading the file here used to discard
    /// what the reader had just typed (and an untitled tab has no file to read at all).
    pub(crate) fn ensure_settings_draft(&mut self) {
        if !self.is_settings_tab(self.active) {
            self.forget_settings_draft();
            return;
        }
        self.ensure_buffer();
        let buffer = self.state.get(self.active).and_then(|state| state.edit.editor.as_ref());
        let (Some(editor), Some(path)) = (buffer, self.active_path()) else {
            self.forget_settings_draft();
            return;
        };
        let text = editor.text().into_owned();
        let revision = editor.revision();
        let stale = self.settings_page.draft_tab != Some(self.active)
            || self.settings_page.draft.is_none()
            || (self.settings_page.draft_revision != Some(revision)
                && self.settings_page.draft.as_ref().is_some_and(|draft| draft.text() != text));
        if stale {
            self.settings_page.draft = Some(Draft::new(text));
        }
        self.settings_page.draft_path = Some(path);
        self.settings_page.draft_tab = Some(self.active);
        self.settings_page.draft_revision = Some(revision);
    }

    pub(crate) fn forget_settings_draft(&mut self) {
        self.settings_page.draft = None;
        self.settings_page.draft_path = None;
        self.settings_page.draft_tab = None;
        self.settings_page.draft_revision = None;
    }

    /// Put a form edit into the ordinary document model, dirty marks and undo included.
    pub(crate) fn commit_settings_draft(&mut self) -> bool {
        let Some(text) = self.settings_page.draft.as_ref().map(|draft| draft.text().to_owned())
        else {
            return false;
        };
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else { return false };
        let Some(editor) = state.edit.editor.as_mut() else { return false };
        if editor.text().as_ref() == text {
            return false;
        }
        let end = editor.len();
        let _ = editor.commit_current(&[crate::app::doc::TextEdit::new(0, end, text)]);
        let revision = editor.revision();
        state.edit.dirty = true;
        state.edit.hash_job = None;
        self.note_edit_changed(index);
        self.settings_page.draft_revision = Some(revision);
        true
    }

    fn current_dirty(&self) -> bool {
        self.state.get(self.active).is_some_and(|state| state.edit.dirty)
    }

    fn mark_settings_saved(&mut self) {
        if self.current_dirty() {
            return;
        }
        if let Some(draft) = &mut self.settings_page.draft {
            draft.mark_saved();
        }
    }

    /// Draw the form in place: the page state stays in its slot, the frame borrows it.
    pub(crate) fn show_conf_form(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        super::settings_watch::poll(self, &ctx);
        let save = std::mem::take(&mut self.settings_page.save_requested);
        self.ensure_settings_draft();
        self.commit_settings_draft();
        if !self.is_settings_tab(self.active) {
            return false;
        }
        let outline_on = self.settings_outline_on();
        let dirty = self.current_dirty();
        let outcome = {
            let mut frame = ConfFormFrame::new(&mut self.settings_page, outline_on, dirty, save);
            frame.show(ui);
            frame.outcome()
        };
        self.apply_conf_outcome(outcome, &ctx);
        true
    }

    /// Carry out what the form asked for after it was drawn over its own state.
    fn apply_conf_outcome(
        &mut self, outcome: super::conf_form::ConfFormOutcome, ctx: &egui::Context,
    ) {
        let mut save = false;
        let mut close = false;
        for intent in outcome.intents {
            match intent {
                FormIntent::HideOutline => {
                    self.set_parameter("outline", 0.0);
                    self.persist();
                    self.refresh_instance();
                }
                FormIntent::RestoreDefaults => self.restore_default_settings(ctx),
                FormIntent::Open(path) => {
                    self.open(path);
                    return;
                }
                FormIntent::Save => save = true,
                FormIntent::Close => close = true,
            }
        }
        self.commit_settings_draft();
        if save {
            let _ = self.run(super::op::Op::Save);
        }
        self.mark_settings_saved();
        if close {
            self.close_settings();
        }
    }

    /// Rewrite `settings.conf` from its readable rows: valid values survive, damaged rows fall
    /// back to their defaults. The previous file is kept as `settings.conf.bak`.
    pub(crate) fn repair_settings(&mut self) {
        // An open settings page with unsaved edits owns the text the reader is looking at.
        // Repairing the file underneath it would throw those edits away.
        if self.is_settings_tab(self.active) && self.current_dirty() {
            self.repair_settings_draft();
            return;
        }
        let Some(path) = crate::settings::path() else {
            self.notice_info(i18n::t("settings-repair-missing"));
            return;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.notice_info(i18n::t("settings-repair-missing"));
            return;
        };
        let repaired = Settings::repair_document(&text);
        if repaired == text {
            self.notice_info(i18n::t("settings-repair-clean"));
            return;
        }
        let _ = std::fs::copy(&path, path.with_extension("conf.bak"));
        if crate::configure::conf::write_atomic(&path, &repaired).is_err() {
            self.notice_info(i18n::t("settings-repair-failed"));
            return;
        }
        if !self.reload_settings() {
            self.notice_info(i18n::t("settings-repair-failed"));
            return;
        }
        if self.is_settings_tab(self.active)
            && let Ok(modified) = std::fs::metadata(&path).and_then(|meta| meta.modified())
            && self.reload_tab(self.active, &path, modified)
        {
            if let Some(state) = self.state.get_mut(self.active) {
                state.file.edit_config = Some(configure::SETTINGS_CONFIG);
                state.file.view_config = Some(configure::SETTINGS_CONFIG);
            }
            self.forget_settings_draft();
        }
        self.notice_info(i18n::t("settings-repaired"));
    }

    /// Repair the settings page's unsaved document in place, so Save applies the repaired text.
    fn repair_settings_draft(&mut self) {
        let Some(text) = self.settings_page.draft.as_ref().map(|draft| draft.text().to_owned())
        else {
            return;
        };
        let repaired = Settings::repair_document(&text);
        if repaired == text {
            self.notice_info(i18n::t("settings-repair-clean"));
            return;
        }
        self.settings_page.draft = Some(Draft::new(repaired));
        self.commit_settings_draft();
        self.notice_info(i18n::t("settings-repaired-draft"));
    }

    /// Rewrite the one settings file from the program's defaults, keeping the interface language
    /// the reader is actually using.  The previous file is kept once as `settings.conf.bak`.
    pub(crate) fn restore_default_settings(&mut self, ctx: &egui::Context) {
        let fresh = Settings::default_for(i18n::current());
        if let Some(path) = crate::settings::path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::copy(&path, path.with_extension("conf.bak"));
        }
        fresh.save();
        self.reload_settings();
        if let Some(path) = crate::settings::path()
            && let Ok(modified) = std::fs::metadata(&path).and_then(|meta| meta.modified())
            && self.reload_tab(self.active, &path, modified)
        {
            if let Some(state) = self.state.get_mut(self.active) {
                state.file.edit_config = Some(configure::SETTINGS_CONFIG);
                state.file.view_config = Some(configure::SETTINGS_CONFIG);
            }
            self.forget_settings_draft();
        }
        self.settings_page.confirm_defaults = false;
        self.settings_page.status = Some(i18n::t("settings-restored"));
        let choice = theme::Choice::from_settings(&self.settings);
        theme::use_choice(ctx, &choice);
        self.refresh_instance();
    }
}

#[cfg(test)]
#[path = "settings_page_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "settings_keys_tests.rs"]
mod key_tests;

#[cfg(test)]
#[path = "settings_actions_tests.rs"]
mod action_tests;

#[cfg(test)]
#[path = "settings_buffer_tests.rs"]
mod buffer_tests;

#[cfg(test)]
#[path = "settings_escape_tests.rs"]
mod escape_tests;
