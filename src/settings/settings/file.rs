//! The settings file itself: where it lives, and the two calls that touch it.
//!
//! A child of `src/settings/settings.rs`, split out there because that file sits on its line
//! budget; nothing here parses anything, it only moves bytes to and from `path()`.

use super::Settings;
use std::fs;
use std::path::PathBuf;

pub fn path() -> Option<PathBuf> {
    // A test binary must never read or rewrite the reader's own file: `App::new` loads the
    // settings and any `persist` writes them back, so a test that toggles wrap would change the
    // real window's next launch. Under `cfg(test)` everything goes to one throwaway directory.
    if cfg!(test) {
        return Some(std::env::temp_dir().join("just-open-tests").join("settings.conf"));
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("just-open").join("settings.conf"))
}

impl Settings {
    pub fn load() -> Self {
        let settings = Self::read();
        // The interface language is a fact about the machine, so it is resolved where the file is
        // read. The menu and `--cmd lang` only write the tag; nothing else decides it.
        //
        // Not under test: the tests assert the Chinese labels, and would otherwise depend on the
        // language of the machine that runs them.
        if !cfg!(test) {
            crate::i18n::set_locale(crate::i18n::resolve(&settings.lang));
        }
        settings
    }

    fn read() -> Self {
        let Some(path) = path() else {
            return Self::default();
        };
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut settings = Settings::parse(&text);
        // Mounted profiles are laid over the reader's own file, never into it.
        crate::layers::apply(&mut settings);
        settings
    }

    pub fn save(&self) {
        let Some(path) = path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.render());
    }
}
