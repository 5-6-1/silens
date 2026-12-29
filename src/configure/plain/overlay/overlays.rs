//! The plain configuration's floating layers: the prefix cards, the register card, the command
//! line, the picker and the jump notice.
//!
//! They are the plain body's own furniture — Helix keys opened them, Helix keys answer them — so
//! they are drawn here, not by the shell. The body calls this once per frame after it has drawn the
//! text, which is where the cards were drawn before they moved.

use crate::configure::Host;

/// Draw every card the plain body may have up, and run the one action a card can hand back.
///
/// The order matters only in that a card which is up is drawn over the text; each card decides for
/// itself whether it takes the arrow keys, Enter and Escape.
pub(crate) fn draw(ui: &egui::Ui, host: &mut dyn Host) {
    // A prefix key opens the list of keys that may follow it, as Helix does; the card owns the
    // arrows, Enter and Escape while it is up.
    if let Some(mut menu) = super::keys::helix_run::menu(ui.ctx()) {
        match super::keys::helix_menu::show(ui.ctx(), &mut menu) {
            Some(action) => super::keys::helix_space::run(ui.ctx(), host, action),
            None => super::keys::helix_run::set_menu(ui.ctx(), menu),
        }
    }
    // `"` opens the list of registers while it waits for its name, the way hx's
    // `select_register` shows its "Select register" card.
    super::keys::helix_register::show(ui.ctx());
    super::keys::helix_command::show(ui.ctx());
    // The command card is drawn here; running the command it parked needs the App's own entry
    // points (save, close, the unsaved-changes dialog), so the body calls that runner itself.
    // hx's `<space>f`: the picker card, and the file it hands back.
    super::keys::helix_picker::show(ui.ctx());
    if let Some(path) = super::keys::helix_picker::take(ui.ctx()) {
        host.open(path);
    }
    // `gn` / `gp`: the buffer switch the keys parked while the translator ran.
    match super::keys::helix_tabs::take(ui.ctx()) {
        Some(true) => host.next_tab(),
        Some(false) => host.previous_tab(),
        None => {}
    }
    // `z c` / `z o` / `z a` / `z M` / `z R`: the folds are the tab's, so the host applies them.
    if let Some(op) = super::keys::helix_fold::take(ui.ctx()) {
        host.apply(crate::Action::Fold(op), ui.ctx());
    }
    // A jump out of `Ctrl-o` / `Ctrl-i` can land in another tab, and tabs are the host's.
    super::keys::helix_jump::set_tab(ui.ctx(), host.index());
    if let Some(tab) = super::keys::helix_jump::take_tab(ui.ctx()) {
        host.activate_tab(tab.min(host.tab_count().saturating_sub(1)));
    }
}

#[cfg(test)]
#[path = "overlays_tests.rs"]
mod tests;
