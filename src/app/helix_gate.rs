//! What takes over the bottom row while it waits — hx's `"` register name, its `:` command line,
//! its `m` prefix card, and the search prompt. They are prompts rather than edits, so none of them
//! belongs in the translator, and every one of them has to be read before the key that opened them
//! reaches it.

use super::doc::Doc;
use super::helix::Helix;
use super::{
    helix_command, helix_indent, helix_label, helix_macro, helix_match, helix_picker,
    helix_register, helix_run, helix_select,
};

/// Hand the keys to whichever prompt is up. `Some(consumed)` means it took them; `None` means the
/// translator should see them, which is the ordinary case.
pub(crate) fn keys(
    ctx: &egui::Context, chars: &[char], enter: bool, backspace: bool, escape: bool,
) -> Option<bool> {
    if let Some(done) = helix_command::keys(ctx, chars, enter, backspace, escape) {
        return Some(done);
    }
    if let Some(done) = helix_picker::keys(ctx, chars, enter, backspace, escape) {
        return Some(done);
    }
    // A stage that is already waiting for a character owns the next key: typing `"` after `ms`
    // means "wrap in quotes", not "pick a register", and the same goes for the `s` / `K` prompts.
    if helix_match::pending(ctx).is_some() || helix_select::line(ctx).is_some() {
        return None;
    }
    let mut registers = helix_register::read_state(ctx);
    let done = helix_register::keys(&mut registers, chars, escape);
    helix_register::write_state(ctx, registers);
    done
}

/// The prompts that finish their work on the document itself: `m` (match mode), `>` / `<` (indent)
/// and `s` / `K` / `A-K` (the selection prompts). They write the translator's state back before
/// returning, because the caller only gets `Some(consumed)` and returns with it.
pub(crate) fn document_keys(
    ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, keys: &helix_select::Keys, remove: bool,
) -> Option<bool> {
    let done = if let Some(done) = helix_match::keys(ctx, doc, state, keys.chars, keys.escape) {
        done
    } else if let Some(done) = helix_indent::keys(ctx, doc, state, keys.chars) {
        done
    } else {
        helix_select::keys(ctx, doc, state, keys, remove)?
    };
    let stored = state.clone();
    ctx.data_mut(|data| data.insert_temp(helix_run::state_id(), stored));
    Some(done)
}

/// What the prompt row above the status strip shows: the query being typed, else the note a
/// command left behind. The keys a command is still waiting for are the status bar's business —
/// see `prompt_pending`.
/// The query a prompt is building, if one is up. It is typed at the left of the prompt row, the way
/// hx prints `/`, `:` and its selection prompts where a reader starts reading.
pub(crate) fn prompt_query(ctx: &egui::Context) -> Option<String> {
    let state = helix_run::search_state(ctx);
    if let Some(prompt) = &state.prompt {
        return Some(format!("search:{}", prompt.text));
    }
    if let Some(line) = helix_command::line(ctx) {
        return Some(line);
    }
    if let Some(line) = helix_picker::prompt(ctx) {
        return Some(line);
    }
    if let Some(line) = helix_select::line(ctx) {
        return Some(line);
    }
    if let Some(line) = helix_label::prompt(ctx) {
        return Some(line);
    }
    helix_macro::pending(ctx)
}

/// The note a command leaves behind — "Wrapped around document", "no selections remaining",
/// "macro @a is empty" — which belongs where the reader was typing, i.e. the prompt row.
pub(crate) fn prompt_message(ctx: &egui::Context) -> Option<String> {
    helix_run::search_state(ctx).message.clone()
}

/// The keys a command is still waiting for, and the count in front of them: what a reader calls
/// the buffer (`3`, then `2g`, then `f`). hx prints them at the right of its prompt row; here they
/// live in the middle of the status bar, where the eye lands while typing.
pub(crate) fn prompt_pending(ctx: &egui::Context) -> Option<String> {
    if let Some(line) = helix_register::prompt(ctx) {
        return Some(line.to_owned());
    }
    if let Some(line) = helix_match::pending(ctx) {
        return Some(line.to_owned());
    }
    helix_run::pending_text(ctx)
}

#[cfg(test)]
pub(crate) fn prompt_line(ctx: &egui::Context) -> Option<String> {
    if let Some(line) = prompt_query(ctx) {
        return Some(line);
    }
    let state = helix_run::search_state(ctx);
    if let Some(message) = &state.message {
        return Some(message.clone());
    }
    if let Some(line) = helix_register::prompt(ctx) {
        return Some(line.to_owned());
    }
    if let Some(line) = helix_match::pending(ctx) {
        return Some(line.to_owned());
    }
    helix_run::pending_text(ctx)
}
