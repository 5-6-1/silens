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
    /// Whether the theme pack named by `theme_name` is used; off means the built-in palette.
    pub theme_pack: bool,
    /// Name of a theme pack from the `themes` folder beside this file or a built-in one.
    ///
    /// A pack is overrides, not a whole palette, so a name that cannot be resolved at load
    /// falls back to the built-in colours instead of leaving the window colourless.
    pub theme_name: String,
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
            theme_pack: false,
            theme_name: String::new(),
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
        legacy::parse(text)
    }

    /// Read a file's text strictly: a broken typed document is an error rather than defaults.
    pub(crate) fn parse_checked(text: &str) -> Result<Self, ()> {
        if typed::is_typed(text) {
            return typed::parse_checked(text).ok_or(());
        }
        Ok(Self::parse(text))
    }

    /// Rewrite a damaged settings document into the complete self-describing form. Every
    /// readable row is kept, broken rows are dropped, and missing fields return to defaults.
    pub(crate) fn repair_document(text: &str) -> String {
        repair::document(text)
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
