//! The settings file's keys, read and written by name.
//!
//! The file, the defaults and the rendering live in `settings`; this is only the two-way table
//! between a key such as `rule.log.size` and the field behind it, kept apart because the table is
//! long and the rest of the file reads better without it.

use crate::settings::Settings;

/// Why a write was refused.
///
/// The two used to be one `false`, and the command channel turned both into 「没有这个设置」 — so
/// `settings set brightness 50` said the key does not exist, which sends a reader looking for a
/// typo that is not there (#B46).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unset {
    /// This build has no such key.
    Unknown,
    /// The key exists; this value is not one it can hold.
    Value,
    /// The key names a suffix with a dot in it.
    ///
    /// A suffix here is a file's *last* extension (`x.tar.gz` is `gz`), so `rule.tar.gz.size`
    /// could be written, read back, and never match a file — the file would have to be called
    /// `x.tar.gz` *and* the tab's suffix be `tar.gz`, which it never is. Refusing the dot is the
    /// only honest answer.
    Dotted,
}

impl Settings {
    /// One value, by the key the file uses.
    pub(crate) fn get(&self, key: &str) -> Option<String> {
        let key = key.trim();
        if let Some(field) = crate::settings::fields::find(key) {
            return crate::settings::fields::get_text(field, self);
        }
        let value = match key {
            "last_path" => self.last_path.as_ref()?.display().to_string(),
            key if key.starts_with("rule.") => {
                let (suffix, field) = key.trim_start_matches("rule.").rsplit_once('.')?;
                self.rule.get(suffix)?.get(field)?.to_string()
            }
            key if key.starts_with("key.") => {
                if key == "key.mode" {
                    return Some(match self.key_mode {
                        crate::settings::KeyMode::Helix => "helix".to_owned(),
                        crate::settings::KeyMode::Normal => "normal".to_owned(),
                    });
                }
                self.keys.get(key.trim_start_matches("key."))?.clone()
            }
            _ => {
                let (table, name) = key.split_once('.')?;
                let map = match table {
                    "typography" => &self.typography,
                    "config_for" => &self.config_for,
                    "syntax" => &self.syntax,
                    _ => return None,
                };
                map.get(name)?.clone()
            }
        };
        Some(value)
    }

    /// Set one value by the key the file uses.
    ///
    /// `Err(Unset::Unknown)` is "no such key", `Err(Unset::Value)` is "wrong value for a key that
    /// exists". The settings loader ignores both (a file may come from another build); the command
    /// channel reports them apart.
    pub(crate) fn set(&mut self, key: &str, value: &str) -> Result<(), Unset> {
        let key = key.trim();
        let value = value.trim();
        if let Some(field) = crate::settings::fields::find(key) {
            return crate::settings::fields::set_text(field, self, value)
                .map_err(|()| Unset::Value);
        }
        match key {
            key if key.starts_with("rule.") => {
                let Some((suffix, field)) = key.trim_start_matches("rule.").rsplit_once('.') else {
                    return Err(Unset::Unknown);
                };
                if suffix.contains('.') {
                    return Err(Unset::Dotted);
                }
                if value.is_empty() {
                    if let Some(values) = self.rule.get_mut(suffix) {
                        values.remove(field);
                        if values.is_empty() {
                            self.rule.remove(suffix);
                        }
                    }
                    return Ok(());
                }
                let Ok(number) = value.parse::<f32>() else {
                    return Err(Unset::Value);
                };
                self.rule.entry(suffix.to_owned()).or_default().insert(field.to_owned(), number);
            }
            key if key.starts_with("key.") => {
                if key == "key.mode" {
                    self.key_mode = crate::settings::KeyMode::parse(value);
                    return Ok(());
                }
                // A binding may only name an action that exists: a typo would silently do nothing.
                let action = key.trim_start_matches("key.");
                if value.is_empty() {
                    self.keys.remove(action);
                    return Ok(());
                }
                if !crate::app::keymap::is_action(action) {
                    return Err(Unset::Unknown);
                }
                if crate::app::keymap::Chord::parse(value).is_none() {
                    return Err(Unset::Value);
                }
                self.keys.insert(action.to_owned(), value.to_owned());
            }
            _ => {
                let Some((table, name)) = key.split_once('.') else {
                    return Err(Unset::Unknown);
                };
                let map = match table {
                    "typography" => &mut self.typography,
                    "config_for" => &mut self.config_for,
                    "syntax" => &mut self.syntax,
                    _ => return Err(Unset::Unknown),
                };
                if table != "typography" && name.contains('.') {
                    return Err(Unset::Dotted);
                }
                if value.is_empty() {
                    map.remove(name);
                } else if table == "config_for" {
                    let Some(index) = crate::configure::handler_by_name(value) else {
                        return Err(Unset::Value);
                    };
                    map.insert(
                        name.to_owned(),
                        crate::configure::CONFIGURES[index].name().to_owned(),
                    );
                } else {
                    map.insert(name.to_owned(), value.to_owned());
                }
            }
        }
        Ok(())
    }
}
