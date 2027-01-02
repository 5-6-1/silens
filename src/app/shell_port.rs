//! What application commands need from the windowing frontend.
//!
//! Commands own their state changes; only these few side effects belong to the shell. egui
//! implements this port in `app::ui::egui_shell`, so a CPUI shell can run the same commands without
//! the command layer naming it.

use crate::configure::input::{Key, Modifiers};
use std::time::Duration;

/// Frontend operations an application command may ask for.
pub(crate) trait ShellPort {
    /// Put text on the system clipboard.
    fn copy_text(&self, text: String);

    /// Deliver a shortcut to the focused widget as if the reader pressed it.
    fn send_shortcut(&self, key: Key, modifiers: Modifiers);

    /// Ask the windowing layer to close the window.
    fn close_window(&self);

    /// Ask for another frame as soon as possible.
    fn request_repaint(&self);

    /// Ask for another frame after `after`, so timers and progress keep moving without input.
    fn request_repaint_after(&self, after: Duration);
}

#[cfg(test)]
mod tests {
    #[test]
    fn command_side_state_does_not_name_egui_context() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for path in [
            "src/app/control/state/backup.rs",
            "src/app/control/state/big_load.rs",
            "src/lsp/rename.rs",
            "src/lsp/rename_input.rs",
            "src/lsp/snippet_keys.rs",
        ] {
            let source = std::fs::read_to_string(root.join(path)).unwrap();
            assert!(
                !source.contains("egui::Context"),
                "{path} must use ShellPort and neutral input facts, not egui::Context"
            );
        }
    }
}
