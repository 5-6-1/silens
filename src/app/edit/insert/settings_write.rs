//! Refuse to write an invalid typed document over the application's own settings file.
//!
//! Ordinary `.conf` files stay hand-editable and are never forced through the settings schema.

use crate::*;

/// Return `false` after recording diagnostics when this write would install broken settings.
pub(super) fn refuse(app: &mut App, path: &std::path::Path, text: &str) -> bool {
    if !super::save::is_settings(path) {
        return false;
    }
    let problems = crate::settings::settings::diagnose(text);
    if problems.is_empty() {
        return false;
    }
    app.settings_page.diagnostics = problems;
    app.notice_error(i18n::t("settings-save-invalid"));
    true
}

#[cfg(test)]
#[path = "settings_write_tests.rs"]
mod tests;
