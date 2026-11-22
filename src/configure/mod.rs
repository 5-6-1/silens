//! Configurations: the traits a renderer implements, and the registry that lists them.

mod csv;
mod grammars;
mod image;
mod json;
mod mappings;
mod markdown;
mod markdown_outline;
mod markdown_outline_panel;
pub(crate) mod markdown_page;
mod svg;
mod text;

pub(crate) use csv::CsvConfigure;
pub(crate) use image::ImageConfigure;
pub(crate) use json::JsonConfigure;
pub(crate) use mappings::Mappings;
pub(crate) use markdown::MarkdownConfigure;
pub(crate) use svg::SvgConfigure;
pub(crate) use text::syntax_hint;
pub(crate) use text::{DefaultConfigure, ReadOnlyConfigure};

/// In match order: the first configuration admitting a suffix wins.
pub(crate) static CONFIGURES: [&dyn Configure; 7] = [
    &MarkdownConfigure,
    &CsvConfigure,
    &JsonConfigure,
    &SvgConfigure,
    &ImageConfigure,
    &ReadOnlyConfigure,
    &DefaultConfigure,
];

/// Index of the universal fallback inside [`CONFIGURES`].
pub(crate) const PLAIN_CONFIG: usize = 6;

/// Index of the read-only configuration, which a large file opens with.
pub(crate) const READ_ONLY_CONFIG: usize = 5;

/// The index of a configuration by name, resolving the names that were merged away: a
/// `settings.conf` or session line that still says 纯文本 or 高亮 has to keep working.
pub(crate) fn by_name(name: &str) -> Option<usize> {
    let name = match name {
        "纯文本" | "高亮" => "默认",
        other => other,
    };
    CONFIGURES.iter().position(|configure| configure.name() == name)
}

use std::collections::HashMap;

use egui::Ui;
use just_open::types::document::{Data, Document};

/// The two forms a tab can be in: rendering (read) or editing (write).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    View,
    #[default]
    Edit,
}

/// Something a renderer produced and keeps around; `bytes` is the cache budget's unit.
mod cache;
pub(crate) use cache::{Artifact, Cache};

/// Something the renderer wants the shell to do, because the renderer owns the
/// input (a WebView) or because the action belongs to the application.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Command {
    Save,
    Find,
    Goto,
    CloseTab,
    /// Ask the shell to move the active configuration's zoom, the same way `Ctrl+=` does.
    Zoom(Zoom),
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
    /// The body font of the active configuration: family and size together. A renderer that
    /// lays text out itself (Markdown, HTML) needs this, or the font picker does nothing here.
    pub font: egui::FontId,
    /// Search hits as byte ranges of the document text (empty when not searching).
    #[allow(dead_code)]
    pub highlights: &'a [(usize, usize)],
    /// A nonce bumped when the reader asks for the next/previous match, and the direction.
    /// A renderer with its own layout moves its own active match with it.
    #[allow(dead_code)]
    pub find_advance: (u64, i32),
    /// The search query itself: a renderer with its own layout (Markdown) highlights by
    /// matching its *visible* text, which needs the string, not the byte ranges.
    pub query: &'a str,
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
    /// Which side this configuration belongs to. A renderer by default; a configuration
    /// that edits text says [`Aspect::Edit`].
    fn aspect(&self) -> Aspect {
        Aspect::Render
    }

    /// Whether this configuration only reads. A read-only configuration shows the text (and
    /// may highlight it), but typing, pasting and deleting leave the document alone: that is
    /// what makes a very large file safe to open without loading it whole.
    fn read_only(&self) -> bool {
        false
    }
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

/// Which side a configuration belongs to: a property of the configuration, not of the
/// window. `纯文本` is how you *edit*, `Markdown` how you *read*; a type with no renderer
/// has no render side at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    Render,
    Edit,
}
impl Aspect {
    /// The name shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Render => "渲染",
            Self::Edit => "编辑",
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

    /// Whether the document is text that should be read into memory. A PDF is not,
    /// yet its renderer needs the text layer; a binary format returns false here
    /// and is never decoded.
    fn loads_text(&self) -> bool {
        true
    }
    /// Whether this configuration can show a file whose bytes are not text at all. An image
    /// renderer can; a Markdown or text configuration cannot, and says so by leaving this false
    /// — the body then explains the file is binary instead of painting replacement characters.
    fn renders_binary(&self) -> bool {
        false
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

#[cfg(test)]
#[path = "aspect_tests.rs"]
mod aspect_tests;
#[cfg(test)]
mod markdown_geometry;
#[cfg(test)]
mod markdown_layout_tests;
#[cfg(test)]
mod markdown_search_tests;
#[cfg(test)]
#[path = "name_tests.rs"]
mod name_tests;
