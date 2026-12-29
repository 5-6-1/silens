//! The settings page: an editable view of a `.conf` file, drawn from its parsed document.
//!
//! Controls edit a draft of the file's text. Nothing reaches the live settings until Save
//! checks the whole draft and writes it atomically.

use super::settings_controls::PageControls;
use crate::settings::Settings;
use crate::settings::settings::draft::Draft;
use crate::*;

#[path = "settings_escape.rs"]
mod settings_escape;
#[derive(Default)]
pub(crate) struct SettingsPage {
    pub(crate) open: bool,
    pub(crate) confirm_defaults: bool,
    pub(crate) status: Option<String>,
    pub(crate) watch: super::settings_watch::Watch,
    pub(crate) diagnostics: Vec<crate::settings::settings::Problem>,
    pub(crate) draft: Option<Draft>,
    pub(crate) draft_path: Option<std::path::PathBuf>,
    pub(crate) draft_tab: Option<usize>,
    pub(crate) draft_revision: Option<u64>,
    pub(crate) directory: super::settings_directory::Directory,
    pub(crate) shortcut: super::settings_shortcut::Recorder,
    /// Dropdown memory and the in-progress text/number drafts of this page.
    pub(crate) controls: PageControls,
    pub(super) save_requested: bool,
}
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

    /// Draw the body of a settings-configured file. The tab provides the title and menus provide save,
    /// reload and restore; the body is only the document parsed into rows and controls.
    pub(crate) fn settings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        super::settings_watch::poll(self, ctx);
        let save = std::mem::take(&mut self.settings_page.save_requested);
        let paper = ui.available_rect_before_wrap();
        ui.painter().rect_filled(paper, 0.0, theme::surface(theme::Surface::Low));
        let list_has_escape = self.settings_page.controls.dropdown.is_open();
        if self.settings_page.confirm_defaults {
            ui.label(i18n::t("settings-restore-confirm"));
            ui.horizontal(|ui| {
                if ui.button(i18n::t("settings-restore-yes")).clicked() {
                    self.restore_default_settings(ctx);
                }
                if ui.button(i18n::t("cancel-esc")).clicked() {
                    self.settings_page.confirm_defaults = false;
                }
            });
            ui.add_space(6.0);
        }
        if let Some(status) = &self.settings_page.status {
            ui.colored_label(theme::active().text2, status);
        }
        super::settings_diagnostics::show(ui, &self.settings_page.diagnostics);

        self.ensure_settings_draft();
        self.commit_settings_draft();
        if self.current_dirty() {
            ui.small(i18n::t("status-unsaved"));
            ui.add_space(4.0);
        }
        let outline_on = self.settings_outline_on();
        self.settings_page.directory.set_open(outline_on);
        let page = &mut self.settings_page;
        let mut changed = false;
        let titles: Vec<String> = page
            .draft
            .as_ref()
            .map(|draft| {
                draft.document().sections.into_iter().map(|section| section.title).collect()
            })
            .unwrap_or_default();
        let total = ui.available_width();
        let open_width = page.directory.outline_width(total);
        let with_directory = !titles.is_empty() && total >= 560.0 && open_width.is_some();
        let (directory_width, column, pad) =
            configure::page_columns(total, if with_directory { open_width } else { Some(0.0) });
        let row_height = ui.available_height();
        let SettingsPage { draft, directory, shortcut, controls, .. } = page;
        let mut marks = Vec::new();
        let mut pending_document = None;
        ui.horizontal_top(|ui| {
            if with_directory {
                ui.allocate_ui_with_layout(
                    egui::vec2(directory_width, row_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(directory_width);
                        directory.column(ui, &titles);
                    },
                );
                directory.resize(ui, total, directory_width);
            }
            ui.add_space(pad);
            let jump = directory.take_jump();
            let out = egui::ScrollArea::vertical()
                .id_salt("settings-scroll")
                .auto_shrink([false, false])
                .animated(false)
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(column);
                        if let Some(draft) = draft.as_mut() {
                            let drawn = super::settings_document::show_marked(
                                ui,
                                draft,
                                jump,
                                shortcut,
                                controls,
                                &mut pending_document,
                            );
                            changed = drawn.0;
                            marks = drawn.1;
                        }
                    });
                });
            if with_directory {
                directory.observe(&marks, out.state.clamped_offset().y, out.inner_rect);
            }
        });
        changed |= shortcut.take_changed();
        if self.settings_page.directory.take_close_request() {
            self.set_parameter("outline", 0.0);
            self.persist();
            self.refresh_instance();
        }

        if let Some(path) = pending_document {
            self.open(path);
            return;
        }
        if changed {
            self.settings_page.status = None;
            self.settings_page.diagnostics.clear();
        }
        self.commit_settings_draft();
        if save {
            let _ = self.run(super::op::Op::Save);
        }
        self.mark_settings_saved();
        if settings_escape::closes_page(self, ctx, list_has_escape) {
            self.close_settings();
        }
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
