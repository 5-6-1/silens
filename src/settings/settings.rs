//! Tiny, dependency-free settings file.
//!
//! Stored as `key = value` lines under `%APPDATA%\just-open\settings.conf` so the
//! project keeps its "no new crates" rule; unknown keys are ignored, which makes
//! forward/backward compatibility free.

use std::path::PathBuf;

mod tools;
pub(crate) use self::tools::{default_tools, tool_names};

/// Where the file lives, and the two calls that touch it.
mod file;
pub use self::file::path;

/// How plain keys behave: they type, or they move.
///
/// The second option is Helix's modal editing (`key.mode = helix`). Chords that carry Ctrl —
/// saving, finding, the menus — stay what they always were in both modes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum KeyMode {
    #[default]
    Normal,
    Helix,
}

impl KeyMode {
    pub(crate) fn parse(value: &str) -> Self {
        match value.trim() {
            "helix" => Self::Helix,
            _ => Self::Normal,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub font_size: f32,
    /// The system face used by the `系统字体` family, e.g. `consola.ttf`.
    pub font_file: Option<String>,
    /// The family code the window draws text in: `0` 等宽, `1` 衬线, `2` 无衬线, `3` 系统字体.
    ///
    /// Beside [`font_size`](Settings::font_size) the window's own choice. A configuration that
    /// still declares `font` overrides it, which is what `rule.<后缀>.font` is for.
    pub font: u8,
    pub wrap: bool,
    /// Last opened address, reopened when the app starts without arguments.
    pub last_path: Option<PathBuf>,
    /// Read a big file whole in the background after the first paint (on unless turned off).
    pub auto_load_large: bool,
    /// Let the Windows 11 backdrop show through the window's own bands (Mica, design A).
    ///
    /// Off by default and harmless when on: a build that is not Windows 11, or a DWM that
    /// refuses, leaves every band at its opaque palette colour.
    pub mica: bool,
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
    /// `key.mode = helix`: modal editing, where plain keys move instead of typing.
    pub key_mode: KeyMode,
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
    /// The quick tools in the middle of the menu bar, by name (`save`, `undo`, ...).
    ///
    /// Names, not a type: a tool added later needs no migration, and an unknown one is not drawn.
    pub tools: Vec<String>,
    /// Profiles laid over this file, in the order they were mounted.
    pub mount: Vec<String>,
    /// Which profile supplied each key. Derived at load, never written: it is how `render` knows
    /// what to leave out and how `settings get` can say where a value came from.
    pub sources: std::collections::BTreeMap<String, String>,
    /// Tabs to reopen: `path\tmode\tview-config\tedit-config`.
    pub session: Vec<String>,
    /// How wide one indentation step is, in characters, when Tab or auto-indent inserts it.
    ///
    /// Three because that is what the reader asked for first (2/3/4 were all on the table); the
    /// value is clamped to 1..=16 when parsed, so a hand-edited file cannot make a line start
    /// past the right edge.
    pub tab_width: u8,
    /// Insert a real tab character instead of that many spaces.
    pub indent_tabs: bool,
    /// Each configuration's typography: `字体码,字号` by configuration name.
    ///
    /// It belongs to the configuration so a Markdown page and a log file keep their own
    /// size and family, and both sides of one file read the same values.
    pub typography: std::collections::BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: crate::configure::typography::SIZE_DEFAULT,
            font_file: None,
            font: 0,
            wrap: false,
            auto_load_large: true,
            mica: false,
            last_path: None,
            sidebar_open: true,
            sidebar_width: 240.0,
            config_for: Default::default(),
            syntax: Default::default(),
            rule: Default::default(),
            tab_width: 4,
            indent_tabs: false,
            keys: Default::default(),
            key_mode: KeyMode::Normal,
            theme: "system".to_owned(),
            theme_name: None,
            brightness: 0,
            renderer: "auto".to_owned(),
            software_adapter: false,
            tools: default_tools(),
            mount: Vec::new(),
            sources: Default::default(),
            session: Vec::new(),
            typography: Default::default(),
        }
    }
}

impl Settings {
    /// One indentation step, as Tab and the automatic indent insert it.
    ///
    /// A tab character when the reader asked for real tabs, otherwise that many spaces. `tab_width`
    /// is clamped where it is parsed, so `repeat` cannot be asked for a line-length amount.
    pub(crate) fn indent_unit(&self) -> String {
        if self.indent_tabs { "\t".to_owned() } else { " ".repeat(usize::from(self.tab_width)) }
    }

    /// Read settings from a text block: what `load` does, without the file.
    pub(crate) fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        // Whether `[window]` spoke for itself. An older build wrote the same size into every
        // `typography.<配置>` line and that line outranked `[window]`, so a file written by it
        // says the size twice; the migration below needs to know which half was the reader's
        // decision and which half was the panel copying itself around.
        let mut size_set = false;
        let mut font_set = false;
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
                        size_set = true;
                    }
                }
                "font" => {
                    if let Ok(code) = value.parse::<u8>() {
                        settings.font = code.min(3);
                        font_set = true;
                    }
                }
                "wrap" => settings.wrap = value == "true",
                "auto_load_large" => settings.auto_load_large = value != "false",
                "mica" => settings.mica = value == "true",
                "tab_width" => {
                    if let Ok(width) = value.parse::<u8>() {
                        settings.tab_width = width.clamp(1, 16);
                    }
                }
                "indent_tabs" => settings.indent_tabs = value == "true",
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
                // A comma list of tool names; an empty value means "no tools", which is a real
                // choice rather than "unset", so it is written and honoured.
                "tools" => settings.tools = tool_names(value),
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
                    // `key.mode` chooses the editing language; every other `key.*` binds one
                    // action to a chord.
                    if key == "key.mode" {
                        settings.key_mode = KeyMode::parse(value);
                    } else {
                        settings
                            .keys
                            .insert(key.trim_start_matches("key.").to_owned(), value.to_owned());
                    }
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
        settings.migrate_typography(size_set, font_set);
        settings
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
