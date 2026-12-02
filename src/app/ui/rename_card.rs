//! The rename card: one visible field, and the keyboard it has to own.
//!
//! Renaming used to happen *inside* the tab chip, on a field with no frame, no background and no
//! focus of its own: the text was invisible against the chip, and every key went on into the
//! document. A card is the honest shape — the reader can see what they type, and nothing else
//! moves while they type it.

use egui::{Key, Modal, RichText, TextEdit};

impl crate::App {
    /// Draw the card and answer it. Enter commits, Esc cancels, the two buttons do the same.
    pub(crate) fn rename_card(&mut self, ctx: &egui::Context) {
        let Some((index, mut name)) = self.renaming.take() else {
            return;
        };
        // The keys were read at the top of the frame, before the body could see them.
        let asked = self.rename_go.take();
        let mut commit = asked == Some(true);
        let mut cancel = asked == Some(false);
        Modal::new(egui::Id::unique("rename-card")).show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.label(RichText::new("重命名").size(15.0));
            ui.add_space(6.0);
            let field = ui.add(
                TextEdit::singleline(&mut name)
                    .id(egui::Id::unique("rename-field"))
                    .font(egui::FontId::proportional(13.0))
                    .desired_width(f32::INFINITY),
            );
            // Ask again every frame until the field holds the focus: one request was not enough
            // on the frame the card appears.
            if field.has_focus() {
                self.rename_focused = true;
            } else if !self.rename_focused {
                field.request_focus();
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("重命名 (Enter)").clicked() {
                    commit = true;
                }
                if ui.button("取消 (Esc)").clicked() {
                    cancel = true;
                }
            });
        });
        if commit && !name.trim().is_empty() {
            self.rename_focused = false;
            self.apply_rename(index, name);
        } else if cancel {
            self.rename_focused = false;
        } else {
            self.renaming = Some((index, name));
        }
    }

    /// Whether the card is up, and if so take every key: nothing may reach the document.
    pub(crate) fn rename_keys(&mut self, ctx: &egui::Context) -> bool {
        if self.renaming.is_none() {
            return false;
        }
        let (enter, escape) =
            ctx.input(|input| (input.key_pressed(Key::Enter), input.key_pressed(Key::Escape)));
        if enter {
            self.rename_go = Some(true);
        } else if escape {
            self.rename_go = Some(false);
        }
        // The field has to see the letters and the backspaces it is given, or the card would show
        // the old name while the reader types a new one. Only the frames before the field holds
        // the focus are stopped here: those keys would otherwise fall through to the document,
        // and once it holds the focus the page stops taking the keyboard by itself (it owns it
        // only while no other widget has claimed it).
        if !self.rename_focused {
            ctx.input_mut(|input| input.events.retain(|event| !is_typing(event)));
        }
        true
    }
}

#[cfg(test)]
#[path = "rename_card_tests.rs"]
mod tests;

/// Text, paste, cut, and any key: while the card is up, nothing may reach the document.
fn is_typing(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Cut | egui::Event::Key { .. }
    )
}
