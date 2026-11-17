//! Where the mode meets the frame: the app publishes the setting, the input path asks for it.
//!
//! Keeping this apart from the translator means the rules stay testable without egui, and the
//! one piece of shared state (which mode the current view is in) has a single owner: the app.

use super::doc::Doc;
use super::helix::{Helix, Key, Mode};
use super::helix_apply::apply;
use super::helix_menu::Menu;

fn mode_id() -> egui::Id {
    egui::Id::unique("just-open/helix")
}

fn state_id() -> egui::Id {
    egui::Id::unique("just-open/helix-state")
}

fn menu_id() -> egui::Id {
    egui::Id::unique("just-open/helix-menu")
}

/// The prefix card that is open this frame, if any.
pub(crate) fn menu(ctx: &egui::Context) -> Option<Menu> {
    ctx.data(|data| data.get_temp::<Menu>(menu_id()))
}

pub(crate) fn set_menu(ctx: &egui::Context, menu: Menu) {
    ctx.data_mut(|data| data.insert_temp(menu_id(), menu));
}

pub(crate) fn close_menu(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<Menu>(menu_id()));
}

/// Called by the app each frame, beside everything else it configures.
pub(crate) fn publish(ctx: &egui::Context, enabled: bool) {
    ctx.data_mut(|data| data.insert_temp(mode_id(), enabled));
}

pub(crate) fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(mode_id()).unwrap_or(false))
}

pub(crate) fn current_mode(ctx: &egui::Context) -> Mode {
    ctx.data(|data| data.get_temp::<Helix>(state_id()).map_or(Mode::Normal, |state| state.mode))
}

/// The keys waiting for the rest of their command, for the prompt line under the status strip.
pub(crate) fn pending_text(ctx: &egui::Context) -> Option<String> {
    ctx.data(|data| data.get_temp::<Helix>(state_id())).and_then(|state| state.pending_text())
}

/// Whether a prefix card is waiting for the reader's next key.
pub(crate) fn menu_wants_a_key(ctx: &egui::Context) -> bool {
    menu(ctx).is_some_and(|menu| menu.is_goto())
}

/// Whether plain keys belong to the translator this frame (as opposed to being typed).
/// Normal and select modes show the cursor as a block over one character, so the thin line the
/// editor draws for insert mode would double it up.
pub(crate) fn block_caret(ctx: &egui::Context) -> bool {
    enabled(ctx) && current_mode(ctx) != Mode::Insert
}

pub(crate) fn modal(ctx: &egui::Context) -> bool {
    enabled(ctx) && current_mode(ctx) != Mode::Insert
}

/// Leave inserting mode, as Escape does.
///
/// The completion list takes Escape before the translator gets it (the list runs earlier in the
/// frame), so it asks for this instead: one Escape always ends the same way.
pub(crate) fn leave_insert(ctx: &egui::Context) {
    let mut state: Helix =
        ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    state.set_mode(Mode::Normal);
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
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
    // A click moves the document's caret behind the translator's back; adopt it so the next key
    // starts from where the reader actually is.
    let doc_says = match doc.selection() {
        Some((from, to)) => (from, to),
        None => (doc.caret(), doc.caret()),
    };
    if (state.range.anchor, state.range.head) != doc_says
        && doc_says.0 <= doc.len()
        && doc_says.1 <= doc.len()
    {
        state.range = super::helix::Range::new(doc_says.0, doc_says.1);
        state.range.linewise = false;
    }

    // A card left over from a prefix key closes as soon as the reader types the next one. The
    // `g` of `gg` is that next key, so remember the card was up before closing it.
    let card_was_up = menu_wants_a_key(ctx);
    if card_was_up && !chars.is_empty() {
        close_menu(ctx);
    }
    // `Space` opens the card of what can be done to the file; the space itself is not a command.
    if state.mode == Mode::Normal && chars == [char::from(b' ')] {
        // The same key twice closes the card it opened.
        if menu(ctx).is_some() {
            close_menu(ctx);
        } else {
            set_menu(ctx, Menu::space());
        }
        return false;
    }
    // `g` begins a jump: show the keys that may follow it, then let the translator have the `g`.
    if state.mode == Mode::Normal && chars == ['g'] && !card_was_up {
        set_menu(ctx, Menu::goto());
    }

    // The paste buffer is the document's own yank, kept in the translator so `p` works without
    // the system clipboard (which a click elsewhere can change under us).
    let mut paste = state.paste.clone();
    for ch in chars {
        if let Some(step) = state.feed(Key::Char(ch)) {
            let done = apply(doc, step, &mut state, Some(&paste));
            if let Some(text) = done.yanked {
                paste = text.clone();
                state.paste = text.clone();
                ctx.copy_text(text);
            }
            changed |= done.changed;
        }
        if std::env::var_os("JUST_OPEN_HELIX_LOG").is_some() {
            eprintln!(
                "[helix] {ch:?} mode {:?} anchor {} caret {} selection {:?}",
                state.mode,
                state.range.anchor,
                doc.caret(),
                doc.selection()
            );
        }
    }
    if escape && let Some(step) = state.feed(Key::Escape) {
        changed |= apply(doc, step, &mut state, Some(&paste)).changed;
    }
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
    changed
}
