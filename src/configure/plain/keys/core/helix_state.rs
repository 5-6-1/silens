//! Where the translator's state lives: the plain session keeps it, and these accessors read it.
//!
//! The key path (`helix_run`) and the drawing path (the status strip, the prompt row, the cards)
//! both come here, so there is one spelling for each lookup. The session belongs to the tab's
//! configuration instance, so two tabs never see each other's mode, selection, prompt or card, and
//! a configuration switch or a closed tab drops them with the instance.
//!
//! Every accessor below takes the session explicitly; the caller owns the borrow for the span it
//! needs, so there is no shared lock and no hidden slot beside the egui context.

use super::doc::Doc;
use super::helix::{Helix, Mode, Range};
use super::helix_menu::Menu;
#[cfg(test)]
use super::helix_search;
use crate::configure::plain::session::PlainSession;

/// The prompt, the last search and the message for the prompt row, as a copy.
#[cfg(test)]
pub(crate) fn search_state(session: &PlainSession) -> helix_search::State {
    session.search.clone()
}

#[cfg(test)]
pub(crate) fn set_search_state(session: &mut PlainSession, state: helix_search::State) {
    session.search = state;
}

/// The prefix card that is open this frame, if any.
pub(crate) fn menu(session: &PlainSession) -> Option<Menu> {
    session.menu.clone()
}

pub(crate) fn set_menu(session: &mut PlainSession, menu: Menu) {
    session.menu = Some(menu);
}

pub(crate) fn close_menu(session: &mut PlainSession) {
    session.menu = None;
}

/// Called by the app each frame, beside everything else it configures.
pub(crate) fn publish(session: &mut PlainSession, enabled: bool) {
    session.helix_enabled = enabled;
}

pub(crate) fn enabled(session: &PlainSession) -> bool {
    session.helix_enabled
}

pub(crate) fn current_mode(session: &PlainSession) -> Mode {
    session.helix.mode
}

/// The translator's state as a copy, for callers that run a whole key press on it.
///
/// The session keeps its own copy while the caller works: helpers called from the middle of a key
/// press (register reads, insert replays) consult the session, not the caller's working copy.
pub(crate) fn state(session: &PlainSession) -> Helix {
    session.helix.clone()
}

/// Replace the session's translator state, the way the checkpoints between key stages do.
pub(crate) fn store_state(session: &mut PlainSession, state: Helix) {
    session.helix = state;
}

/// The selection this frame draws and edits — the ONE place it comes from.
///
/// The document keeps its own caret and selection as a mirror, because the text buffer needs them to
/// type and to follow an undo; nothing that draws reads that mirror any more. A band and the block
/// over it therefore cannot come from two different places, which is how the block once sat one
/// cell off a reversed selection and how insert typing left it frozen.
pub(crate) struct Selections {
    pub(crate) primary: Range,
    pub(crate) others: Vec<Range>,
}

impl Selections {
    /// The cell the cursor sits on, the way hx's `Range::cursor` picks it.
    pub(crate) fn cursor(&self, doc: &Doc) -> usize {
        self.primary.cursor(doc)
    }
}

/// The selection in force, or `None` when helix mode is off: then the buffer's own is the only one.
pub(crate) fn selection(session: &PlainSession) -> Option<Selections> {
    if !session.helix_enabled {
        return None;
    }
    let state = &session.helix;
    Some(Selections { primary: state.range, others: state.others.clone() })
}

/// Where the caret is, for everything that needs a position rather than a range.
///
/// A reversed range's two ends are different characters: the buffer's caret is the document-order
/// end, the cursor is the other one. Reading `doc.caret()` for the status line or the scroll
/// follow therefore describes a different cell than the block the reader sees, so every display
/// reader asks here instead.
pub(crate) fn caret(session: &PlainSession, doc: &Doc) -> usize {
    selection(session).map_or_else(|| doc.caret(), |sel| sel.cursor(doc))
}

/// The caret for a display frame that may have no session: the buffer's own is the only truth
/// then, and the session's selection is the one truth when it is there.
pub(crate) fn frame_caret(session: Option<&PlainSession>, doc: &Doc) -> usize {
    session.map_or_else(|| buffer_caret(doc), |session| caret(session, doc))
}

/// The selection a display frame draws, when it has a session.
pub(crate) fn frame_selection(session: Option<&PlainSession>) -> Option<Selections> {
    session.and_then(selection)
}

/// The mode a display frame reports, when it has a session.
pub(crate) fn frame_mode(session: Option<&PlainSession>) -> Mode {
    session.map_or(Mode::Normal, current_mode)
}

