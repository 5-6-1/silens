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
        let value = match key {
            "font_size" => self.font_size.to_string(),
            "font" => self.font.to_string(),
            "wrap" => self.wrap.to_string(),
            "auto_load_large" => self.auto_load_large.to_string(),
            "mica" => self.mica.to_string(),
            "tab_width" => self.tab_width.to_string(),
            "indent_tabs" => self.indent_tabs.to_string(),
            "theme" => self.theme.clone(),
            "lang" => self.lang.clone(),
            "renderer" => self.renderer.clone(),
            "theme_name" => self.theme_name.clone()?,
            "tools" => self.tools.join(", "),
            "brightness" => self.brightness.to_string(),
            "font_file" => self.font_file.clone()?,
            "sidebar_open" => self.sidebar_open.to_string(),
            "sidebar_width" => self.sidebar_width.to_string(),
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
        match key {
            "font_size" => {
                let Ok(size) = value.parse::<f32>() else {
                    return Err(Unset::Value);
                };
                if !(6.0..=96.0).contains(&size) {
                    return Err(Unset::Value);
                }
                self.font_size = size;
            }
            "font" => {
                let Ok(code) = value.parse::<u8>() else {
                    return Err(Unset::Value);
                };
                if code > 3 {
                    return Err(Unset::Value);
                }
                self.font = code;
            }
            "wrap" => self.wrap = value == "true",
            "auto_load_large" => self.auto_load_large = value != "false",
            "mica" => self.mica = value != "false",
            "tab_width" => {
                let Ok(width) = value.parse::<u8>() else {
                    return Err(Unset::Value);
                };
                self.tab_width = width.clamp(1, 16);
            }
            "indent_tabs" => self.indent_tabs = value == "true",
            "theme" => self.theme = value.to_owned(),
            "lang" => {
                if !value.trim().is_empty()
                    && value.trim() != "auto"
                    && crate::i18n::Locale::from_code(value).is_none()
                {
                    return Err(Unset::Value);
                }
                self.lang = value.trim().to_owned();
            }
            "renderer" => {
                if !matches!(value, "auto" | "glow" | "wgpu" | "software") {
                    return Err(Unset::Value);
                }
                self.renderer = value.to_owned();
            }
            // The appearance pack is an override layer over the built-in palette, so any name is
            // accepted here: a pack that is missing later falls back instead of failing the set.
            "theme_name" => self.theme_name = (!value.is_empty()).then(|| value.to_owned()),
            // Tool names are validated where they are drawn, not here: a name this build does not
            // know is one a later build may, and refusing it would block a settings file shared
            // between the two.
            "tools" => self.tools = crate::settings::tool_names(value),
            "brightness" => {
                let Ok(offset) = value.parse::<i32>() else {
                    return Err(Unset::Value);
                };
                if !(-20..=20).contains(&offset) {
                    return Err(Unset::Value);
                }
                self.brightness = offset;
            }
            "font_file" => self.font_file = (!value.is_empty()).then(|| value.to_owned()),
            "sidebar_open" => self.sidebar_open = value == "true",
            "sidebar_width" => {
                let Ok(width) = value.parse() else {
                    return Err(Unset::Value);
                };
                self.sidebar_width = width;
            }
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
                } else {
                    map.insert(name.to_owned(), value.to_owned());
                }
            }
        }
        Ok(())
    }
}
