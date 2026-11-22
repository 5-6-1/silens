//! The settings file's keys, read and written by name.
//!
//! The file, the defaults and the rendering live in `settings`; this is only the two-way table
//! between a key such as `rule.log.size` and the field behind it, kept apart because the table is
//! long and the rest of the file reads better without it.

use crate::settings::Settings;

impl Settings {
    /// One value, by the key the file uses.
    pub(crate) fn get(&self, key: &str) -> Option<String> {
        let key = key.trim();
        let value = match key {
            "font_size" => self.font_size.to_string(),
            "wrap" => self.wrap.to_string(),
            "auto_load_large" => self.auto_load_large.to_string(),
            "mica" => self.mica.to_string(),
            "markdown_page" => self.markdown_page.to_string(),
            "tab_width" => self.tab_width.to_string(),
            "indent_tabs" => self.indent_tabs.to_string(),
            "theme" => self.theme.clone(),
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

    /// Set one value by the key the file uses; `false` when the key is not a setting.
    pub(crate) fn set(&mut self, key: &str, value: &str) -> bool {
        let key = key.trim();
        let value = value.trim();
        match key {
            "font_size" => {
                let Ok(size) = value.parse() else {
                    return false;
                };
                self.font_size = size;
            }
            "wrap" => self.wrap = value == "true",
            "auto_load_large" => self.auto_load_large = value != "false",
            "mica" => self.mica = value != "false",
            "markdown_page" => self.markdown_page = value == "true",
            "tab_width" => {
                let Ok(width) = value.parse::<u8>() else {
                    return false;
                };
                self.tab_width = width.clamp(1, 16);
            }
            "indent_tabs" => self.indent_tabs = value == "true",
            "theme" => self.theme = value.to_owned(),
            "renderer" => {
                if !matches!(value, "auto" | "glow" | "wgpu" | "software") {
                    return false;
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
                    return false;
                };
                if !(-20..=20).contains(&offset) {
                    return false;
                }
                self.brightness = offset;
            }
            "font_file" => self.font_file = (!value.is_empty()).then(|| value.to_owned()),
            "sidebar_open" => self.sidebar_open = value == "true",
            "sidebar_width" => {
                let Ok(width) = value.parse() else {
                    return false;
                };
                self.sidebar_width = width;
            }
            key if key.starts_with("rule.") => {
                let Some((suffix, field)) = key.trim_start_matches("rule.").rsplit_once('.') else {
                    return false;
                };
                if value.is_empty() {
                    if let Some(values) = self.rule.get_mut(suffix) {
                        values.remove(field);
                        if values.is_empty() {
                            self.rule.remove(suffix);
                        }
                    }
                    return true;
                }
                let Ok(number) = value.parse::<f32>() else {
                    return false;
                };
                self.rule.entry(suffix.to_owned()).or_default().insert(field.to_owned(), number);
            }
            key if key.starts_with("key.") => {
                if key == "key.mode" {
                    self.key_mode = crate::settings::KeyMode::parse(value);
                    return true;
                }
                // A binding may only name an action that exists: a typo would silently do nothing.
                let action = key.trim_start_matches("key.");
                if value.is_empty() {
                    self.keys.remove(action);
                    return true;
                }
                if !crate::app::keymap::is_action(action) {
                    return false;
                }
                if crate::app::keymap::Chord::parse(value).is_none() {
                    return false;
                }
                self.keys.insert(action.to_owned(), value.to_owned());
            }
            _ => {
                let Some((table, name)) = key.split_once('.') else {
                    return false;
                };
                let map = match table {
                    "typography" => &mut self.typography,
                    "config_for" => &mut self.config_for,
                    "syntax" => &mut self.syntax,
                    _ => return false,
                };
                if value.is_empty() {
                    map.remove(name);
                } else {
                    map.insert(name.to_owned(), value.to_owned());
                }
            }
        }
        true
    }
}