/// Whether a display frame draws the block caret, when it has a session.
pub(crate) fn frame_block_caret(session: Option<&PlainSession>) -> bool {
    session.is_some_and(block_caret)
}

/// The extra selections a display frame draws, when it has a session.
pub(crate) fn frame_others(session: Option<&PlainSession>, doc: &Doc) -> Vec<Range> {
    session.map_or_else(Vec::new, |session| super::helix_run::others(session, doc))
}

/// Publish the buffer's caret into the one selection, for the edits that do not go through a command.
///
/// Typing in insert mode moves the text buffer's caret; without this the drawn block would keep
/// pointing at where the session started. Publishing keeps the document and the selection saying the
/// same thing at the end of every frame.
pub(crate) fn publish_caret(session: &mut PlainSession, doc: &Doc) {
    let caret = doc.caret();
    if session.helix.mode != Mode::Insert {
        return;
    }
    if session.helix_enabled && !session.helix.others.is_empty() {
        return;
    }
    session.helix.range = Range::point(caret);
}

/// Put the one selection where a pointer press landed, and mirror it into the buffer.
///
/// The drawn block (and the status line, and the scroll follow) read the selection, not the
/// buffer's caret, so a click that only moved `doc` left the block where it was: the reader saw
/// the real cursor move while the visible one stood still, and the next `j` proved which was
/// true. A click is the other direction of `publish_caret` — the pointer names a byte, so the
/// selection is written first and the buffer is synced from it.
///
/// `extend` keeps the anchor, which is what a drag or a shifted click means. Returns false when
/// helix mode is off, so the caller can do the plain move itself.
pub(crate) fn place_pointer(
    session: &mut PlainSession, doc: &mut Doc, at: usize, extend: bool,
) -> bool {
    if !enabled(session) {
        return false;
    }
    let at = at.min(doc.len());
    let anchor = if extend { session.helix.range.anchor } else { at };
    let range = Range::new(anchor, at);
    place(session, doc, range);
    true
}

/// Put the one selection on a span the pointer chose (a double click names a word).
pub(crate) fn place_span(
    session: &mut PlainSession, doc: &mut Doc, from: usize, to: usize,
) -> bool {
    if !enabled(session) {
        return false;
    }
    let (from, to) = (from.min(doc.len()), to.min(doc.len()));
    place(session, doc, Range::new(from, to));
    true
}

/// Write one range as the only selection, mirror it into the buffer, and store it.
fn place(session: &mut PlainSession, doc: &mut Doc, range: Range) {
    // A click is one cursor again, the way it is in hx: the extra selections go.
    session.helix.range = range;
    session.helix.others.clear();
    super::helix_apply::sync(doc, range);
}

/// The keys waiting for the rest of their command, for the prompt line under the status strip.
pub(crate) fn pending_text(session: &PlainSession) -> Option<String> {
    session.helix.pending_text()
}

/// Whether a prefix card is waiting for the reader's next key.
pub(crate) fn menu_wants_a_key(session: &PlainSession) -> bool {
    menu(session).is_some_and(|menu| menu.is_goto() || menu.is_match())
}

/// Whether plain keys belong to the translator this frame (as opposed to being typed).
/// Normal and select modes show the cursor as a block over one character, so the thin line the
/// editor draws for insert mode would double it up.
pub(crate) fn block_caret(session: &PlainSession) -> bool {
    enabled(session) && current_mode(session) != Mode::Insert
}

pub(crate) fn modal(session: &PlainSession) -> bool {
    enabled(session) && current_mode(session) != Mode::Insert
}

/// The buffer's own caret, for the window that has no helix selection at all.
///
/// With helix mode off the buffer is the only truth there is, and this is the single door the
/// display is allowed to use for it: `helix_truth_tests` forbids the display from reading
/// `doc.caret()` anywhere else, because with helix ON that value is a mirror (a reversed range is
/// written back in document order) and the drawn block would land on a different cell than the
/// band.
pub(crate) fn buffer_caret(doc: &Doc) -> usize {
    doc.caret()
}
/// Leave inserting mode, as Escape does.
///
/// The completion list takes Escape before the translator gets it (the list runs earlier in the
/// frame), so it asks for this instead: one Escape always ends the same way.
pub(crate) fn leave_insert(session: &mut PlainSession) {
    session.helix.set_mode(Mode::Normal);
}

#[cfg(test)]
#[path = "helix_truth_tests.rs"]
mod truth_tests;
