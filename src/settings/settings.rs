//! Tiny, dependency-free settings file under `%APPDATA%\silens\settings.conf`.
//!
//! New files are read and written through the typed document in `settings/settings/model/typed.rs`
//! (quoted text, option lists, bare numbers and switches). The old `key = value` form is still read
//! for existing files and mounted profiles; unknown keys are ignored for compatibility.

use std::path::PathBuf;

include!("settings_declare.rs");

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
    /// Interface language: `auto` (whatever the system asks for), or a tag like `zh-Hant`.
    ///
    /// One choice for the whole window, not per configuration: a reader reads the menus in one
    /// language whatever file is open. `auto` is resolved at startup by `i18n::resolve`.
    pub lang: String,
    /// How far to lighten (`+`) or darken (`-`) every colour of the palette.
    pub brightness: i32,
    /// Which backend draws the window: `auto`, `glow` or `wgpu`.
    ///
    /// `auto` opens the GPU window (`wgpu`, D3D12); the CPU shell is used only when the last
    /// launch found no hardware adapter, or when `software` or `--software` asks for it.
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
    /// Optional language service switches and per-language overrides, kept in settings.conf.
    pub lsp_enabled: bool,
    pub lsp_inlay_hints: bool,
    pub lsp_on_type_formatting: bool,
    pub lsp_semantic_colors: bool,
    pub lsp_servers: std::collections::BTreeMap<String, String>,
    /// `root<TAB>language<TAB>command` consent records, in the order they were written.
    pub lsp_approved: Vec<String>,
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
            lang: "auto".to_owned(),
            brightness: 0,
            renderer: "auto".to_owned(),
            software_adapter: false,
            tools: default_tools(),
            mount: Vec::new(),
            sources: Default::default(),
            session: Vec::new(),
            typography: Default::default(),
            lsp_enabled: false,
            lsp_inlay_hints: true,
            lsp_on_type_formatting: false,
            lsp_semantic_colors: true,
            lsp_servers: Default::default(),
            lsp_approved: Vec::new(),
        }
    }
}

impl Settings {
    /// The built-in defaults for an interface language.
    ///
    /// The language itself is the one default that depends on what the reader is looking at:
    /// restoring Chinese must not silently switch the restored window to English or `auto`.
    /// Font fallback and labels already follow the resolved locale; this pins the stored value.
    pub(crate) fn default_for(locale: crate::i18n::Locale) -> Self {
        Self { lang: locale.code().to_owned(), ..Self::default() }
    }

    /// One indentation step, as Tab and the automatic indent insert it.
    ///
    /// A tab character when the reader asked for real tabs, otherwise that many spaces. `tab_width`
    /// is clamped where it is parsed, so `repeat` cannot be asked for a line-length amount.
    pub(crate) fn indent_unit(&self) -> String {
        if self.indent_tabs { "\t".to_owned() } else { " ".repeat(usize::from(self.tab_width)) }
    }

    /// Read settings from a text block: what `load` does, without the file.
    pub(crate) fn parse(text: &str) -> Self {
        if typed::is_typed(text) {
            return typed::parse(text).unwrap_or_default();
        }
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
            let key = key.trim();
            // The width can be written with the same translated name the settings page shows.
            // The old flat format still has to understand it; normalization stays in one table.
            if let Some(field) = words::find(key)
                && field.id == fields::FieldId::SidebarWidth
            {
                if let Ok(width) = value.parse::<f64>()
                    && width.is_finite()
                {
                    fields::write(field, &mut settings, fields::Value::Number(width));
                }
                continue;
            }
            match key {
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
                "lang" => settings.lang = value.to_owned(),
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
                    if let Some(index) = crate::configure::handler_by_name(value) {
                        settings
                            .config_for
                            .insert(suffix, crate::configure::CONFIGURES[index].name().to_owned());
                    }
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
        settings.sanitize_stale();
        settings
    }

    /// Read a file's text strictly: a broken typed document is an error rather than defaults.
    pub(crate) fn parse_checked(text: &str) -> Result<Self, ()> {
        if typed::is_typed(text) {
            return typed::parse_checked(text).ok_or(());
        }
        Ok(Self::parse(text))
    }

    /// The reader's own file: what `save` writes, and what the next launch will read before any
    /// profile is laid over it.
    ///
    /// Keys a mounted profile supplied are left out on purpose — the file records decisions, not
    /// the state they produced, otherwise unmounting a profile would change nothing.
    #[cfg(test)]
    pub(crate) fn render(&self) -> String {
        crate::layers::strip(&typed::render(self), &self.sources)
    }

    /// The file text owned by `settings.conf`, without the 视图 menu's quick choices.
    pub(crate) fn render_settings(&self) -> String {
        crate::layers::strip(&typed::render_settings(self), &self.sources)
    }

    /// Everything in force, profile keys included: what the `settings` command prints, so a host
    /// can see the state the window is actually in.
    pub(crate) fn render_effective(&self) -> String {
        typed::render(self)
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod settings_tests;

#[cfg(test)]
#[path = "settings/forms/more_tests.rs"]
mod more_tests;

#[cfg(test)]
#[path = "settings/forms/draft_tests.rs"]
mod draft_tests;
