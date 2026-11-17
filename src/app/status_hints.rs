//! The prompt line under the status strip: the keys typed but not yet run.
//!
//! hx parks a half-typed command in a row of its own below the status line (`2g`, `f`, a bare
//! count), because a key that does nothing yet is indistinguishable from a key that was lost.
//! The row is drawn empty rather than removed: a line that appears mid-command moves the page
//! under the reader's eyes, and pagination is not worth a hint.

use crate::{App, theme};

impl App {
    pub(crate) fn hints_strip(&mut self, ctx: &egui::Context, hints: egui::Rect) {
        if self.settings.key_mode != crate::settings::KeyMode::Helix {
            return;
        }
        let Some(text) = crate::app::helix_run::pending_text(ctx) else {
            return;
        };
        let mut hints_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("hints"),
            egui::UiBuilder::new()
                .max_rect(hints.shrink2(egui::vec2(10.0, 0.0)))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        hints_ui.set_clip_rect(hints);
        hints_ui.label(egui::RichText::new(text).size(11.5).color(theme::accent()));
    }
}
