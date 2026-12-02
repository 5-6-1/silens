//! The "unsaved changes" card: what it lists, what each answer does, and the keys that answer it.
//!
//! The card is drawn by `overlays`, but its answers live here because two things ask for them: the
//! mouse (buttons) and the keyboard. Before this, only the mouse could answer, so a reader who
//! closed a tab with the keyboard was stuck in front of a card that ignored Enter and Esc — and
//! every key they pressed was typed into the document behind it.

use crate::*;

impl App {
    /// The tabs the card is about: one for a tab, every dirty document for the window.
    pub(crate) fn pending_targets(&self, pending: Pending) -> Vec<usize> {
        match pending {
            Pending::CloseTab(index) => vec![index],
            Pending::Quit => {
                (0..self.tabs.len()).filter(|index| self.state[*index].edit.dirty).collect()
            }
        }
    }

    /// Do what the answer says: 1 saves, 2 throws the edits away, 3 forgets the whole thing.
    pub(crate) fn answer_pending(&mut self, choice: u8, ctx: &egui::Context) {
        let Some(pending) = self.pending else {
            return;
        };
        let targets = self.pending_targets(pending);
        match choice {
            1 => {
                let saved = match pending {
                    Pending::CloseTab(index) => self.save_tab(index),
                    Pending::Quit => self.save_all_dirty(),
                };
                if saved {
                    self.pending = None;
                    self.finish_pending(pending, ctx);
                }
            }
            2 => {
                // Discarding must clear the marks, otherwise the close guard cancels the very
                // close the reader just confirmed.
                for index in &targets {
                    // Forget the backup too, or the next launch offers the discarded buffer again.
                    self.forget_backup(*index);
                    if let Some(state) = self.state.get_mut(*index) {
                        state.edit.dirty = false;
                    }
                }
                self.pending = None;
                self.finish_pending(pending, ctx);
            }
            3 => self.pending = None,
            _ => {}
        }
    }

    /// Answer the card from the keyboard, and return whether a card took the keys.
    ///
    /// Everything typed while the card is up is swallowed: the card is modal, so nothing may reach
    /// the document behind it. Enter is the safe answer (save), Esc is the timid one (cancel).
    pub(crate) fn pending_keys(&mut self, ctx: &egui::Context) -> bool {
        if self.pending.is_none() {
            return false;
        }
        let (enter, escape, plain) = ctx.input(|input| {
            let plain = !input.modifiers.command && !input.modifiers.ctrl && !input.modifiers.alt;
            (input.key_pressed(egui::Key::Enter), input.key_pressed(egui::Key::Escape), plain)
        });
        // `S`, `D` and `C` are the mnemonics printed on the buttons.
        let (save, discard, cancel) = ctx.input(|input| {
            (
                plain && input.key_pressed(egui::Key::S),
                plain && input.key_pressed(egui::Key::D),
                plain && input.key_pressed(egui::Key::C),
            )
        });
        ctx.input_mut(|input| input.events.retain(|event| !is_typing(event)));
        let choice = if enter || save {
            1
        } else if discard {
            2
        } else if escape || cancel {
            3
        } else {
            0
        };
        if choice != 0 {
            self.answer_pending(choice, ctx);
        }
        true
    }
}

/// The events that would reach the document: text, paste, cut, and the editing keys.
fn is_typing(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Text(_)
            | egui::Event::Paste(_)
            | egui::Event::Cut
            | egui::Event::Key {
                key: egui::Key::Backspace
                    | egui::Key::Delete
                    | egui::Key::Enter
                    | egui::Key::Tab
                    | egui::Key::Escape
                    | egui::Key::S
                    | egui::Key::D
                    | egui::Key::C,
                ..
            }
    )
}

#[cfg(test)]
#[path = "pending_card_tests.rs"]
mod tests;
