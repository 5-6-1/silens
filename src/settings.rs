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
    /// `key.save = ctrl+shift+s`: the keys the reader bound, by action name.
    pub keys: std::collections::BTreeMap<String, String>,
    /// `light`, `dark` or `system`.
    pub theme: String,
    /// A theme pack from the `themes` folder beside this file; absent means the built-in one.
    ///
    /// A pack is overrides, not a whole palette, so a name whose file is gone falls back instead
    /// of leaving the window colourless.
    pub theme_name: Option<String>,
    /// How far to lighten (`+`) or darken (`-`) every colour of the palette.
    pub brightness: i32,
    /// Which GPU backend draws the window: `auto`, `glow` or `wgpu`.
    ///
    /// `auto` means OpenGL first and the other one if that cannot make a context — a display
    /// driver that fails to start takes OpenGL with it, and Windows has no software OpenGL.
    pub renderer: String,
    /// Set when the last launch found no hardware adapter (only WARP, which a failed display
    /// driver leaves behind). `renderer = auto` then opens the CPU shell instead of a window
    /// that takes half a second a frame.
    pub software_adapter: bool,
    /// Profiles laid over this file, in the order they were mounted.
    pub mount: Vec<String>,
    /// Which profile supplied each key. Derived at load, never written: it is how `render` knows
    /// what to leave out and how `settings get` can say where a value came from.
    pub sources: std::collections::BTreeMap<String, String>,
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
            keys: Default::default(),
            theme: "system".to_owned(),
            theme_name: None,
            brightness: 0,
            renderer: "auto".to_owned(),
            software_adapter: false,
            mount: Vec::new(),
            sources: Default::default(),
            session: Vec::new(),
            typography: Default::default(),
        }
    }
}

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
                "theme_name" => {
                    settings.theme_name = (!value.is_empty()).then(|| value.to_owned());
                }
                "brightness" => {
                    if let Ok(offset) = value.parse() {
                        settings.brightness = offset;
                    }
                }
                "renderer" => settings.renderer = value.to_owned(),
                "adapter" => {
                    settings.software_adapter = value.trim().eq_ignore_ascii_case("software")
                }
                "font_file" => settings.font_file = Some(value.to_owned()),
                // The mount list is the reader's decision about layers, so it lives in their
                // file; a profile may not mount another profile (`layers::apply` skips it).
                "mount" => {
                    settings.mount = value
                        .split(',')
                        .map(str::trim)
                        .filter(|name| !name.is_empty())
                        .map(str::to_owned)
                        .collect();
                }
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
                key if key.starts_with("key.") => {
                    settings
                        .keys
                        .insert(key.trim_start_matches("key.").to_owned(), value.to_owned());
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

    /// The reader's own file: what `save` writes, and what the next launch will read before any
    /// profile is laid over it.
    ///
    /// Keys a mounted profile supplied are left out on purpose — the file records decisions, not
    /// the state they produced, otherwise unmounting a profile would change nothing.
    pub(crate) fn render(&self) -> String {
        crate::layers::strip(&self.body(), &self.sources)
    }

    /// Everything in force, profile keys included: what the `settings` command prints, so a host
    /// can see the state the window is actually in.
    pub(crate) fn render_effective(&self) -> String {
        self.body()
    }

    /// The text of every key, in file order, sections included.
    fn body(&self) -> String {
        // Grouped by what changes them: the window, the session, and the per-suffix map that is
        // the real configuration surface. Headings are read back as nothing.
        let mut text = String::from("# just-open settings\n\n[window]\n");
        text.push_str(&format!("font_size = {}\n", self.font_size));
        text.push_str(&format!("wrap = {}\n", self.wrap));
        text.push_str(&format!("auto_load_large = {}\n", self.auto_load_large));
        text.push_str(&format!("theme = {}\n", self.theme));
        // Written only when they exist, so the plain file stays as short as the decision.
        if let Some(name) = &self.theme_name {
            text.push_str(&format!("theme_name = {name}\n"));
        }
        if self.brightness != 0 {
            text.push_str(&format!("brightness = {}\n", self.brightness));
        }
        text.push_str(&format!("renderer = {}\n", self.renderer));
        // Only the exceptional verdict is written: no line means the last launch found hardware.
        if self.software_adapter {
            text.push_str("adapter = software\n");
        }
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
        if !self.mount.is_empty() {
            text.push_str(&format!("mount = {}\n", self.mount.join(", ")));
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
        for (action, chord) in &self.keys {
            text.push_str(&format!("key.{action} = {chord}\n"));
        }
        text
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

#[cfg(test)]
mod appearance_tests {
    use super::Settings;

    #[test]
    fn a_pack_and_an_offset_survive_a_round_trip() {
        let settings = Settings {
            theme_name: Some("dracula".to_owned()),
            brightness: -7,
            ..Settings::default()
        };
        let reread = Settings::parse(&settings.render());
        assert_eq!(reread.theme_name.as_deref(), Some("dracula"));
        assert_eq!(reread.brightness, -7);
    }

    #[test]
    fn an_empty_pack_name_is_no_pack_and_the_plain_file_mentions_neither() {
        assert_eq!(Settings::parse("theme_name = \n").theme_name, None);
        let text = Settings::default().render();
        assert!(!text.contains("theme_name"), "{text}");
        assert!(!text.contains("brightness"), "{text}");
    }
}
