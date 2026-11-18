//! What a row of hx's `Space` card does.
//!
//! The card itself is painted by `helix_menu`; the verbs behind its rows belong to the window
//! (which tab is active, where a picker starts, the clipboard), so they live here rather than in
//! the menu.

use super::helix_menu::Action;

impl crate::App {
    /// Run the row the reader picked, or leave it to the menu when the card stays up.
    pub(crate) fn space_action(&mut self, ctx: &egui::Context, action: Action) {
        use super::helix_menu::Action as A;
        match action {
            // hx's `<space>f`: its own picker over the directory, not the system dialog.
            A::PickFile => {
                super::helix_run::close_menu(ctx);
                let start = super::helix_picker::start_dir(self.active_path().as_deref());
                super::helix_picker::open(ctx, start);
            }
            // hx's buffer picker: the tabs that are open, chosen like any other card row.
            A::Buffers => {
                let names: Vec<String> =
                    self.tabs.iter().map(|tab| tab.name().to_owned()).collect();
                super::helix_run::set_menu(ctx, super::helix_menu::Menu::buffers(&names));
            }
            A::Buffer(index) => {
                super::helix_run::close_menu(ctx);
                if index < self.tabs.len() {
                    self.active = index;
                    self.render = None;
                }
            }
            A::Undo => {
                super::helix_run::close_menu(ctx);
                self.run(super::op::Op::Undo);
            }
            A::Redo => {
                super::helix_run::close_menu(ctx);
                self.run(super::op::Op::Redo);
            }
            A::Save => {
                super::helix_run::close_menu(ctx);
                self.save();
            }
            A::YankClipboard => {
                super::helix_run::close_menu(ctx);
                let text = self.state.get(self.active).and_then(|state| {
                    state.edit.editor.as_ref().and_then(|doc| doc.selected_text())
                });
                if let Some(text) = text {
                    ctx.copy_text(text);
                }
            }
            A::PasteClipboard => {
                super::helix_run::close_menu(ctx);
                self.paste_from_clipboard();
            }
            A::Close => super::helix_run::close_menu(ctx),
        }
    }
}
