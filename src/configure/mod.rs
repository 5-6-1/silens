//! Configurations: the traits a renderer implements, and the registry that
//! lists them. One format lives in one file here; adding a format means adding
//! a module and one line to `CONFIGURES`.

mod csv;
mod html;
mod json;
mod markdown;
mod pdf;
mod svg;
mod text;

pub(crate) use csv::CsvConfigure;
pub(crate) use html::HtmlConfigure;
pub(crate) use json::JsonConfigure;
pub(crate) use markdown::MarkdownConfigure;
pub(crate) use pdf::PdfConfigure;
pub(crate) use svg::SvgConfigure;
pub(crate) use text::{DefaultConfigure, HighlightConfigure};

/// Every configuration, in match order: the first one admitting a suffix wins.
/// One format lives in one file next to this one; adding a format means adding a
/// module and one line here.
pub(crate) static CONFIGURES: [&dyn Configure; 8] = [
    &MarkdownConfigure,
    &HtmlConfigure,
    &CsvConfigure,
    &JsonConfigure,
    &PdfConfigure,
    &SvgConfigure,
    &HighlightConfigure,
    &DefaultConfigure,
];

/// Index of the universal fallback inside [`CONFIGURES`].
pub(crate) const PLAIN_CONFIG: usize = 7;

use std::collections::HashMap;

use egui::{TextureHandle, Ui};
use just_open::types::document::{Data, Document, Source};

/// The two forms a tab can be in: rendering (read) or editing (write).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    View,
    #[default]
    Edit,
}

/// Something a renderer produced and keeps around (raster texture today, laid-out
/// galleys later). `bytes` is the accounting unit for the cache budget.
#[derive(Clone)]
pub struct Artifact {
    pub texture: Option<TextureHandle>,
    /// Text a renderer produced once (PDF text layer, parsed Markdown, ...).
    pub text: Option<String>,
    pub bytes: usize,
}

/// A shared, byte-budgeted cache. Renderers key it (path + mtime + width + zoom)
/// so expensive work (resvg, typst, OOXML) is not repeated per frame.
pub struct Cache {
    entries: HashMap<String, Artifact>,
    bytes: usize,
    budget: usize,
}

impl Default for Cache {
    fn default() -> Self {
        Self::new(64 * 1024 * 1024)
    }
}

impl Cache {
    pub fn new(budget: usize) -> Self {
        Self { entries: HashMap::new(), bytes: 0, budget }
    }

    pub fn entry(&self, key: &str) -> Option<&Artifact> {
        self.entries.get(key)
    }

    pub fn put(&mut self, key: String, artifact: Artifact) {
        self.entries.insert(key, artifact);
        self.bytes = self.entries.values().map(|entry| entry.bytes).sum();
        while self.bytes > self.budget && self.entries.len() > 1 {
            let Some(victim) = self.entries.keys().next().cloned() else {
                break;
            };
            if let Some(removed) = self.entries.remove(&victim) {
                self.bytes = self.bytes.saturating_sub(removed.bytes);
            }
        }
    }
}

/// Something the renderer wants the shell to do, because the renderer owns the
/// input (a WebView) or because the action belongs to the application.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Command {
    Save,
    Find,
    Goto,
    CloseTab,
}

/// Everything a renderer may touch for one frame.
pub struct View<'a> {
    pub doc: &'a mut Document,
    /// Content width in points; rasterising renderers target this.
    pub width: f32,
    /// 1.0 = 100%.

    /// Scroll position for this tab, in points. Text renderers own the scrolling
    /// and write the resulting offset back here so switching modes keeps the place.
    pub scroll_offset: f32,
    /// Apply scroll_offset this frame (a restore or jump), instead of every
    /// frame, which would fight the scroll area.
    pub scroll_pending: bool,
    /// Set by a renderer that virtualises rows when the reader is at the end of
    /// what is loaded; the shell uses it to pull the next window from disk.
    pub reached_end: bool,
    /// Set by a renderer that changed the document (e.g. a Markdown task box),
    /// so the shell can mark the tab modified.
    pub edited: bool,
    /// Values of the active configuration's parameters.
    pub params: &'a ParameterValues,
    /// Search hits as byte ranges of the document text (empty when not searching).
    #[allow(dead_code)]
    pub highlights: &'a [(usize, usize)],
    pub cache: &'a mut Cache,
    /// The frame's palette. Configurations must draw with these colours; that is
    /// what makes a configuration correct in both appearances without knowing
    /// they exist.
    pub palette: &'a crate::theme::Palette,
    /// Commands raised by the renderer this frame; the shell drains them.
    #[allow(dead_code)]
    pub commands: &'a mut Vec<Command>,
}

impl View<'_> {
    pub fn source(&self) -> Option<(&std::path::Path, u64)> {
        match self.doc.source() {
            Source::Direct(path) => Some((path.as_path(), self.doc.size())),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub fn text(&self) -> Option<&str> {
        match self.doc.data() {
            Data::Text(text) => Some(&text.text),
            _ => None,
        }
    }
}

#[allow(dead_code)]
pub trait Render {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>);

    /// Whether it can switch to the other form, given the document.
    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }

    /// Scroll to a source line. Renderers that have no notion of lines (a
    /// foreign HTML page, a PDF) leave this at the default and report `false`,
    /// so the shell can say "not supported" instead of pretending.
    fn goto_line(&mut self, _line: usize) -> bool {
        false
    }

    /// Which source line is at the top of the viewport, when knowable.
    fn current_line(&self) -> Option<usize> {
        None
    }
}

