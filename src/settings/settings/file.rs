//! The settings file itself: where it lives, and the two calls that touch it.
//!
//! A child of `src/settings/settings.rs`, split out there because that file sits on its line
//! budget; nothing here parses anything, it only moves bytes to and from `path()`.

use super::Settings;
use std::fs;
use std::path::PathBuf;

pub fn path() -> Option<PathBuf> {
    #[cfg(test)]
    if let Some(path) = TEST_PATH.with(|slot| slot.borrow().clone()) {
        return Some(path);
    }
    // A test binary must never read or rewrite the reader's own file: `App::new` loads the
    // settings and any `persist` writes them back, so a test that toggles wrap would change the
    // real window's next launch. Under `cfg(test)` everything goes to one throwaway directory.
    if cfg!(test) {
        return Some(std::env::temp_dir().join("silens-tests").join("settings.conf"));
    }
    let base = crate::paths::profile()?;
    Some(crate::paths::under(&base).join("settings.conf"))
}

#[cfg(test)]
thread_local! {
    static TEST_PATH: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// Point the settings functions on this thread at one throwaway file for the duration of a test.
#[cfg(test)]
pub(crate) fn with_test_path<R>(path: PathBuf, run: impl FnOnce() -> R) -> R {
    struct Restore(Option<PathBuf>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TEST_PATH.with(|slot| *slot.borrow_mut() = self.0.take());
        }
    }
    let previous = TEST_PATH.with(|slot| slot.borrow_mut().replace(path));
    let _restore = Restore(previous);
    run()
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

    pub(super) fn view_path() -> Option<PathBuf> {
        #[cfg(test)]
        if TEST_PATH.with(|slot| slot.borrow().is_none()) {
            return None;
        }
        let path = path()?;
        let stem = path.file_stem()?.to_str()?;
        let name =
            if stem == "settings" { "view.conf".to_owned() } else { format!("{stem}.view.conf") };
        Some(path.with_file_name(name))
    }

    fn read() -> Self {
        Self::try_load().unwrap_or_default()
    }

    /// Read the file for a reload: a missing file is defaults, a broken one keeps the caller's
    /// previous settings instead of silently replacing them.
    pub(crate) fn try_load() -> Result<Self, ()> {
        let Some(path) = path() else {
            return Ok(Self::default());
        };
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(_) => return Err(()),
        };
        let mut settings = Settings::parse_checked(&text)?;
        // Mounted profiles are laid over the reader's own file, never into it.
        crate::layers::apply(&mut settings);
        // The 视图 menu remembers its own immediately-applied state. A missing file is the
        // old layout, where those fields still sat in settings.conf and have just been read.
        if let Some(path) = Self::view_path()
            && let Ok(view) = fs::read_to_string(path)
        {
            super::view::overlay(&view, &mut settings);
        }
        Ok(settings)
    }

    /// Persist only the state the quick 视图 controls own.
    pub(crate) fn save_view(&self) {
        let Some(path) = Self::view_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = crate::configure::conf::write_atomic(&path, &super::view::render(self));
    }

    pub fn save(&self) {
        let Some(path) = path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = crate::configure::conf::write_atomic(&path, &self.render_settings());
        self.save_view();
    }
}
