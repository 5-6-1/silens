//! The formatting chords, taken out of the frame so the page cannot read them twice.
//!
//! `key_pressed` looks without taking: the page below still sees the press and types the letter
//! into the buffer, so `Ctrl+E` used to wrap the selection in backticks *and* insert an `e`.

use crate::*;

impl App {
    /// Take the formatting chords while the Markdown configuration is in force.
    ///
    /// Returns `true` when a chord fired, so the caller stops and the same press cannot also open
    /// the sidebar (Ctrl+B). Ctrl+K waits for the link dialog and is listed last so a dialog that
    /// opens this frame does not also read the next key.
    pub(crate) fn format_chords(&mut self, ctx: &egui::Context) -> bool {
        use crate::configure::markdown::format::Format;
        if !self.is_markdown_config() {
            return false;
        }
        let command = ctx.input(|input| input.modifiers.command);
        let shift = ctx.input(|input| input.modifiers.shift);
        if !command {
            return false;
        }
        if shift {
            // Ctrl+Shift+X strikes the selection through. The Shift form is asked for first:
            // `consume_key` matches modifiers loosely, so the plain chord would swallow it too.
            if take(ctx, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::X) {
                self.format_selection(Format::Strike);
                return true;
            }
            return false;
        }
        let mut taken = false;
        for (key, format) in [(egui::Key::B, Format::Bold), (egui::Key::I, Format::Italic)] {
            if take(ctx, egui::Modifiers::COMMAND, key) {
                self.format_selection(format);
                taken = true;
            }
        }
        if !taken && take(ctx, egui::Modifiers::COMMAND, egui::Key::E) {
            self.format_selection(Format::Code);
            taken = true;
        }
        // Ctrl+K asks instead of inserting an empty link: the address is the one thing the source
        // cannot supply.
        if !taken && take(ctx, egui::Modifiers::COMMAND, egui::Key::K) {
            self.open_link_dialog(ctx);
            taken = true;
        }
        taken
    }
}

/// Take one chord out of this frame's input: the key press and the character it would have typed.
///
/// `consume_key` returns whether the chord was there and removes the key event; the text event that
/// egui produced for the same physical press has to go too, or the letter still lands in the page.
fn take(ctx: &egui::Context, modifiers: egui::Modifiers, key: egui::Key) -> bool {
    if !ctx.input_mut(|input| input.consume_key(modifiers, key)) {
        return false;
    }
    let typed = ctx.input(|input| {
        input.events.iter().find_map(|event| match event {
            egui::Event::Text(text) if text.eq_ignore_ascii_case(key.name()) => Some(text.clone()),
            _ => None,
        })
    });
    if let Some(typed) = typed {
        ctx.input_mut(|input| {
            input.events.retain(|event| !matches!(event, egui::Event::Text(text) if *text == typed))
        });
    }
    true
}
