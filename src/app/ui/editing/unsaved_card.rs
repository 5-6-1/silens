//! The "有未保存的修改" card: what closing costs, and which files are at stake.
//!
//! Split out of `src/app/ui/chrome/overlays.rs`, which sits on its line budget.

use crate::i18n::{self, Val};
use crate::*;

impl App {
    /// Ask before throwing edits away, and say what the answer costs.
    pub(crate) fn unsaved_card(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending else {
            return;
        };
        // Closing one tab names that tab only; closing the window lists every document whose
        // edits are still unsaved.
        let targets = self.pending_targets(pending);
        let rows: Vec<(String, Option<String>)> = targets
            .iter()
            .filter_map(|index| {
                self.tabs.get(*index).map(|doc| {
                    // The folder is the one thing that tells two `notes.md` apart, and a list of
                    // bare names gave the reader nothing to decide with.
                    let folder = match doc.source() {
                        Source::Direct(path) => path
                            .parent()
                            .and_then(|parent| parent.file_name())
                            .map(|name| name.to_string_lossy().into_owned()),
                        Source::Indirect(..) => Some(i18n::t("unsaved-in-archive")),
                    };
                    (doc.name().to_owned(), folder)
                })
            })
            .collect();
        let count = rows.len();
        let closing_window = matches!(pending, Pending::Quit);
        let mut choice = 0u8;
        egui::Modal::new(egui::Id::unique("unsaved-modal")).show(ctx, |ui| {
            ui.set_min_width(380.0);
            ui.label(egui::RichText::new(i18n::t("unsaved-title")).size(15.0));
            // What happens next, in words: the list said nothing about what closing costs.
            let cost = if closing_window {
                i18n::tf("unsaved-cost-window", &[("count", Val::Num(count as f64))])
            } else {
                i18n::t("unsaved-cost-tab")
            };
            ui.label(egui::RichText::new(cost).size(12.0).color(theme::text2()));
            ui.add_space(6.0);
            // Long lists scroll instead of growing past the screen.
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (name, folder) in &rows {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("•").size(12.5).color(theme::text3()));
                        ui.label(egui::RichText::new(name).size(12.5).color(theme::text()));
                        if let Some(folder) = folder {
                            ui.label(egui::RichText::new(folder).size(12.5).color(theme::text3()));
                        }
                    });
                }
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let save_label = if closing_window {
                    i18n::t("unsaved-save-all")
                } else {
                    i18n::t("unsaved-save")
                };
                if ui.button(save_label).clicked() {
                    choice = 1;
                }
                if ui.button(i18n::t("unsaved-dont-save")).clicked() {
                    choice = 2;
                }
                if ui.button(i18n::t("unsaved-cancel")).clicked() {
                    choice = 3;
                }
            });
        });
        if choice != 0 {
            self.answer_pending(choice, ctx);
        }
    }
}
