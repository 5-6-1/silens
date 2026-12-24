//! Notice edits made to the settings file outside the page.
//!
//! The page never owns the file: it compares the text on disk with the last text it saw. A
//! change made by the page itself is the canonical rendering of the current settings and is
//! ignored; anything else is picked up unless a text field is being edited.

use crate::*;

pub(crate) struct Watch {
    active: bool,
    disk: Option<String>,
    pending: bool,
}

impl Default for Watch {
    fn default() -> Self {
        let active = !cfg!(test);
        let disk = if active { disk_text() } else { None };
        Self { active, disk, pending: false }
    }
}

impl Watch {
    /// Re-anchor the watch after the program itself read or rewrote the settings.
    pub(crate) fn resync(&mut self) {
        self.pending = false;
        if self.active {
            self.disk = disk_text();
        }
    }

    #[cfg(test)]
    pub(crate) fn activate(&mut self) {
        self.active = true;
        self.disk = disk_text();
        self.pending = false;
    }
}

fn disk_text() -> Option<String> {
    let path = crate::settings::settings::path()?;
    std::fs::read_to_string(path).ok()
}

/// Follow the one settings file and apply external edits when it is safe to do so.
pub(crate) fn poll(app: &mut crate::App, ctx: &egui::Context) {
    if !app.settings_page.watch.active {
        return;
    }
    // The live-reload path applies the program's own settings. Another `.conf` shown by the
    // same configuration is an ordinary document and must not be overwritten by that file.
    if !app.active_path().as_deref().is_some_and(crate::configure::settings_config::owns) {
        return;
    }
    let Some(text) = disk_text() else { return };
    let mut reload = false;
    let mut prompt = false;
    {
        let watch = &mut app.settings_page.watch;
        if watch.disk.as_deref() != Some(text.as_str()) {
            watch.disk = Some(text.clone());
            if text == app.settings.render_settings() {
                // Our own write: the page already holds these values.
                watch.pending = false;
            } else {
                watch.pending = true;
            }
        }
        if watch.pending {
            let busy = ctx.egui_wants_keyboard_input()
                || app.settings_page.draft.as_ref().is_some_and(|draft| draft.is_dirty());
            if busy {
                prompt = true;
            } else {
                watch.pending = false;
                reload = true;
            }
        }
    }
    if prompt {
        app.settings_page.status = Some(i18n::t("settings-file-changed"));
    }
    if reload {
        app.settings_page.status = Some(if app.reload_settings() {
            i18n::t("settings-reloaded")
        } else {
            i18n::t("settings-reload-failed")
        });
    }
}

#[cfg(test)]
#[path = "settings_watch_tests.rs"]
mod tests;
