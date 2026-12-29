//! What a row of hx's `Space` card does.
//!
//! The card itself is painted by `helix_menu`; the verbs behind its rows need the window (which
//! tab is active, where a picker starts, the clipboard), which the host lends them.

use super::helix_menu::Action;
use crate::configure::Host;

/// Run the row the reader picked, or leave it to the menu when the card stays up.
pub(crate) fn run(ctx: &egui::Context, host: &mut dyn Host, action: Action) {
    use super::helix_menu::Action as A;
    match action {
        // hx's `<space>f`: its own picker over the directory, not the system dialog.
        A::PickFile => {
            super::helix_run::close_menu(ctx);
            let start = super::helix_picker::start_dir(host.active_path().as_deref());
            super::helix_picker::open(ctx, start);
        }
        // hx's buffer picker: the tabs that are open, chosen like any other card row.
        A::Buffers => {
            let names = host.tab_titles();
            super::helix_run::set_menu(ctx, super::helix_menu::Menu::buffers(&names));
        }
        A::Buffer(index) => {
            super::helix_run::close_menu(ctx);
            host.activate_tab(index);
        }
        A::YankClipboard => {
            super::helix_run::close_menu(ctx);
            if let Some((span, text)) = host.selection()
                && !span.is_empty()
            {
                ctx.copy_text(text);
            }
        }
        A::PasteClipboard => {
            super::helix_run::close_menu(ctx);
            host.apply(crate::Action::Paste, ctx);
        }
        A::Close => super::helix_run::close_menu(ctx),
    }
}
