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
use crate::configure::plain::session::PlainSession;

/// Hand the keys to whichever prompt is up. `Some(consumed)` means it took them; `None` means the
/// translator should see them, which is the ordinary case.
pub(crate) fn keys(
    session: &mut PlainSession, chars: &[char], enter: bool, backspace: bool, escape: bool,
) -> Option<bool> {
    if let Some(done) = helix_command::keys(session, chars, enter, backspace, escape) {
        return Some(done);
    }
    if let Some(done) = helix_picker::keys(session, chars, enter, backspace, escape) {
        return Some(done);
    }
    // A stage that is already waiting for a character owns the next key: typing `"` after `ms`
    // means "wrap in quotes", not "pick a register", and the same goes for the `s` / `K` prompts.
    if helix_match::pending(session).is_some() || helix_select::line(session).is_some() {
        return None;
    }
    let mut registers = helix_register::read_state(session);
    let done = helix_register::keys(&mut registers, chars, escape);
    helix_register::write_state(session, registers);
    done
}

/// The prompts that finish their work on the document itself: `m` (match mode), `>` / `<` (indent)
/// and `s` / `K` / `A-K` (the selection prompts). They write the translator's state back before
/// returning, because the caller only gets `Some(consumed)` and returns with it.
pub(crate) fn document_keys(
    session: &mut PlainSession, doc: &mut Doc, state: &mut Helix, keys: &helix_select::Keys,
    remove: bool,
) -> Option<bool> {
    let done = if let Some(done) = helix_match::keys(session, doc, state, keys.chars, keys.escape) {
        done
    } else if let Some(done) = helix_indent::keys(session, doc, state, keys.chars) {
        done
    } else {
        helix_select::keys(session, doc, state, keys, remove)?
    };
    let stored = state.clone();
    super::helix_state::store_state(session, stored);
    Some(done)
}

/// What the prompt row above the status strip shows: the query being typed, else the note a
/// command left behind. The keys a command is still waiting for are the status bar's business —
/// see `prompt_pending`.
/// The query a prompt is building, if one is up. It is typed at the left of the prompt row, the way
/// hx prints `/`, `:` and its selection prompts where a reader starts reading.
pub(crate) fn prompt_query(session: &mut PlainSession) -> Option<String> {
    if let Some(prompt) = &session.search.prompt {
        return Some(format!("search:{}", prompt.text));
    }
    if let Some(line) = helix_command::line(session) {
        return Some(line);
    }
    if let Some(line) = helix_picker::prompt(session) {
        return Some(line);
    }
    if let Some(line) = helix_select::line(session) {
        return Some(line);
    }
    if let Some(line) = helix_label::prompt(session) {
        return Some(line);
    }
    helix_macro::pending(session)
}

/// The note a command leaves behind — "Wrapped around document", "no selections remaining",
/// "macro @a is empty" — which belongs where the reader was typing, i.e. the prompt row.
pub(crate) fn prompt_message(session: &PlainSession) -> Option<String> {
    session.search.message.clone()
}

/// The keys a command is still waiting for, and the count in front of them: what a reader calls
/// the buffer (`3`, then `2g`, then `f`). hx prints them at the right of its prompt row; here they
/// live in the middle of the status bar, where the eye lands while typing.
pub(crate) fn prompt_pending(session: &mut PlainSession) -> Option<String> {
    if let Some(line) = helix_register::prompt(session) {
        return Some(line.to_owned());
    }
    if let Some(line) = helix_match::pending(session) {
        return Some(line.to_owned());
    }
    helix_run::pending_text(session)
}

#[cfg(test)]
pub(crate) fn prompt_line(session: &mut PlainSession) -> Option<String> {
    if let Some(line) = prompt_query(session) {
        return Some(line);
    }
    if let Some(message) = &session.search.message {
        return Some(message.clone());
    }
    if let Some(line) = helix_register::prompt(session) {
        return Some(line.to_owned());
    }
    if let Some(line) = helix_match::pending(session) {
        return Some(line.to_owned());
    }
    helix_run::pending_text(session)
}
