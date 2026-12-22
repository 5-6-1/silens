//! Escape peels back the settings page one layer at a time.
//!
//! A floating list, a recording, and a pending question already own the key; only an
//! otherwise unobstructed Escape closes the page and returns the keyboard to the document.

/// Whether this frame's Escape closes the settings page.
pub(super) fn closes_page(
    app: &mut crate::App, ctx: &egui::Context, recorded_key: bool, list_open: bool,
) -> bool {
    let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if !escape || recorded_key || list_open {
        return false;
    }
    if app.settings_page.pending_shortcut.is_some() {
        app.settings_page.pending_shortcut = None;
        return false;
    }
    if app.settings_page.confirm_defaults {
        app.settings_page.confirm_defaults = false;
        return false;
    }
    true
}

#[cfg(test)]
#[path = "settings_escape_tests.rs"]
mod tests;
