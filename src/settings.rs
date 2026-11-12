//! Tiny, dependency-free settings file.
//!
//! Stored as `key = value` lines under `%APPDATA%\just-open\settings.conf` so the
//! project keeps its "no new crates" rule; unknown keys are ignored, which makes
//! forward/backward compatibility free.

use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Settings {
    pub font_size: f32,
    /// The system face used by the `系统字体` family, e.g. `consola.ttf`.
    pub font_file: Option<String>,
    pub wrap: bool,
    /// Last opened address, reopened when the app starts without arguments.
    pub last_path: Option<PathBuf>,
    /// Read a big file whole in the background after the first paint (on unless turned off).
    pub auto_load_large: bool,
    /// Sidebar visibility and width (persisted so the layout is stable).
    pub sidebar_open: bool,
    pub sidebar_width: f32,
    /// Configuration chosen by hand for a suffix, e.g. `txt = WebView 文本`.
    pub config_for: std::collections::BTreeMap<String, String>,
    /// Per suffix: which grammar to colour with, overriding the suffix itself.
    pub syntax: std::collections::BTreeMap<String, String>,
    /// Per suffix: parameter values for the configuration that suffix opens with, e.g.
    /// `rule.log.size = 16`. It is the one place a suffix's own look is written, and it is
    /// read by `startup::apply_rule_values`.
    pub rule: std::collections::BTreeMap<String, std::collections::BTreeMap<String, f32>>,
    /// `light`, `dark` or `system`.
    pub theme: String,
    /// Tabs to reopen: `path\tmode\tview-config\tedit-config`.
    pub session: Vec<String>,
    /// Each configuration's typography: `字体码,字号,折行` by configuration name.
    ///
    /// It belongs to the configuration so a Markdown page and a log file keep their own
    /// size and family, and both sides of one file read the same values.
    pub typography: std::collections::BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 13.0,
            font_file: None,
            wrap: false,
            auto_load_large: true,
            last_path: None,
            sidebar_open: true,
            sidebar_width: 240.0,
            config_for: Default::default(),
            syntax: Default::default(),
            rule: Default::default(),
            theme: "system".to_owned(),
            session: Vec::new(),
            typography: Default::default(),
        }
    }
}

pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("just-open").join("settings.conf"))
}

impl Settings {
    pub fn load() -> Self {
        let Some(path) = path() else {
            return Self::default();
        };
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        Settings::parse(&text)
    }

