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
    pub wrap: bool,
    /// Last opened address, reopened when the app starts without arguments.
    pub last_path: Option<PathBuf>,
    /// Sidebar visibility and width (persisted so the layout is stable).
    pub sidebar_open: bool,
    pub sidebar_width: f32,
    /// Configuration chosen by hand for a suffix, e.g. `txt = WebView 文本`.
    pub config_for: std::collections::BTreeMap<String, String>,
    /// `light`, `dark` or `system`.
    pub theme: String,
    /// Tabs to reopen: `path\tmode\tview-config\tedit-config`.
    pub session: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 13.0,
            wrap: false,
            last_path: None,
            sidebar_open: true,
            sidebar_width: 240.0,
            config_for: Default::default(),
            theme: "system".to_owned(),
            session: Vec::new(),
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
        let mut settings = Self::default();
        let Some(path) = path() else {
            return settings;
        };
        let Ok(text) = fs::read_to_string(path) else {
            return settings;
        };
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
                "theme" => settings.theme = value.to_owned(),
                "session" => settings.session.push(value.to_owned()),
                "last_path" => settings.last_path = Some(PathBuf::from(value)),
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
        text.push_str(&format!("theme = {}\n", self.theme));
        for tab in &self.session {
            text.push_str(&format!("session = {tab}\n"));
        }
        text.push_str(&format!("sidebar_open = {}\n", self.sidebar_open));
        text.push_str(&format!("sidebar_width = {}\n", self.sidebar_width));
        if let Some(last) = &self.last_path {
            text.push_str(&format!("last_path = {}\n", last.display()));
        }
        let _ = fs::write(path, text);
    }
}
