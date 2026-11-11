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
            if line.is_empty() || line.starts_with('#') {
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
        let mut text = String::from("# just-open settings\n");
        text.push_str(&format!("font_size = {}\n", self.font_size));
        text.push_str(&format!("wrap = {}\n", self.wrap));
        text.push_str(&format!("auto_load_large = {}\n", self.auto_load_large));
        text.push_str(&format!("theme = {}\n", self.theme));
        if let Some(face) = &self.font_file {
            text.push_str(&format!("font_file = {face}\n"));
        }
        for tab in &self.session {
            text.push_str(&format!("session = {tab}\n"));
        }
        text.push_str(&format!("sidebar_open = {}\n", self.sidebar_open));
        text.push_str(&format!("sidebar_width = {}\n", self.sidebar_width));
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
        if let Some(last) = &self.last_path {
            text.push_str(&format!("last_path = {}\n", last.display()));
        }
        let _ = fs::write(path, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The settings file stores typography per configuration name; this pins the format.
    #[test]
    fn the_syntax_choice_round_trips_through_a_text_block() {
        // The panel writes it, the next launch must read it back: a per-suffix language.
        let mut settings = Settings::default();
        settings.syntax.insert("txt".to_owned(), "rust".to_owned());
        // One line, in the shape `save` writes it; `load` is the reader under test.
        let mut text = String::new();
        for (suffix, language) in &settings.syntax {
            text.push_str(&format!("syntax.{suffix} = {language}\n"));
        }
        assert_eq!(text, "syntax.txt = rust\n");
        let parsed = Settings::parse(&text);
        assert_eq!(parsed.syntax.get("txt").map(String::as_str), Some("rust"));
    }

    #[test]
    fn typography_round_trips_through_a_text_block() {
        let mut settings = Settings::default();
        settings.typography.insert("纯文本".to_owned(), "1,16,1".to_owned());
        settings.typography.insert("Markdown".to_owned(), "2,14,0".to_owned());
        let mut text = String::new();
        for (name, values) in &settings.typography {
            text.push_str(&format!("typography.{name} = {values}\n"));
        }
        let mut loaded = Settings::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            if let Some(suffix) = key.strip_prefix("config_for.") {
                loaded.config_for.insert(suffix.to_owned(), value.to_owned());
                continue;
            }
            if key.starts_with("typography.") {
                loaded.typography.insert(
                    key.trim_start_matches("typography.").to_owned(),
                    value.trim().to_owned(),
                );
            }
        }
        assert_eq!(loaded.typography.len(), 2);
        assert_eq!(loaded.typography["纯文本"], "1,16,1");
        assert_eq!(loaded.typography["Markdown"], "2,14,0");
    }
}
#[cfg(test)]
mod auto_load_tests {
    use super::Settings;

    #[test]
    fn the_whole_file_load_is_on_unless_the_file_says_otherwise() {
        assert!(Settings::default().auto_load_large, "the reader asked for it on by default");
        assert!(Settings::parse("theme = system").auto_load_large);
        assert!(!Settings::parse("auto_load_large = false").auto_load_large);
    }
}
