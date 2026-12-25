//! The replace row under the folder search, and the card that says what it would do.
//!
//! The search finds places; this rewrites them. It is a second field rather than a second dialog
//! because the reader is already looking at the matches, and one card because two hundred files
//! changing without a word is not something a text editor gets to do quietly.

use crate::i18n::Val;
use crate::*;

/// A replacement worked out and waiting for a yes.
pub(crate) struct Pending {
    pub(crate) plan: super::super::control::folder_replace::Plan,
    /// The text that will be written, so the card can say what changed into what.
    pub(crate) with: String,
    pub(crate) query: String,
}

impl App {
    /// The replace field and its one button, in `rect`.
    pub(crate) fn sidebar_replace_ui(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let mut pressed = false;
        let mut row = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("sidebar-replace"),
            egui::UiBuilder::new().max_rect(rect),
        );
        row.set_clip_rect(rect);
        row.horizontal(|ui| {
            let button_width = 58.0;
            let field_width = (rect.width() - button_width - 6.0).max(60.0);
            let Some(sidebar) = self.sidebar.as_mut() else {
                return;
            };
            ui.add(
                egui::TextEdit::singleline(&mut sidebar.replace)
                    .align(egui::Align2::LEFT_TOP)
                    .frame(theme::field())
                    .id(egui::Id::unique("sidebar-replace-text"))
                    .desired_width(field_width)
                    .hint_text(i18n::t("replace-with")),
            );
            pressed = ui
                .add_sized(
                    egui::vec2(button_width, 22.0),
                    egui::Button::new(egui::RichText::new(i18n::t("replace-all")).size(11.5)),
                )
                .on_hover_text(i18n::t("replace-all-hint"))
                .clicked();
        });
        // Planning reads files, so it happens after the row has been drawn, not inside it.
        if pressed {
            self.plan_replace();
        }
    }

    /// Work out what a replace-all would do; nothing is written here.
    fn plan_replace(&mut self) {
        let Some(sidebar) = self.sidebar.as_ref() else {
            return;
        };
        let query = sidebar.query.trim().to_owned();
        let with = sidebar.replace.clone();
        // A file-name hit (line 0) is not a place in the text, so it is not a place to replace.
        let paths: Vec<PathBuf> =
            sidebar.results.iter().filter(|hit| hit.line > 0).map(|hit| hit.path.clone()).collect();
        let options = self.find_options();
        let matcher = match crate::app::find::matcher::Matcher::new(&query, options) {
            Ok(matcher) => matcher,
            Err(error) => {
                self.notice_error(i18n::tf(
                    "replace-bad-query",
                    &[("error", Val::Str(error.to_string()))],
                ));
                return;
            }
        };
        let mut busy: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
        for (index, state) in self.state.iter().enumerate() {
            if !state.edit.dirty {
                continue;
            }
            if let Some(doc) = self.tabs.get(index)
                && let Source::Direct(path) = doc.source()
            {
                busy.insert(path.clone());
            }
        }
        let plan = crate::app::control::folder_replace::plan(&paths, &matcher, &with, &busy);
        if plan.is_empty() {
            let note = if plan.skipped.is_empty() {
                i18n::t("replace-nothing")
            } else {
                i18n::tf(
                    "replace-nothing-skipped",
                    &[("files", Val::Num(plan.skipped.len() as f64))],
                )
            };
            self.notice_info(note);
            return;
        }
        if let Some(sidebar) = self.sidebar.as_mut() {
            sidebar.pending = Some(Pending { plan, with, query });
        }
    }

    /// The card: how many places, in how many files, and the two answers.
    pub(crate) fn replace_card(&mut self, ctx: &egui::Context) {
        let Some(sidebar) = self.sidebar.as_ref() else {
            return;
        };
        let Some(pending) = sidebar.pending.as_ref() else {
            return;
        };
        let (files, places, truncated) =
            (pending.plan.files(), pending.plan.places(), pending.plan.truncated);
        let sample: Vec<(String, usize)> =
            pending.plan.sample().into_iter().map(|(path, count)| (name_of(path), count)).collect();
        let skipped: Vec<String> = pending
            .plan
            .skipped
            .iter()
            .map(|(path, reason)| {
                i18n::tf(
                    "replace-skipped-file",
                    &[("name", Val::Str(name_of(path))), ("reason", Val::Str(reason.to_string()))],
                )
            })
            .collect();
        let (with, query) = (pending.with.clone(), pending.query.clone());
        let mut answer: Option<bool> = None;
        let response = egui::Modal::new(egui::Id::unique("replace-modal")).show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.label(egui::RichText::new(i18n::t("replace-dialog-title")).size(14.0));
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(i18n::tf(
                    "replace-summary",
                    &[
                        ("files", Val::Num(files as f64)),
                        ("places", Val::Num(places as f64)),
                        ("query", Val::Str(query.clone())),
                        ("with", Val::Str(with.clone())),
                    ],
                ))
                .size(12.0),
            );
            for (name, count) in &sample {
                ui.label(
                    egui::RichText::new(i18n::tf(
                        "replace-per-file",
                        &[("name", Val::Str(name.clone())), ("count", Val::Num(*count as f64))],
                    ))
                    .size(11.5)
                    .color(theme::text2()),
                );
            }
            if files > sample.len() {
                ui.label(
                    egui::RichText::new(i18n::tf(
                        "replace-more-files",
                        &[("files", Val::Num((files - sample.len()) as f64))],
                    ))
                    .size(11.5)
                    .color(theme::text2()),
                );
            }
            if truncated {
                ui.label(
                    egui::RichText::new(i18n::t("replace-over-limit"))
                        .size(11.5)
                        .color(theme::error()),
                );
            }
            for line in &skipped {
                ui.label(
                    egui::RichText::new(i18n::tf(
                        "replace-skipped-line",
                        &[("line", Val::Str(line.clone()))],
                    ))
                    .size(11.5)
                    .color(theme::text3()),
                );
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(i18n::t("replace-irreversible"))
                    .size(11.0)
                    .color(theme::text3()),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button(i18n::t("replace-go")).clicked() {
                    answer = Some(true);
                }
                if ui.button(i18n::t("replace-cancel")).clicked() {
                    answer = Some(false);
                }
            });
        });
        if response.should_close() && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => {
                let Some(pending) =
                    self.sidebar.as_mut().and_then(|sidebar| sidebar.pending.take())
                else {
                    return;
                };
                let (written, failures) = pending.plan.commit();
                if failures.is_empty() {
                    self.notice_info(i18n::tf(
                        "replace-done",
                        &[("files", Val::Num(written as f64))],
                    ));
                } else {
                    let first = &failures[0];
                    self.notice_error(i18n::tf(
                        "replace-failed",
                        &[
                            ("files", Val::Num(failures.len() as f64)),
                            ("name", Val::Str(first.0.display().to_string())),
                            ("reason", Val::Str(first.1.to_string())),
                        ],
                    ));
                }
                // The kept search results now describe text that is no longer there.
                let options = self.find_options();
                if let Some(sidebar) = self.sidebar.as_mut() {
                    sidebar.set_options(options);
                    sidebar.restart_search();
                }
            }
            Some(false) => {
                if let Some(sidebar) = self.sidebar.as_mut() {
                    sidebar.pending = None;
                }
            }
            None => {}
        }
    }
}

/// The file's own name: a card listing full paths says nothing a row can show.
fn name_of(path: &std::path::Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}
