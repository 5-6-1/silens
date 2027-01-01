//! Where the mode meets the frame: the session publishes the setting, the input path asks for it.
//!
//! Keeping this apart from the translator means the rules stay testable without egui, and the
//! one piece of shared state (which mode the current view is in) has a single owner: the session.

use super::doc::Doc;
use super::helix::Mode;
use super::helix_rest::Press;
use crate::configure::input_facts::InputFacts;
use crate::configure::plain::session::PlainSession;

// The slots, the mode and the cards are looked up in `helix_state`; re-exported here so the rest
// of the app keeps one path per lookup.
pub(crate) use super::helix_search::set_message;
pub(crate) use super::helix_state::{
    close_menu, current_mode, enabled, leave_insert, menu, menu_wants_a_key, modal, pending_text,
    publish, publish_caret, set_menu, state, store_state,
};
#[cfg(test)]
pub(crate) use super::helix_state::{search_state, set_search_state};
// The selection count and the extra selections live in `helix_multi`, beside the state they read.
#[cfg(test)]
pub(crate) use super::helix_multi::selection_count;
pub(crate) use super::helix_multi::selection_positions;

/// The cell the block cursor covers, or `None` when helix is off.
///
/// It comes from the one selection (`super::helix_state::selection`), which the document's own
/// caret is only a mirror of — so the block cannot disagree with the band it sits in.
pub(crate) fn cursor_at(session: &PlainSession, doc: &Doc) -> Option<usize> {
    super::helix_state::selection(session).map(|sel| sel.cursor(doc))
}

/// The extra selections: hx's own live in the translator, the ordinary table's on the document.
pub(crate) fn others(session: &PlainSession, doc: &Doc) -> Vec<super::helix::Range> {
    let mut all = super::helix_state::selection(session).map(|sel| sel.others).unwrap_or_default();
    all.extend(doc.multi().iter().copied()); // drawn the same way as hx's own selections
    all
}

/// Feed this frame's keys to the translator. Returns whether the document changed.
///
/// Text events carry the characters (`h`, `d`, `3`); named keys only matter for Escape. Chords
/// such as Ctrl+S never reach here — the action layer runs earlier and consumes them.
pub(crate) fn keys(ctx: &egui::Context, session: &mut PlainSession, doc: &mut Doc) -> bool {
    let input = InputFacts::capture(ctx);
    let mut changed = false;
    // One key press at a time: a frame can carry several when keys arrive faster than a repaint,
    // and a prefix has to own the key that follows it. Resolving them in one pass let the second
    // keystroke of `mi` or `gw` reach the translator as a command of its own.
    for pass in 0..64 {
        changed |= keys_once(ctx, &input, session, doc, pass == 0);
        if !super::helix_burst::pending(session) {
            break;
        }
    }
    changed
}

fn keys_once(
    ctx: &egui::Context, input: &InputFacts<'_>, session: &mut PlainSession, doc: &mut Doc,
    first_pass: bool,
) -> bool {
    if !enabled(session) {
        return false;
    }
    // While inserting, the editor owns the keys; only Escape comes through.
    let inserting = current_mode(session) == Mode::Insert;
    let (chars, escape, enter, backspace) = if first_pass {
        super::helix_burst::read_events(input, inserting)
    } else {
        // The later passes work the bur: `burst` hands them one key press at a time.
        (Vec::new(), false, false, false)
    };

    // One key press at a time, even when the frame brought several.
    let (chars, escape, enter, backspace) =
        super::helix_burst::next(ctx, session, chars, escape, enter, backspace);
    // `Ctrl-` and `Alt-` chords carry no text, so the translator's table cannot reach them.
    // They belong to the frame, not to a key press: a second pass must not fire them again.
    let chords = if first_pass {
        super::helix_chords::read(input, inserting)
    } else {
        super::helix_chords::Chords::default()
    };
    if chars.is_empty() && !escape && !enter && !backspace && chords.is_empty() {
        return false;
    }
    super::helix_rest::read_rest(
        ctx,
        session,
        doc,
        Press { chars, escape, enter, backspace, chords },
    )
}
