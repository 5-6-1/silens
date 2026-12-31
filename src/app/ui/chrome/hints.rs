//! The prompt line above the status strip: the query being typed, and the note a command left.
//!
//! hx parks a half-typed command on a row of its own and keeps its status line for the readout.
//! This port splits those jobs the way a reader types: a query (`/`, `:`, `s`, `file:`) is written
//! on the line above, from the left edge where reading starts, and the note it answers with sits
//! at the right of the same line. The keys a command is still waiting for — the count and the
//! prefix — belong to the status bar itself, which is why they are drawn by `status_strip`.
//! The row belongs to Helix mode: there it is reserved even when empty, because a line that
//! appears mid-command would move the page under the reader's eyes. In the plain editor mode no
//! prompt row is reserved and the text body keeps that space.

use crate::{App, theme};

impl App {
    pub(crate) fn hints_strip(&mut self, ctx: &egui::Context, prompt_row: egui::Rect) {
        // The row belongs to the body that is in the mode, not to the setting the reader stored: a
        // configuration that answers the keyboard itself says so through the trait.
        if !self.session().is_some_and(crate::app::helix_run::enabled) {
            return;
        }
        let Some((text, typed)) = self.session_mut().and_then(line) else {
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
            egui::UiBuilder::new()
                .max_rect(prompt_row.shrink2(egui::vec2(10.0, 0.0)))
                .layout(layout),
        );
        hints_ui.set_clip_rect(prompt_row);
        // The query is the one line the reader is writing, so it is drawn at body size in the
        // colour of body text: at 12 points in a faint accent it read as a disabled label.
        let typed_at = hints_ui.label(egui::RichText::new(text).size(13.0).color(theme::text()));
        if typed {
            // A row you type into needs a caret: without one the query reads as a finished line and
            // there is no telling where the next character lands. hx paints a block here; a bar is
            // the same signal at this size and cannot be mistaken for a selected character.
            let rect = typed_at.rect;
            let x = rect.right() + 2.0;
            let top = rect.top() + 1.5;
            let bottom = rect.bottom() - 1.5;
            hints_ui.painter().rect_filled(
                egui::Rect::from_min_max(egui::pos2(x, top), egui::pos2(x + 2.5, bottom)),
                0.0,
                theme::accent(),
            );
        }
    }
}

/// What the row holds: a query being typed (`typed`, read left to right), else the note a command
/// answered with (read right to left, like the status bar's facts).
fn line(session: &mut crate::configure::plain::session::PlainSession) -> Option<(String, bool)> {
    if let Some(query) = crate::app::helix_gate::prompt_query(session) {
        return Some((query, true));
    }
    crate::app::helix_gate::prompt_message(session).map(|text| (text, false))
}
