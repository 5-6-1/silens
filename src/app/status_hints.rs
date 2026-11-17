//! The prompt line under the status strip: the keys typed but not yet run, and hx's search prompt.
//!
//! hx parks a half-typed command in a row of its own below the status line (`2g`, `f`, a bare
//! count), because a key that does nothing yet is indistinguishable from a key that was lost.
//! The same row is where hx puts its `/` and `?` prompt and the message a search leaves behind, so
//! a query is typed where the reader is already looking.
//! The row is drawn empty rather than removed: a line that appears mid-command moves the page
//! under the reader's eyes, and pagination is not worth a hint.
//! A query reads from the left edge, where a reader starts, and the keys a command waits for sit at
//! the right, which is where hx prints them.

use crate::{App, theme};

impl App {
    pub(crate) fn hints_strip(&mut self, ctx: &egui::Context, hints: egui::Rect) {
        if self.settings.key_mode != crate::settings::KeyMode::Helix {
            return;
        }
        let Some((text, typed)) = line(ctx) else {
            return;
        };
        let layout = if typed {
            egui::Layout::left_to_right(egui::Align::Center)
        } else {
            egui::Layout::right_to_left(egui::Align::Center)
        };
        let mut hints_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("hints"),
            egui::UiBuilder::new().max_rect(hints.shrink2(egui::vec2(10.0, 0.0))).layout(layout),
        );
        hints_ui.set_clip_rect(hints);
        hints_ui.label(egui::RichText::new(text).size(12.0).color(theme::accent()));
    }
}

/// What the row holds: a query being typed (`typed`), else a message or the keys a command waits
/// for. The first case reads left to right, the second right to left.
fn line(ctx: &egui::Context) -> Option<(String, bool)> {
    if let Some(query) = crate::app::helix_gate::prompt_query(ctx) {
        return Some((query, true));
    }
    crate::app::helix_gate::prompt_line(ctx).map(|text| (text, false))
}
