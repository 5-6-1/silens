//! One key press at a time.
//!
//! A frame can carry several characters — keys that arrived faster than a repaint, or a foreign
//! keyboard that batches — and hx still resolves one press per keymap lookup. Reading a frame as a
//! batch skipped every prefix that owns its keys from outside the translator: `m` then `i` in one
//! frame entered insert mode, because match mode is only consulted once per frame and the `i`
//! reached the translator as `insert`. Carrying the rest of the burst to the next pass is what keeps
//! ``mi[`` and `gw as` behaving the same at any typing speed.
use crate::configure::plain::session;
use egui::{Context, Ui};

/// The key presses of a frame that have not been resolved yet, with the named-key flags that belong
/// to the last of them.
#[derive(Clone, Default)]
pub(crate) struct Burst {
    queued: Vec<char>,
    enter: bool,
    backspace: bool,
    escape: bool,
}

/// Whether the burst still holds a press for the next pass.
pub(crate) fn pending(ctx: &Context) -> bool {
    session::with(ctx, |session| !session.burst.queued.is_empty())
}

/// Take the next press, holding the rest (and the named keys, which belong to the last of them).
///
/// The return shape is the caller's: `(chars, escape, enter, backspace)`.
pub(crate) fn next(
    ctx: &Context, chars: Vec<char>, escape: bool, enter: bool, backspace: bool,
) -> (Vec<char>, bool, bool, bool) {
    let (out, more) = session::with(ctx, |session| {
        let held = &mut session.burst;
        held.queued.extend(chars);
        held.enter |= enter;
        held.backspace |= backspace;
        held.escape |= escape;
        if held.queued.is_empty() {
            let out = (Vec::new(), held.escape, held.enter, held.backspace);
            *held = Burst::default();
            return (out, false);
        }
        let one = vec![held.queued.remove(0)];
        if !held.queued.is_empty() {
            // More to come: the named keys belong to the last of them, so this press gets none.
            return ((one, false, false, false), true);
        }
        let out = (one, held.escape, held.enter, held.backspace);
        *held = Burst::default();
        (out, false)
    });
    if more {
        ctx.request_repaint();
    }
    out
}

/// The characters and named keys of this frame's events.
pub(crate) fn read_events(ui: &Ui, inserting: bool) -> (Vec<char>, bool, bool, bool) {
    ui.input(|input| {
        let mut chars = Vec::new();
        let mut escape = false;
        let mut enter = false;
        let mut backspace = false;
        for event in &input.events {
            match event {
                // A chord is not a character. Holding Alt on a real keyboard delivers `Key::Period`
                // (which `helix_chords` reads as `Alt-.`) *and* a `Text(".")` event, so the plain
                // character path typed a `.` on top of the repeat — which is why `Alt-.` looked
                // exactly like `.`. Ctrl chords are rewritten by the platform before they get here,
                // so only Alt has to be filtered.
                egui::Event::Text(text) if !inserting && !input.modifiers.alt => {
                    chars.extend(text.chars());
                }
                // Escape is read while inserting too: it is the one key that leaves insert mode,
                // and gating it on `!inserting` is why Escape used to do nothing there.
                egui::Event::Key { key, pressed: true, modifiers, .. } => match key {
                    egui::Key::Escape if !modifiers.command => escape = true,
                    // The prompt takes these two; a command never starts with them, so reading
                    // them here cannot steal a key from the translator.
                    egui::Key::Enter if !inserting => enter = true,
                    egui::Key::Backspace if !inserting => backspace = true,
                    _ => {}
                },
                _ => {}
            }
        }
        (chars, escape, enter, backspace)
    })
}

#[cfg(test)]
#[path = "helix_burst_tests.rs"]
mod tests;
