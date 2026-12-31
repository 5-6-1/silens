//! The plain configuration's floating layers: the prefix cards, the register card, the command
//! line, the picker and the jump notice.
//!
//! They are the plain body's own furniture — Helix keys opened them, Helix keys answer them — so
//! they are drawn here, not by the shell. The body calls this once per frame after it has drawn the
//! text, which is where the cards were drawn before they moved.
//!
//! Drawing only reads the session and the facts of the window; whatever a drawn card asks the
//! window to do comes back as a [`Request`], which the host carries out after the session borrow
//! is released.

use crate::configure::Host;
use crate::configure::plain::session::PlainSession;
use crate::fold_op::FoldOp;

/// What the cards need to know about the window while they are drawn.
pub(crate) struct Facts {
    pub index: usize,
    pub tab_titles: Vec<String>,
    pub active_path: Option<std::path::PathBuf>,
    pub selection: Option<(std::ops::Range<usize>, String)>,
}

impl Facts {
    /// Read the window facts through the host's read-only side.
    pub(crate) fn of(host: &dyn Host) -> Self {
        Self {
            index: host.index(),
            tab_titles: host.tab_titles(),
            active_path: host.active_path(),
            selection: host.selection(),
        }
    }
}

/// What a drawn card asked the window to do.
#[derive(Debug, Clone)]
pub(crate) enum Request {
    /// Open a path in a new tab.
    Open(std::path::PathBuf),
    /// Walk the tab ring forward.
    NextTab,
    /// Walk the tab ring back.
    PreviousTab,
    /// Make the tab at `index` the one the window shows.
    ActivateTab(usize),
    /// Apply a fold at the active editor's caret.
    Fold(FoldOp),
    /// Paste the clipboard into the active editor.
    Paste,
}

/// Draw every card the plain body may have up, and return the window requests they raised.
///
/// The order matters only in that a card which is up is drawn over the text; each card decides for
/// itself whether it takes the arrow keys, Enter and Escape.
pub(crate) fn draw(ui: &egui::Ui, session: &mut PlainSession, facts: &Facts) -> Vec<Request> {
    let mut requests = Vec::new();
    // A prefix key opens the list of keys that may follow it, as Helix does; the card owns the
    // arrows, Enter and Escape while it is up.
    if let Some(mut menu) = super::keys::helix_run::menu(session) {
        match super::keys::helix_menu::show(ui.ctx(), &mut menu) {
            Some(action) => {
                if let Some(request) =
                    super::keys::helix_space::run(ui.ctx(), session, facts, action)
                {
                    requests.push(request);
                }
            }
            None => super::keys::helix_run::set_menu(session, menu),
        }
    }
    // `"` opens the list of registers while it waits for its name, the way hx's
    // `select_register` shows its "Select register" card.
    super::keys::helix_register::show(ui.ctx(), session);
    super::keys::helix_command::show(ui.ctx(), session);
    // The command card is drawn here; running the command it parked needs the App's own entry
    // points (save, close, the unsaved-changes dialog), so the body calls that runner itself.
    // hx's `<space>f`: the picker card, and the file it hands back.
    super::keys::helix_picker::show(ui.ctx(), session);
    if let Some(path) = super::keys::helix_picker::take(session) {
        requests.push(Request::Open(path));
    }
    // `gn` / `gp`: the buffer switch the keys parked while the translator ran.
    match super::keys::helix_tabs::take(session) {
        Some(true) => requests.push(Request::NextTab),
        Some(false) => requests.push(Request::PreviousTab),
        None => {}
    }
    // `z c` / `z o` / `z a` / `z M` / `z R`: the folds are the tab's, so the host applies them.
    if let Some(op) = super::keys::helix_fold::take(session) {
        requests.push(Request::Fold(op));
    }
    // A jump out of `Ctrl-o` / `Ctrl-i` can land in another tab, and tabs are the host's.
    super::keys::helix_jump::set_tab(session, facts.index);
    if let Some(tab) = super::keys::helix_jump::take_tab(session) {
        requests.push(Request::ActivateTab(tab));
    }
    requests
}

/// Carry out one request through the host's write side.
pub(crate) fn carry_out(host: &mut dyn Host, request: Request, ctx: &egui::Context) {
    match request {
        Request::Open(path) => host.open(path),
        Request::NextTab => host.next_tab(),
        Request::PreviousTab => host.previous_tab(),
        Request::ActivateTab(index) => host.activate_tab(index),
        Request::Fold(op) => host.fold(op, ctx),
        Request::Paste => host.paste(ctx),
    }
}

#[cfg(test)]
#[path = "overlays_tests.rs"]
mod tests;
