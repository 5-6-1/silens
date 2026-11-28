//! Configurations: the traits a renderer implements, and the registry that lists them.

mod csv;
mod edit;
mod grammars;
mod host;
mod image;
mod json;
mod mappings;
pub(crate) mod markdown;
mod markdown_outline;
mod markdown_outline_panel;
mod overlay;
pub(crate) mod plain;
mod svg;
mod text;

pub(crate) use csv::CsvConfigure;
pub(crate) use edit::Configure;
// Phase 2 gives both a caller: the tool strip and the bottom strip read them off `Configure`.
#[allow(unused_imports)]
pub(crate) use edit::{StripPiece, Tool};
pub(crate) use host::{Frame, Host, TabRef};
pub(crate) use image::ImageConfigure;
pub(crate) use json::JsonConfigure;
pub(crate) use mappings::Mappings;
pub(crate) use markdown::MarkdownConfigure;
// Phase 3 puts a layer on top of a page with this; today the cards draw their own areas.
#[allow(unused_imports)]
pub(crate) use overlay::OverlayScope;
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

/// Index of the universal fallback inside [`CONFIGURES`], and of the read-only one a large file
/// opens with.
pub(crate) const PLAIN_CONFIG: usize = 6;
pub(crate) const READ_ONLY_CONFIG: usize = 5;

/// Index by name, resolving names that were merged away (纯文本/高亮 still have to work).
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

mod command;
pub(crate) use command::{Align, Command};

/// Everything a renderer may touch for one frame.
pub struct View<'a> {
    pub doc: &'a mut Document,
    /// Content width in points; rasterising renderers target this, 1.0 meaning 100%.
    pub width: f32,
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
    /// Whether this frame may change the document: the shell's mode says "editing", and the
    /// configuration says it is an editing one. A renderer reads it instead of guessing from
    /// the mode, and no body is chosen from it.
    #[allow(dead_code)]
    pub editable: bool,
    /// Values of the active configuration's parameters.
    pub params: &'a ParameterValues,
    /// The body font of the active configuration: family and size together. A renderer that
    /// lays text out itself (Markdown, HTML) needs this, or the font picker does nothing here.
    pub font: egui::FontId,
    /// The live text of the tab, when it has a buffer: the one model the reader is looking at.
    /// A renderer must draw this instead of the document's own text, or the page shows what was
    /// last read from disk while the source shows what was typed. `None` means there is no buffer
    /// (a read-only or routed document) and the document's text is the only text there is.
    #[allow(dead_code)]
    pub source: Option<&'a str>,
    /// A nonce bumped when the reader asks for the next/previous match, and the direction.
    /// A renderer with its own layout moves its own active match with it.
    #[allow(dead_code)]
    pub find_advance: (u64, i32),
    /// The search query in force this frame; a renderer that highlights its own text needs it.
    pub query: String,
    pub cache: &'a mut Cache,
    /// The frame's palette. Configurations must draw with these colours; that is
    /// what makes a configuration correct in both appearances without knowing
    /// they exist.
    pub palette: &'a crate::theme::Palette,
    /// Where the editor's caret is, in bytes. A page that edits in place draws *this* caret, so
    /// the one the reader sees is the one typing, undo and the status bar already use.
    pub caret: usize,
    /// The editor's selection, as the two ends of a byte range, when it has one.
    pub selection: Option<(usize, usize)>,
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

    /// Draw a body that needs the shell as well as the view.
    ///
    /// A renderer that only paints is handed everything it may read through `View` and overrides
    /// nothing here. A body that also *acts* — moving a tab, saving, noticing a file it hears from
    /// a card — needs the host, and `View` cannot carry it because the view already borrows the
    /// document. Such a body answers `true` here, and the shell then leaves the drawing to it.
    fn body(&mut self, _ui: &mut Ui, _host: &mut dyn Host) -> bool {
        false
    }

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

    /// A command the shell just ran changed the document: a page that projects the file may now
    /// have to project it again. A renderer that reads the file each frame does nothing here.
    fn refreshed(&mut self) {}

    /// The reader typed into the document. A projection still has to show the words that arrived,
    /// but it need not render the marks around them until something asks for that.
    fn typed(&mut self) {}

    /// The source byte under a point of this renderer's own surface.
    ///
    /// A renderer that can say which byte it drew at a point can also be edited in place; one
    /// that cannot (a PDF, a foreign page) leaves this at `None` and stays read-only there.
    /// No caller yet: the in-place editing of a rendered page uses it from Phase 2 on.
    fn byte_at(&self, _pos: egui::Pos2) -> Option<usize> {
        None
    }

    /// Where a source byte sits on this renderer's surface, so a caret can be drawn on it.
    ///
    /// The mirror of [`Render::byte_at`], and `None` for the same reason. No caller yet.
    fn pos_of(&self, _byte: usize) -> Option<egui::Pos2> {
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

mod aspect;
pub use self::aspect::Aspect;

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
#[path = "name_tests.rs"]
mod name_tests;
