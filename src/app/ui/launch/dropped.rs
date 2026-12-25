//! Files dragged onto the window.
//!
//! A viewer is opened by dropping a file on it; the platform already puts the paths in the frame's
//! input, so this only has to read them. Dropping several opens them all, in the order the window
//! reports — which is the order the reader dragged them.

use crate::i18n::{self, Val};
use crate::*;

impl App {
    /// Say so while a file is held over the window, so a drop that would be ignored is not a
    /// silent nothing.
    fn drop_hint(&self, ctx: &egui::Context) {
        let hovered = ctx.input(|input| input.raw.hovered_files.len());
        if hovered == 0 {
            return;
        }
        egui::Area::new(egui::Id::unique("drop-hint"))
            .order(egui::Order::Tooltip)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                theme::floating().inner_margin(egui::Margin::symmetric(16, 10)).show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(match hovered {
                            1 => i18n::t("drop-one"),
                            more => i18n::tf("drop-many", &[("count", Val::Num(more as f64))]),
                        })
                        .size(13.0)
                        .color(theme::text()),
                    );
                });
            });
    }

    /// Open whatever was dropped this frame, and say whether anything was.
    pub(crate) fn take_dropped_files(&mut self, ctx: &egui::Context) -> bool {
        self.drop_hint(ctx);
        let dropped: Vec<std::path::PathBuf> = ctx.input(|input| {
            input.raw.dropped_files.iter().map(|file| file.path().to_path_buf()).collect()
        });
        if dropped.is_empty() {
            return false;
        }
        let count = dropped.len();
        for path in dropped {
            self.open(path);
        }
        self.notice_info(match count {
            1 => i18n::t("drop-opened-one"),
            more => i18n::tf("drop-opened-many", &[("count", Val::Num(more as f64))]),
        });
        self.render = None;
        true
    }
}

#[cfg(test)]
#[path = "dropped_tests.rs"]
mod dropped_tests;
