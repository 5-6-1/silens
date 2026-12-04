//! Where the translator's state lives: one temp slot per piece, and the accessors that read it.
//!
//! The key path (`helix_run`) and the drawing path (the status strip, the prompt row, the cards)
//! both come here, so there is one spelling for each lookup. Keeping them apart from the key
//! handling is also what lets the run loop stay about keys rather than about egui's temp store.

use super::doc::Doc;
use super::helix::{Helix, Mode, Range};
use super::helix_menu::Menu;
use super::helix_search;

fn mode_id() -> egui::Id {
    egui::Id::unique("just-open/helix")
}

pub(crate) fn state_id() -> egui::Id {
    egui::Id::unique("just-open/helix-state")
}

fn menu_id() -> egui::Id {
    egui::Id::unique("just-open/helix-menu")
}

fn search_id() -> egui::Id {
    egui::Id::unique("just-open/helix-search")
}

/// The prompt, the last search and the message for the prompt row.
pub(crate) fn search_state(ctx: &egui::Context) -> helix_search::State {
    ctx.data(|data| data.get_temp::<helix_search::State>(search_id()).unwrap_or_default())
}

pub(crate) fn set_search_state(ctx: &egui::Context, state: helix_search::State) {
    ctx.data_mut(|data| data.insert_temp(search_id(), state));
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

    /// The extra selections, as the sorted pairs the bands are painted from.
    pub(crate) fn others_as_pairs(&self) -> Vec<(usize, usize)> {
        self.others.iter().map(|range| (range.from(), range.to())).collect()
    }
}

/// The selection in force, or `None` when helix mode is off: then the buffer's own is the only one.
pub(crate) fn selection(ctx: &egui::Context) -> Option<Selections> {
    if !enabled(ctx) {
        return None;
    }
    let state: Helix = ctx.data(|data| data.get_temp::<Helix>(state_id())).unwrap_or_default();
    Some(Selections { primary: state.range, others: state.others })
}

/// Where the caret is, for everything that needs a position rather than a range.
///
/// A reversed range's two ends are different characters: the buffer's caret is the document-order
/// end, the cursor is the other one. Reading `doc.caret()` for the status line or the scroll
/// follow therefore describes a different cell than the block the reader sees, so every display
/// reader asks here instead.
pub(crate) fn caret(ctx: &egui::Context, doc: &Doc) -> usize {
    selection(ctx).map_or_else(|| doc.caret(), |sel| sel.cursor(doc))
}

/// Publish the buffer's caret into the one selection, for the edits that do not go through a command.
///
/// Typing in insert mode moves the text buffer's caret; without this the drawn block would keep
/// pointing at where the session started. Publishing keeps the document and the selection saying the
/// same thing at the end of every frame.
pub(crate) fn publish_caret(ctx: &egui::Context, doc: &Doc) {
    if current_mode(ctx) != Mode::Insert {
        return;
    }
    if selection(ctx).is_some_and(|sel| !sel.others.is_empty()) {
        // Several cursors are written by the insert engine itself, which knows where each landed.
        return;
    }
    let mut state: Helix =
        ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    state.range = Range::point(doc.caret());
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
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
pub(crate) fn place_pointer(ctx: &egui::Context, doc: &mut Doc, at: usize, extend: bool) -> bool {
    if !enabled(ctx) {
        return false;
    }
    let at = at.min(doc.len());
    let mut state: Helix = ctx.data(|data| data.get_temp::<Helix>(state_id())).unwrap_or_default();
    let anchor = if extend { state.range.anchor } else { at };
    place(ctx, doc, &mut state, Range::new(anchor, at));
    true
}

/// Put the one selection on a span the pointer chose (a double click names a word).
pub(crate) fn place_span(ctx: &egui::Context, doc: &mut Doc, from: usize, to: usize) -> bool {
    if !enabled(ctx) {
        return false;
    }
    let from = from.min(doc.len());
    let to = to.min(doc.len());
    let mut state: Helix = ctx.data(|data| data.get_temp::<Helix>(state_id())).unwrap_or_default();
    place(ctx, doc, &mut state, Range::new(from, to));
    true
}

/// Write one range as the only selection, mirror it into the buffer, and store it.
fn place(ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, range: Range) {
    state.range = range;
    // A click is one cursor again, the way it is in hx: the extra selections go.
    state.others.clear();
    super::helix_apply::sync(doc, range);
    ctx.data_mut(|data| data.insert_temp(state_id(), state.clone()));
}

/// The keys waiting for the rest of their command, for the prompt line under the status strip.
pub(crate) fn pending_text(ctx: &egui::Context) -> Option<String> {
    ctx.data(|data| data.get_temp::<Helix>(state_id())).and_then(|state| state.pending_text())
}

/// Whether a prefix card is waiting for the reader's next key.
pub(crate) fn menu_wants_a_key(ctx: &egui::Context) -> bool {
    menu(ctx).is_some_and(|menu| menu.is_goto() || menu.is_match())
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
pub(crate) fn leave_insert(ctx: &egui::Context) {
    let mut state: Helix =
        ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    state.set_mode(Mode::Normal);
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
}

#[cfg(test)]
#[path = "helix_truth_tests.rs"]
mod truth_tests;
