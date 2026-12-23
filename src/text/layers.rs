//! Configuration layers: profiles written by someone else, mounted on request.
//!
//! The settings file is the reader's own. A profile is a fragment of the same format that lives
//! beside the executable (`packs/`) or in the reader's profile directory: it only writes the keys
//! it cares about. Mounting one means its keys are laid over the reader's settings, in the order
//! they are listed — and the reader's own file never absorbs them, so unmounting puts everything
//! back. That is the whole mechanism: no new format, no code in the profile, one `parse` for both.

use std::path::{Path, PathBuf};

use crate::settings::Settings;

/// One `*.conf` file someone can mount.
pub(crate) struct Profile {
    /// File name without `.conf`.
    pub(crate) name: String,
    /// The one line that file says about itself.
    pub(crate) about: String,
    /// Every key it sets, in file order.
    pub(crate) keys: Vec<(String, String)>,
    /// Where it lives, for the report.
    pub(crate) dir: PathBuf,
    /// Shipped with the program rather than written by the reader.
    pub(crate) shipped: bool,
}

impl Profile {
    fn read(path: &Path, shipped: bool) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        let name = path.file_stem()?.to_string_lossy().to_string();
        let dir = path.to_path_buf();
        Some(Self { name, about: about_of(&text), keys: keys_of(&text), dir, shipped })
    }
}

/// Where profiles are looked for: first the reader's own, then whatever came with the program.
///
/// Under `cfg(test)` both are throwaway directories, for the same reason the settings file is:
/// a test must not read the machine's real profiles and must not depend on what they say.
pub(crate) fn dirs() -> Vec<(PathBuf, bool)> {
    if cfg!(test) {
        let base = std::env::temp_dir().join("silens-tests");
        return vec![(base.join("profiles"), false), (base.join("packs"), true)];
    }
    let mut all = Vec::new();
    if let Some(config) = crate::settings::path() {
        all.push((config.with_file_name("profiles"), false));
    }
    if let Some(exe) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from))
    {
        all.push((exe.join("packs"), true));
    }
    all
}

/// Every profile on offer, the reader's own first and then the shipped ones by name.
pub(crate) fn all() -> Vec<Profile> {
    let mut found: Vec<Profile> = Vec::new();
    for (dir, shipped) in dirs() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut here: Vec<Profile> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("conf")))
            .filter_map(|path| Profile::read(&path, shipped))
            .collect();
        here.sort_by(|a, b| a.name.cmp(&b.name));
        // A reader's own file of the same name wins over the shipped one.
        for profile in here {
            if !found.iter().any(|seen| seen.name == profile.name) {
                found.push(profile);
            }
        }
    }
    found
}

/// The profile called `name`, if there is one.
pub(crate) fn find(name: &str) -> Option<Profile> {
    all().into_iter().find(|profile| profile.name == name)
}

/// Lay every mounted profile over `settings`, remembering which key came from which profile.
///
/// Applied by name, in mount order, later over earlier — so a profile that mounts after another
/// can correct it without either knowing about the other.
pub(crate) fn apply(settings: &mut Settings) {
    let mounted = settings.mount.clone();
    for name in mounted {
        let Some(profile) = find(&name) else {
            continue;
        };
        for (key, value) in profile.keys.clone() {
            if key == "mount" || key == "about" {
                continue;
            }
            if settings.set(&key, &value).is_ok() {
                settings.sources.insert(key, profile.name.clone());
            }
        }
    }
}

/// The text of a settings file with every key a profile supplied left out.
///
/// The reader's file holds what the reader decided. Without this, saving after a mount would
/// bake the profile's values into it, and unmounting would change nothing at all.
pub(crate) fn strip(text: &str, sources: &std::collections::BTreeMap<String, String>) -> String {
    let mut kept = String::with_capacity(text.len());
    for line in text.lines() {
        let key = line.split_once('=').map(|(key, _)| key.trim());
        if let Some(key) = key {
            let property_of = key.rsplit_once('.').and_then(|(base, suffix)| {
                matches!(
                    suffix,
                    "now" | "min" | "max" | "step" | "unit" | "show" | "pick" | "filter"
                )
                .then_some(base)
            });
            fn canonical(name: &str) -> &str {
                crate::settings::settings::words::find(name).map_or(name, |field| field.key)
            }
            if sources.contains_key(canonical(key))
                || property_of.is_some_and(|base| sources.contains_key(canonical(base)))
            {
                continue;
            }
        }
        kept.push_str(line);
        kept.push('\n');
    }
    kept
}

/// The `about` line of a profile, if it has one.
fn about_of(text: &str) -> String {
    keys_of(text)
        .into_iter()
        .find(|(key, _)| key == "about")
        .map(|(_, value)| value)
        .unwrap_or_default()
}

/// Every `key = value` a text block holds, section headings and comments skipped.
fn keys_of(text: &str) -> Vec<(String, String)> {
    let mut keys = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            keys.push((key.trim().to_owned(), value.trim().to_owned()));
        }
    }
    keys
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod layers_tests;
