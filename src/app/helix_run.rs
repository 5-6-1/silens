//! Where the mode meets the frame: the app publishes the setting, the input path asks for it.
//!
//! Keeping this apart from the translator means the rules stay testable without egui, and the
//! one piece of shared state (which mode the current view is in) has a single owner: the app.

use super::doc::Doc;
use super::helix::{Helix, Key, Mode};
use super::helix_apply::apply;

fn mode_id() -> egui::Id {
    egui::Id::unique("just-open/helix")
}

fn state_id() -> egui::Id {
    egui::Id::unique("just-open/helix-state")
}

/// Called by the app each frame, beside everything else it configures.
pub(crate) fn publish(ctx: &egui::Context, enabled: bool) {
    ctx.data_mut(|data| data.insert_temp(mode_id(), enabled));
}

pub(crate) fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(mode_id()).unwrap_or(false))
}

pub(crate) fn current_mode(ctx: &egui::Context) -> Mode {
    ctx.data(|data| data.get_temp::<Helix>(state_id()).map_or(Mode::Normal, |state| state.mode()))
}

/// Whether plain keys belong to the translator this frame (as opposed to being typed).
pub(crate) fn modal(ctx: &egui::Context) -> bool {
    enabled(ctx) && current_mode(ctx) == Mode::Normal
}

/// Leave inserting mode, as Escape does.
///
/// The completion list takes Escape before the translator gets it (the list runs earlier in the
/// frame), so it asks for this instead: one Escape always ends the same way.
pub(crate) fn leave_insert(ctx: &egui::Context) {
    ctx.data_mut(|data| {
        let mut state = data.get_temp::<Helix>(state_id()).unwrap_or_default();
        state.set_mode(Mode::Normal);
        data.insert_temp(state_id(), state);
    });
}

/// Feed this frame's keys to the translator. Returns whether the document changed.
///
/// Text events carry the characters (`h`, `d`, `3`); named keys only matter for Escape. Chords
/// such as Ctrl+S never reach here — the action layer runs earlier and consumes them.
pub(crate) fn keys(ui: &egui::Ui, doc: &mut Doc) -> bool {
    let ctx = ui.ctx();
    if !enabled(ctx) {
        return false;
    }
    // While inserting, the editor owns the keys; only Escape comes through.
    let inserting = current_mode(ctx) == Mode::Insert;
    let (chars, escape) = ui.input(|input| {
        let mut chars = Vec::new();
        let mut escape = false;
        for event in &input.events {
            match event {
                egui::Event::Text(text) if !inserting => chars.extend(text.chars()),
                egui::Event::Key { key, pressed: true, modifiers, .. }
                    if *key == egui::Key::Escape && !modifiers.command =>
                {
                    escape = true
                }
                _ => {}
            }
        }
        (chars, escape)
    });
    if chars.is_empty() && !escape {
        return false;
    }

    let mut changed = false;
    let mut state = ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    for ch in chars {
        let step = state.feed(Key::Char(ch));
        if std::env::var_os("JUST_OPEN_HELIX_LOG").is_some() {
            eprintln!("[helix] {ch:?} -> {step:?} (mode {:?})", state.mode());
        }
        if let Some(step) = step {
            let paste = state.yank().to_owned();
            let done = apply(doc, step, Some(&paste));
            if let Some(text) = done.yanked {
                state.set_yank(text.clone());
                ctx.copy_text(text);
            }
            changed |= done.changed;
        }
    }
    if escape && let Some(step) = state.feed(Key::Escape) {
        changed |= apply(doc, step, None).changed;
    }
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
    changed
}