/// Identity both halves of a configuration share: what it is called and which
/// suffixes it presents.
pub trait Identity: Send + Sync {
    fn name(&self) -> &'static str;
    /// Suffixes this configuration presents. An empty list means "not by suffix".
    fn suit(&self) -> &'static [&'static str];
    /// Whether it may present a document with this suffix, so a file is only
    /// ever offered the configurations that actually apply to it.
    fn admits(&self, suffix: Option<&str>) -> bool {
        match suffix {
            Some(suffix) => self.suit().contains(&suffix),
            None => false,
        }
    }
}

/// Which way a zoom goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoom {
    In,
    Out,
    Reset,
}

/// An action that only a configuration can interpret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Scale the text, in either direction, or back to 100%.
    Zoom(Zoom),
}

/// A parameter change a configuration decided on.
#[derive(Clone, Copy, Debug)]
pub struct ParamChange {
    pub key: &'static str,
    pub value: f32,
}

/// The read half: how a document of this kind is rendered.
#[allow(dead_code)]
pub trait RenderConfigure: Identity {
    fn render(&self, t: &Document) -> Option<Box<dyn Render>>;
    /// The text a renderer presents, when it presents text at all.
    fn text<'a>(&self, doc: &'a Document) -> Option<&'a str> {
        match doc.data() {
            Data::Text(text) => Some(text.text.as_str()),
            _ => None,
        }
    }

    /// Whether this configuration offers an editor. Render-only configurations
    /// (the ones that present a table, a page, a tree) return false, and the mode
    /// control then shows a single read-only state.
    fn editable(&self) -> bool {
        false
    }

    /// Whether this configuration draws its text in place (the shared text view)
    /// instead of supplying a renderer of its own.
    fn render_is_text(&self) -> bool {
        false
    }

    /// Whether the document is text that should be read into memory. A PDF is not,
    /// yet its renderer needs the text layer; a binary format returns false here
    /// and is never decoded.
    fn loads_text(&self) -> bool {
        true
    }
    fn opens_rendered(&self) -> bool {
        false
    }
    /// Knobs the reader can tune for this renderer.
    fn parameters(&self) -> Vec<Parameter> {
        typography_parameters()
    }

    /// Byte ranges that match `query` in `text`. The default is a plain
    /// case-(in)sensitive substring scan; a configuration that renders something
    /// structured can answer differently (a table searching its cells, a document
    /// searching only its body).
    fn search(&self, text: &str, query: &str, case: bool) -> Vec<(usize, usize)> {
        if query.is_empty() {
            return Vec::new();
        }
        let haystack = if case { text.to_owned() } else { text.to_lowercase() };
        let needle = if case { query.to_owned() } else { query.to_lowercase() };
        let mut hits = Vec::new();
        let mut from = 0;
        while let Some(offset) = haystack[from..].find(&needle) {
            let start = from + offset;
            hits.push((start, start + needle.len()));
            from = start + needle.len().max(1);
            if hits.len() > 20_000 {
                break;
            }
        }
        hits
    }

    /// Handle a semantic action. The default maps zoom onto a `size` parameter,
    /// which is what most renderers need; a configuration overrides this when its
    /// notion of scale is different.
    fn act(&self, action: Action, values: &ParameterValues) -> Option<ParamChange> {
        let size = self.parameters().into_iter().find(|parameter| parameter.key == "size")?;
        let current = values.get(size.key).copied().unwrap_or(size.default);
        let value = match action {
            Action::Zoom(Zoom::In) => (current + 1.0).min(size.max),
            Action::Zoom(Zoom::Out) => (current - 1.0).max(size.min),
            Action::Zoom(Zoom::Reset) => size.default,
        };
        (value != current).then_some(ParamChange { key: size.key, value })
    }

    /// Still offered in the configuration menu for suffixes outside `suit`, even
    /// though it is not the default there.
    fn any_suffix(&self) -> bool {
        false
    }
}

/// The write half: how a document of this kind is edited.
///
/// Editing is not the renderer's business: a `.md` renders as CommonMark yet is
/// edited as source text, and a `.csv` renders as a table yet is edited as text
/// too. Keeping the two halves apart is what lets each be chosen on its own.
#[allow(dead_code, reason = "the UI picks editors up in the next stage")]
pub trait EditConfigure: Identity {
    /// Whether this editor can handle the document at all.
    fn editable(&self) -> bool {
        true
    }
    /// Knobs the writer can tune for this editor.
    fn parameters(&self) -> Vec<Parameter> {
        Vec::new()
    }
}

/// Backwards-compatible alias: every renderer is also a configuration.
pub trait Configure: RenderConfigure {}
impl<T: RenderConfigure + ?Sized> Configure for T {}

/// One adjustable knob of a configuration.
#[derive(Clone)]
pub struct Parameter {
    pub key: &'static str,
    pub label: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
}

/// Values for one configuration's parameters.
pub type ParameterValues = HashMap<&'static str, f32>;
pub(crate) mod typography;
pub use typography::typography_parameters;

/// Suffixes that have a grammar in the bundled set. A static list keeps the
/// grammar set (and its memory) unloaded until highlighting is actually used.
const HIGHLIGHT_SUFFIXES: &[&str] = &[
    "rs", "py", "pyi", "js", "jsx", "mjs", "ts", "tsx", "json", "toml", "yaml", "yml", "ini",
    "cfg", "c", "h", "cc", "cpp", "cxx", "hpp", "cs", "java", "kt", "kts", "go", "rb", "php", "pl",
    "lua", "sh", "bash", "zsh", "bat", "cmd", "ps1", "html", "htm", "xml", "svg", "css", "scss",
    "sass", "md", "markdown", "mdx", "sql", "diff", "patch", "cmake", "tex", "typ", "proto",
    "graphql", "swift", "scala", "ex", "exs", "erl", "hs", "ml", "r", "jl", "nim", "zig", "v",
];
