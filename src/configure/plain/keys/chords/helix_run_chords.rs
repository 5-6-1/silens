//! The Ctrl/Alt chords the translator runs itself, kept apart so the key loop stays readable.

use super::doc::Doc;
use super::helix::Helix;
use super::helix_chords::Chords;
use super::helix_search::set_message;
use crate::configure::plain::session::PlainSession;

/// Runs the chords that act on the document or the view instead of on the selection.
pub(super) fn run(
    session: &mut PlainSession, doc: &mut Doc, state: &mut Helix, chords: &Chords,
) -> bool {
    let mut changed = false;
    if let Some(delta) = chords.bump {
        changed |= super::helix_number::keys(doc, state, delta);
    }
    if let Some(forward) = chords.jump {
        changed |= super::helix_jump::keys(session, doc, state, forward);
    }
    if chords.save_selection {
        super::helix_jump::save(session, state);
        set_message(session, "Selection saved to jumplist".to_owned());
    }
    if chords.comment {
        changed |= super::helix_comment::keys(session, doc, state);
    }
    // `Ctrl-e` / `Ctrl-y`: the view moves a row, the caret keeps its seat.
    changed
}
