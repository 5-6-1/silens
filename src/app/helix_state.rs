//! Where the translator's state lives: one temp slot per piece, and the accessors that read it.
//!
//! The key path (`helix_run`) and the drawing path (the status strip, the prompt row, the cards)
//! both come here, so there is one spelling for each lookup. Keeping them apart from the key
//! handling is also what lets the run loop stay about keys rather than about egui's temp store.

use super::helix::{Helix, Mode};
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
pub(crate) fn leave_insert(ctx: &egui::Context) {
    let mut state: Helix =
        ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    state.set_mode(Mode::Normal);
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
}
