//! The `profiles` / `attach` / `detach` / `remove` commands: layers on the command line.
//!
//! Mounting is a settings decision, so these commands edit the reader's own file and then reload
//! it: the window must show the result at once, or the reader would have to restart to see whether
//! the layer did anything.

use crate::settings::Settings;

impl crate::App {
    /// Every profile on offer: name, whether it is mounted, where it came from, how many keys.
    pub(crate) fn profiles_text(&self) -> String {
        let mut out = String::new();
        for profile in crate::layers::all() {
            let mounted = self.settings.mount.contains(&profile.name);
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\n",
                profile.name,
                if mounted { "mounted" } else { "available" },
                if profile.shipped { "shipped" } else { "own" },
                profile.keys.len(),
                if profile.about.is_empty() { "-" } else { profile.about.as_str() },
            ));
        }
        if out.is_empty() {
            out.push_str("0\tno presets\n");
        }
        out
    }

    /// Mount `name`, last in the list so it corrects what is already there.
    pub(crate) fn attach(&mut self, name: &str) -> String {
        if crate::layers::find(name).is_none() {
            return format!("error: no such preset: {name}\n");
        }
        if self.settings.mount.iter().any(|mounted| mounted == name) {
            return format!("already mounted {name}\n");
        }
        let mut mount = self.settings.mount.clone();
        mount.push(name.to_owned());
        self.set_mount(mount)
    }

    /// Take `name` out of the mount list; its file stays where it is.
    pub(crate) fn detach(&mut self, name: &str) -> String {
        if !self.settings.mount.iter().any(|mounted| mounted == name) {
            return format!("not mounted {name}\n");
        }
        let mount = self
            .settings
            .mount
            .iter()
            .filter(|mounted| *mounted != name)
            .cloned()
            .collect::<Vec<_>>();
        self.set_mount(mount)
    }

    /// Delete a profile the reader wrote, and unmount it. A shipped one can only be detached:
    /// it comes back with the next install, so removing it would be a lie.
    pub(crate) fn remove(&mut self, name: &str) -> String {
        let Some(profile) = crate::layers::find(name) else {
            return format!("error: no such preset: {name}\n");
        };
        if profile.shipped {
            return format!(
                "error: {name} ships with the program; it can be uninstalled but not removed\n"
            );
        }
        let _ = std::fs::remove_file(&profile.dir);
        let mount = self
            .settings
            .mount
            .iter()
            .filter(|mounted| *mounted != name)
            .cloned()
            .collect::<Vec<_>>();
        self.set_mount(mount);
        format!("removed {name}\n")
    }

    /// Write the mount list, then put it into force.
    fn set_mount(&mut self, mount: Vec<String>) -> String {
        self.settings.mount = mount.clone();
        self.settings.save();
        self.reload_settings();
        if mount.is_empty() {
            "mounted: none\n".to_owned()
        } else {
            format!("mounted: {}\n", mount.join(", "))
        }
    }

    /// Whether `index` is presented by the settings configuration, whichever `.conf` it is.
    pub(crate) fn is_settings_tab(&self, index: usize) -> bool {
        self.tabs.get(index).is_some()
            && self.resolved_config_for(index) == crate::configure::SETTINGS_CONFIG
    }

    /// Keep the settings page state in step with the foreground tab.
    pub(crate) fn sync_settings_open(&mut self) {
        let open = self.is_settings_tab(self.active);
        if open && !self.settings_page.open {
            self.settings_page.directory.reopen();
        }
        self.settings_page.open = open;
        let paths: Vec<std::path::PathBuf> = (0..self.tabs.len())
            .filter(|index| self.is_settings_tab(*index))
            .filter_map(|index| match self.tabs.get(index)?.source() {
                crate::Source::Direct(path) => Some(path.clone()),
                _ => None,
            })
            .collect();
        self.settings_page.drafts.retain(|path, _| paths.contains(path));
        if self.settings_page.draft_path.as_ref().is_some_and(|path| !paths.contains(path)) {
            self.settings_page.draft = None;
            self.settings_page.draft_path = None;
        }
        if paths.is_empty() {
            self.settings_page.draft = None;
            self.settings_page.draft_path = None;
            self.settings_page.diagnostics.clear();
            self.settings_page.status = None;
        }
    }

    /// Open the settings configuration as a tab. The page is its body; the file stays the one
    /// store, and other `.conf` files are untouched.
    pub(crate) fn open_settings(&mut self) {
        self.settings_page.confirm_defaults = false;
        self.settings_page.status = None;
        self.settings_page.shortcut = Default::default();
        self.persist();
        let Some(path) = crate::settings::settings::path() else {
            return;
        };
        self.open(path);
        // Opening Settings is an explicit pick. A suffix mapping for other `.conf` files, or a
        // plain-text choice they remember, must not turn the application's own settings away.
        if !self.is_settings_tab(self.active) {
            self.chose_config(crate::configure::SETTINGS_CONFIG);
        }
        self.sync_settings_open();
        self.ensure_settings_draft();
    }

    /// Leave Settings for a document without touching that document's focus.
    pub(crate) fn leave_settings(&mut self) {
        self.settings_page.open = false;
        self.settings_page.shortcut = Default::default();
    }

    /// The settings tab's own close button: also hand focus back to the document.
    pub(crate) fn close_settings(&mut self) {
        if self.is_settings_tab(self.active) {
            self.close(self.active);
        }
        self.leave_settings();
        self.focus_editor = true;
    }

    /// Read the settings file again, profiles and all, and rebuild what depends on it.
    pub(crate) fn reload_settings(&mut self) -> bool {
        let Ok(settings) = Settings::try_load() else {
            let text = crate::settings::settings::path()
                .and_then(|path| std::fs::read_to_string(path).ok())
                .unwrap_or_default();
            self.settings_page.diagnostics = crate::settings::settings::diagnose(&text);
            return false;
        };
        self.settings_page.diagnostics.clear();
        self.settings = settings;
        self.settings_page.shortcut = Default::default();
        let showing_own_file = self.is_settings_tab(self.active)
            && self.active_path().as_deref().is_some_and(crate::configure::settings_config::owns);
        if showing_own_file {
            let text = crate::settings::path()
                .and_then(|path| std::fs::read_to_string(path).ok())
                .unwrap_or_else(|| self.settings.render_settings());
            self.settings_page.draft = Some(crate::settings::settings::draft::Draft::new(text));
            self.settings_page.draft_path = crate::settings::path();
            if let Some(state) = self.state.get_mut(self.active) {
                state.edit.dirty = false;
            }
        }
        crate::i18n::set_locale(crate::i18n::resolve(&self.settings.lang));
        let mut values = crate::app::startup::config_defaults();
        crate::app::startup::apply_saved_typography(&mut values, &self.settings);
        let mappings = crate::app::startup::load_mappings();
        crate::app::startup::apply_mapping_values(&mut values, &mappings);
        self.config_values = values;
        self.fonts_dirty = true;
        self.theme_pending = true;
        self.render = None;
        // Every tab resolves its rule values and folding rules again: a profile may have moved a
        // suffix to another configuration, and the tab is holding the old answer.
        for index in 0..self.tabs.len() {
            let suffix = self.suffix_of(index);
            let config = self.resolved_config_for(index);
            let values =
                crate::app::startup::rule_values(suffix.as_deref(), config, &self.settings);
            let rule = crate::app::fold_rule::Rule::of(suffix.as_deref());
            if let Some(state) = self.state.get_mut(index) {
                state.file.values = values;
                state.view.folds.use_rule(rule);
            }
        }
        self.settings_page.watch.resync();
        true
    }
}
