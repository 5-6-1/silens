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
    path: Option<std::path::PathBuf>,
}

impl Default for Watch {
    fn default() -> Self {
        let active = !cfg!(test);
        let disk = if active { disk_text() } else { None };
        Self { active, disk, pending: false, path: None }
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
    if !app.is_settings_tab(app.active) {
        return;
    }
    let Some(path) = app.active_path() else { return };
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let mut reload = false;
    let mut prompt = false;
    {
        let watch = &mut app.settings_page.watch;
        if watch.path.as_ref() != Some(&path) {
            watch.path = Some(path.clone());
            watch.disk = Some(text.clone());
            watch.pending = false;
        } else if watch.disk.as_deref() != Some(text.as_str()) {
            watch.disk = Some(text.clone());
            watch.pending = true;
        }
        if watch.pending {
            let busy = ctx.egui_wants_keyboard_input()
                || app.state.get(app.active).is_some_and(|state| state.edit.dirty);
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
        let own = crate::configure::settings_config::owns(&path);
        let config = app.resolved_config_for(app.active);
        let modified = std::fs::metadata(&path).and_then(|meta| meta.modified()).ok();
        let loaded = modified.is_some_and(|modified| app.reload_tab(app.active, &path, modified));
        if loaded && let Some(state) = app.state.get_mut(app.active) {
            state.file.edit_config = Some(config);
            state.file.view_config = Some(config);
        }
        if !loaded || (own && !app.reload_settings()) {
            app.settings_page.status = Some(i18n::t("settings-reload-failed"));
        } else {
            app.settings_page.status = Some(i18n::t("settings-reloaded"));
        }
    }
}

#[cfg(test)]
#[path = "settings_watch_tests.rs"]
mod tests;
