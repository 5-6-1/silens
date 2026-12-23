//! Escape peels back the settings page one layer at a time.
//!
//! A floating list or a confirmation question already owns the key; only an otherwise
//! unobstructed Escape closes the page and returns the keyboard to the document.

/// Whether this frame's Escape closes the settings page.
pub(super) fn closes_page(app: &mut crate::App, ctx: &egui::Context, list_open: bool) -> bool {
    let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if !escape || list_open {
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
