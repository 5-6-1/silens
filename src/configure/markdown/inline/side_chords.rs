//! The formatting chords, taken out of the frame so the page cannot read them twice.
//!
//! Looking with `key_pressed` left the press in place, so the page below typed the letter as well
//! as running the command. These helpers take the key event and remove its matching text event
//! from the frame before the page sees it.

use super::MarkdownRender;
use super::side::LinkAsk;
use crate::configure::markdown::format::Format;
use crate::configure::Command;
impl MarkdownRender {
    /// Read the formatting chords into commands the shell runs on the active buffer.
    ///
    /// Ctrl+B, Ctrl+I and Ctrl+Shift+X become [`Command::Format`]; Ctrl+K asks this session for a
    /// link and consumes the press without touching the buffer. The commands are collected rather
    /// than run here: the buffer belongs to the shell, not to a renderer that borrows the page.
    pub(crate) fn chord_commands(
        &mut self, ctx: &egui::Context, selection: &str, editable: bool,
    ) -> Option<Vec<Command>> {
        let mut commands = Vec::new();
        let command = ctx.input(|input| input.modifiers.command);
        let shift = ctx.input(|input| input.modifiers.shift);
        if !command {
            return None;
        }
        if shift {
            // Ctrl+Shift+X strikes the selection through. The Shift form is asked for first:
            // `consume_key` matches modifiers loosely, so the plain chord would swallow it too.
            if take(ctx, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::X) {
                return Some(vec![Command::Format(Format::Strike)]);
            }
            return None;
        }
        for (key, format) in [(egui::Key::B, Format::Bold), (egui::Key::I, Format::Italic)] {
            if take(ctx, egui::Modifiers::COMMAND, key) {
                commands.push(Command::Format(format));
            }
        }
        // Ctrl+K asks instead of inserting an empty link: the address is the one thing the source
        // cannot supply.
        if commands.is_empty() && take(ctx, egui::Modifiers::COMMAND, egui::Key::K) {
            if editable {
                self.set_link_ask(
                    ctx,
                    Some(LinkAsk { text: selection.to_owned(), url: String::new(), opened: 0.0 }),
                );
                ctx.request_repaint();
            }
            return Some(commands);
        }
        (!commands.is_empty()).then_some(commands)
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
