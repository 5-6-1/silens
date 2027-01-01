//! The configuration form tool: the editable page a `.conf` file is drawn as.
//!
//! The tool owns the page's private form state (draft, directory, dropdown memory, status). The
//! shell lends the page to the one frame that draws it; the form state stays where it lives and
//! what the form asks the shell to do afterwards comes back as plain intents, so the tool never
//! reaches into `App`.

use std::path::PathBuf;

use crate::app::ui::settings_controls::PageControls;
use crate::app::ui::settings_directory::Directory;
use crate::app::ui::settings_shortcut::Recorder;
use crate::app::ui::settings_watch::Watch;
use crate::configure::page_columns;
use crate::settings::settings::Problem;
use crate::settings::settings::draft::Draft;
use crate::{i18n, theme};

/// The form's persistent, tab-private state: the working draft and everything the page remembers.
#[derive(Default)]
pub(crate) struct ConfForm {
    pub(crate) open: bool,
    pub(crate) confirm_defaults: bool,
    pub(crate) status: Option<String>,
    pub(crate) watch: Watch,
    pub(crate) diagnostics: Vec<Problem>,
    pub(crate) draft: Option<Draft>,
    pub(crate) draft_path: Option<PathBuf>,
    pub(crate) draft_tab: Option<usize>,
    pub(crate) draft_revision: Option<u64>,
    pub(crate) directory: Directory,
    pub(crate) shortcut: Recorder,
    /// Dropdown memory and the in-progress text/number drafts of this page.
    pub(crate) controls: PageControls,
    pub(crate) save_requested: bool,
}

/// What the form asks the shell to do after it has been drawn.
pub(crate) enum FormIntent {
    /// The reader asked the directory to go away: turn the per-configuration `outline` knob off.
    HideOutline,
    /// The reader confirmed restoring the program's defaults.
    RestoreDefaults,
    /// The reader asked to save the draft.
    Save,
    /// Escape reached the page with no list or confirmation in the way.
    Close,
    /// A document link on the page asks the shell to open a path.
    Open(PathBuf),
}

#[derive(Default)]
pub(crate) struct ConfFormOutcome {
    pub(crate) intents: Vec<FormIntent>,
}

/// One frame of the form: a borrow of the page state that stays in the shell, plus the read-only
/// inputs the tool draws beside it.
pub(crate) struct ConfFormFrame<'a> {
    pub(crate) form: &'a mut ConfForm,
    pub(crate) outline_on: bool,
    pub(crate) dirty: bool,
    pub(crate) save: bool,
    outcome: ConfFormOutcome,
}

impl<'a> ConfFormFrame<'a> {
    pub(crate) fn new(form: &'a mut ConfForm, outline_on: bool, dirty: bool, save: bool) -> Self {
        Self { form, outline_on, dirty, save, outcome: ConfFormOutcome::default() }
    }

    pub(crate) fn outcome(&mut self) -> ConfFormOutcome {
        std::mem::take(&mut self.outcome)
    }

    /// Draw the body of a form-configured file. The tab provides the title and menus provide save,
    /// reload and restore; the body is only the document parsed into rows and controls.
    pub(crate) fn show(&mut self, ui: &mut egui::Ui) {
        let save = self.save;
        let outline_on = self.outline_on;
        let dirty = self.dirty;
        let paper = ui.available_rect_before_wrap();
        ui.painter().rect_filled(paper, 0.0, theme::surface(theme::Surface::Low));
        let list_has_escape = self.form.controls.dropdown.is_open();
        let mut intents = Vec::new();
        let mut changed = false;
        let mut pending_document: Option<PathBuf> = None;
        let close_requested;
        {
            let page = &mut *self.form;
            if page.confirm_defaults {
                ui.label(i18n::t("settings-restore-confirm"));
                ui.horizontal(|ui| {
                    if ui.button(i18n::t("settings-restore-yes")).clicked() {
                        intents.push(FormIntent::RestoreDefaults);
                    }
                    if ui.button(i18n::t("cancel-esc")).clicked() {
                        page.confirm_defaults = false;
                    }
                });
                ui.add_space(6.0);
            }
            if let Some(status) = &page.status {
                ui.colored_label(theme::active().text2, status);
            }
            crate::app::ui::settings_diagnostics::show(ui, &page.diagnostics);
            if dirty {
                ui.small(i18n::t("status-unsaved"));
                ui.add_space(4.0);
            }
            page.directory.set_open(outline_on);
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
                page_columns(total, if with_directory { open_width } else { Some(0.0) });
            let row_height = ui.available_height();
            {
                let ConfForm { draft, directory, shortcut, controls, .. } = page;
                let mut marks = Vec::new();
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
                                    let drawn = crate::app::ui::settings_document::show_marked(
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
                close_requested = directory.take_close_request();
            }
            if close_requested {
                intents.push(FormIntent::HideOutline);
            }
            if pending_document.is_none() && changed {
                page.status = None;
                page.diagnostics.clear();
            }
        }
        if let Some(path) = pending_document {
            intents.push(FormIntent::Open(path));
            self.outcome = ConfFormOutcome { intents };
            return;
        }
        if save {
            intents.push(FormIntent::Save);
        }
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        if !list_has_escape && facts.pressed(egui::Key::Escape) {
            if self.form.confirm_defaults {
                self.form.confirm_defaults = false;
            } else {
                intents.push(FormIntent::Close);
            }
        }
        self.outcome = ConfFormOutcome { intents };
    }
}
