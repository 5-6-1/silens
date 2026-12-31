//! What a row of hx's `Space` card does.
//!
//! The card itself is painted by `helix_menu`; the verbs behind its rows need the window (which
//! tab is active, where a picker starts, the clipboard), which the body passes in as facts and
//! receives back as a request to carry out once the session borrow is released.

use super::helix_menu::Action;
use crate::configure::plain::overlays::{Facts, Request};
use crate::configure::plain::session::PlainSession;

/// Run the row the reader picked, or leave it to the menu when the card stays up.
///
/// Returns the window request a row raises, which the caller carries out after drawing.
pub(crate) fn run(
    ctx: &egui::Context, session: &mut PlainSession, facts: &Facts, action: Action,
) -> Option<Request> {
    use super::helix_menu::Action as A;
    match action {
        // hx's `<space>f`: its own picker over the directory, not the system dialog.
        A::PickFile => {
            super::helix_run::close_menu(session);
            let start = super::helix_picker::start_dir(facts.active_path.as_deref());
            super::helix_picker::open(session, start);
            None
        }
        // hx's buffer picker: the tabs that are open, chosen like any other card row.
        A::Buffers => {
            super::helix_run::set_menu(
                session,
                super::helix_menu::Menu::buffers(&facts.tab_titles),
            );
            None
        }
        A::Buffer(index) => {
            super::helix_run::close_menu(session);
            Some(Request::ActivateTab(index))
        }
        A::YankClipboard => {
            super::helix_run::close_menu(session);
            if let Some((span, text)) = &facts.selection
                && !span.is_empty()
            {
                ctx.copy_text(text.clone());
            }
            None
        }
        A::PasteClipboard => {
            super::helix_run::close_menu(session);
            Some(Request::Paste)
        }
        A::Close => {
            super::helix_run::close_menu(session);
            None
        }
    }
}
