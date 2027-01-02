//! Opens what the process starts with: an explicit path, else the previous session, else
//! the last address. Shared by the shipped eframe shell and the CPUI frontend so both
//! start from the same tabs.

use crate::App;
use crate::i18n;

pub(crate) fn open(app: &mut App) {
    // Startup order: an explicit path, else the previous session, else the
    // last address. Restoring first would open duplicates of the same file.
    let startup = crate::app::startup::startup_path();
    if let Some(path) = startup {
        // A path that is not there used to land on the start page without a word, which looks
        // exactly like the reader's file having been lost. Say which path could not be opened.
        if path.exists() {
            app.open(path);
        } else {
            app.notice_error(i18n::tf(
                "open-missing",
                &[("path", i18n::Val::Str(path.display().to_string()))],
            ));
        }
    } else if !app.settings.session.is_empty() {
        app.restore_session();
    } else if let Some(last) = app.settings.last_path.clone() {
        app.open(last);
    }
    app.restore_backups();
}