    /// Read settings from a text block: what `load` does, without the file.
    pub(crate) fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            let line = line.trim();
            // `[section]` headings group the keys for a human; the reader does not need them, and
            // skipping them is what makes an old flat file and a new sectioned one the same input.
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "font_size" => {
                    if let Ok(size) = value.parse() {
                        settings.font_size = size;
                    }
                }
                "wrap" => settings.wrap = value == "true",
                "auto_load_large" => settings.auto_load_large = value != "false",
                "theme" => settings.theme = value.to_owned(),
                "font_file" => settings.font_file = Some(value.to_owned()),
                "session" => settings.session.push(value.to_owned()),
                "last_path" => settings.last_path = Some(PathBuf::from(value)),
                key if key.starts_with("typography.") => {
                    let name = key.trim_start_matches("typography.").to_owned();
                    settings.typography.insert(name, value.to_owned());
                }
                key if key.starts_with("config_for.") => {
                    let suffix = key.trim_start_matches("config_for.").to_owned();
                    settings.config_for.insert(suffix, value.to_owned());
                }
                key if key.starts_with("syntax.") => {
                    let suffix = key.trim_start_matches("syntax.").to_owned();
                    settings.syntax.insert(suffix, value.to_owned());
                }
                key if key.starts_with("rule.") => {
                    // The parameter name is the last part, so `rule.tar.gz.size` keeps its dots.
                    let Some((suffix, field)) = key.trim_start_matches("rule.").rsplit_once('.')
                    else {
                        continue;
                    };
                    let Ok(number) = value.parse::<f32>() else {
                        continue;
                    };
                    settings
                        .rule
                        .entry(suffix.to_owned())
                        .or_default()
                        .insert(field.to_owned(), number);
                }
                "sidebar_open" => settings.sidebar_open = value == "true",
                "sidebar_width" => {
                    if let Ok(width) = value.parse() {
                        settings.sidebar_width = width;
                    }
                }
                _ => {}
            }
        }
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

    /// The file's exact text. `settings` (the command) prints this, so what a script reads is
    /// what the next launch will read.
    pub(crate) fn render(&self) -> String {
        // Grouped by what changes them: the window, the session, and the per-suffix map that is
        // the real configuration surface. Headings are read back as nothing.
        let mut text = String::from("# just-open settings\n\n[window]\n");
        text.push_str(&format!("font_size = {}\n", self.font_size));
        text.push_str(&format!("wrap = {}\n", self.wrap));
        text.push_str(&format!("auto_load_large = {}\n", self.auto_load_large));
        text.push_str(&format!("theme = {}\n", self.theme));
        if let Some(face) = &self.font_file {
            text.push_str(&format!("font_file = {face}\n"));
        }
        text.push_str(&format!("sidebar_open = {}\n", self.sidebar_open));
        text.push_str(&format!("sidebar_width = {}\n", self.sidebar_width));
        text.push_str("\n[session]\n");
        for tab in &self.session {
            text.push_str(&format!("session = {tab}\n"));
        }
        if let Some(last) = &self.last_path {
            text.push_str(&format!("last_path = {}\n", last.display()));
        }
        text.push_str("\n[configuration]\n");
        for (name, values) in &self.typography {
            text.push_str(&format!("typography.{name} = {values}\n"));
        }
        // A configuration picked by hand for a suffix. The picker has always written this map,
        // and nothing has ever saved it — so the choice lasted until the next launch.
        for (suffix, language) in &self.syntax {
            text.push_str(&format!("syntax.{suffix} = {language}\n"));
        }
        for (suffix, name) in &self.config_for {
            text.push_str(&format!("config_for.{suffix} = {name}\n"));
        }
        for (suffix, values) in &self.rule {
            for (field, value) in values {
                text.push_str(&format!("rule.{suffix}.{field} = {value}\n"));
            }
        }
        text
    }

    /// One value, by the key the file uses.
    pub(crate) fn get(&self, key: &str) -> Option<String> {
        let key = key.trim();
        let value = match key {
            "font_size" => self.font_size.to_string(),
            "wrap" => self.wrap.to_string(),
            "auto_load_large" => self.auto_load_large.to_string(),
            "theme" => self.theme.clone(),
            "font_file" => self.font_file.clone()?,
            "sidebar_open" => self.sidebar_open.to_string(),
            "sidebar_width" => self.sidebar_width.to_string(),
            "last_path" => self.last_path.as_ref()?.display().to_string(),
            key if key.starts_with("rule.") => {
                let (suffix, field) = key.trim_start_matches("rule.").rsplit_once('.')?;
                self.rule.get(suffix)?.get(field)?.to_string()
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
            "theme" => self.theme = value.to_owned(),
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

#[cfg(test)]
#[path = "settings_tests.rs"]
mod settings_tests;

#[cfg(test)]
mod auto_load_tests {
    use super::Settings;

    #[test]
    fn the_whole_file_load_is_on_unless_the_file_says_otherwise() {
        assert!(Settings::default().auto_load_large, "the reader asked for it on by default");
        assert!(Settings::parse("theme = system").auto_load_large);
        assert!(!Settings::parse("auto_load_large = false").auto_load_large);
    }

    #[test]
    fn section_headings_are_a_courtesy_the_reader_skips() {
        // A file written by this version, and one written before sections existed, must load the
        // same values: the headings are for a human reading the file, not for the parser.
        let sectioned =
            "[window]\nfont_size = 15\nwrap = true\n\n[session]\nlast_path = C:\\a.txt\n";
        let flat = "font_size = 15\nwrap = true\nlast_path = C:\\a.txt\n";
        let a = Settings::parse(sectioned);
        let b = Settings::parse(flat);
        assert_eq!(a.font_size, b.font_size);
        assert!(a.wrap && b.wrap);
        assert_eq!(a.last_path, b.last_path);
    }
}
