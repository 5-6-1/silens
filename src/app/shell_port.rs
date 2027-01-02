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
