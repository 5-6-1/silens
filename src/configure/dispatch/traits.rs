//! The traits a renderer implements: painting, identity, and the knobs it offers.

use std::collections::HashMap;

use egui::Ui;
use silens::types::document::{Data, Document};

use super::aspect::Aspect;
use super::typography::typography_parameters;
use super::{Action, Command, Layers, ParamChange, View, Zoom};

#[allow(dead_code)]
pub trait Render {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>);

    /// Whether this renderer's body is the shared text view for this frame, so the shell gathers
    /// the document and state before asking it to paint.
    fn wants_text_body(&self, _editable: bool) -> bool {
        false
    }

    /// Whether this renderer's body is the configuration form tool for this frame, so the shell
    /// gathers the form state before asking it to paint.
    fn wants_conf_form(&self) -> bool {
        false
    }

    /// The renderer's own floating layers for this frame, and whether one is a modal.
    fn overlays(
        &mut self, _ctx: &egui::Context, _selection: Option<(std::ops::Range<usize>, String)>,
    ) -> Layers {
        Layers::default()
    }

    /// The document commands this renderer puts in the menu bar's middle slot.
    fn document_tools(&mut self, _ui: &mut Ui) -> Option<Command> {
        None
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

    /// The shell ran a command that changed the document: project the file again.
    fn refreshed(&mut self) {}

    /// The reader typed: `span` is the range the edit covered, `len` the bytes it wrote there.
    fn typed(&mut self, _span: std::ops::Range<usize>, _len: usize) {}

    /// Whether a projection still wants the frame it asked for after the last one was drawn.
    fn wants_repaint(&self) -> bool {
        false
    }

    /// Take the configuration's own keyboard chords out of this frame's input and hand the shell
    /// the commands they stand for. `selection` is the active editor's selected text. `None`
    /// means no chord fired; `Some` with an empty list means the renderer consumed a chord itself.
    fn take_chords(
        &mut self, _ctx: &egui::Context, _selection: &str, _editable: bool,
    ) -> Option<Vec<Command>> {
        None
    }

    /// The source byte under a point of this renderer's own surface, for in-place editing.
    /// Renderers that cannot answer (a PDF, a foreign page) leave it at `None` and stay read-only.
    fn byte_at(&self, _pos: egui::Pos2) -> Option<usize> {
        None
    }

    /// Test-only typed access to the Markdown session, used by frame tests that inspect page
    /// navigation. Production code reaches the page only through this trait's hooks.
    #[cfg(test)]
    fn markdown_session(&self) -> Option<&crate::configure::markdown::MarkdownRender> {
        None
    }

    #[cfg(test)]
    fn markdown_session_mut(&mut self) -> Option<&mut crate::configure::markdown::MarkdownRender> {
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

/// The read half: how a document of this kind is rendered.
#[allow(dead_code)]
pub trait RenderConfigure: Identity {
    fn render(&self, t: &Document) -> Option<Box<dyn Render>>;
    /// Create a renderer together with the key-session handle it owns. Configurations with no
    /// plain body leave the default empty handle; the shell never asks a renderer for it later.
    fn render_with_session(
        &self, t: &Document,
    ) -> Option<(Box<dyn Render>, crate::configure::plain::session::SharedSession)> {
        Some((self.render(t)?, crate::configure::plain::session::empty()))
    }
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
    /// Whether this configuration draws a page of its own rather than the document's text.
    ///
    /// A table, a picture, a hex dump: the name of such a page is the answer to "what is this
    /// tab showing", and the status strip says it instead of a line and column that are not on
    /// the screen. Plain text and the Markdown page stay text, so they keep their place.
    fn is_page(&self) -> bool {
        false
    }

    /// Whether the page lays text out from a copy of the document's text.
    ///
    /// The pages that do (a Markdown render, a CSV table, a JSON tree) are handed the text in
    /// [`View::source`]; the plain viewer and the hex dump read the document directly. The shell
    /// asks before it copies: a megabyte of text was being cloned every frame for pages that
    /// never looked at it.
    fn reads_source(&self) -> bool {
        false
    }

    fn renders_binary(&self) -> bool {
        false
    }
    fn opens_rendered(&self) -> bool {
        false
    }
    /// The picture's own size, when this configuration shows one: `736 B` does not tell a
    /// 200×120 icon from a scan.
    fn pixel_size(&self, _path: &std::path::Path) -> Option<(u32, u32)> {
        None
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

/// How a configuration parameter is presented and changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParameterKind {
    /// A two-state switch, stored as `0.0` or `1.0` in the parameter table.
    Switch,
    /// A bounded numeric knob with an explicit increment and display precision.
    Range { step: f32, decimals: usize },
}

/// One adjustable knob of a configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parameter {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ParameterKind,
    pub min: f32,
    pub max: f32,
    pub default: f32,
}

impl Parameter {
    /// A tick row whose value lives as `0.0`/`1.0` in the shared table.
    pub const fn switch(key: &'static str, label: &'static str, default: bool) -> Self {
        Self {
            key,
            label,
            kind: ParameterKind::Switch,
            min: 0.0,
            max: 1.0,
            default: if default { 1.0 } else { 0.0 },
        }
    }

    /// A numeric knob that steps by whole units.
    pub const fn range(
        key: &'static str, label: &'static str, min: f32, max: f32, default: f32,
    ) -> Self {
        Self {
            key,
            label,
            kind: ParameterKind::Range { step: 1.0, decimals: 0 },
            min,
            max,
            default,
        }
    }

    pub fn is_switch(&self) -> bool {
        matches!(self.kind, ParameterKind::Switch)
    }

    /// The increment a numeric knob steps by; switches step by one when toggled.
    pub fn step(&self) -> f32 {
        match self.kind {
            ParameterKind::Switch => 1.0,
            ParameterKind::Range { step, .. } => step,
        }
    }

    /// How many decimals the menu should show and keep for this parameter.
    pub fn decimals(&self) -> usize {
        match self.kind {
            ParameterKind::Switch => 0,
            ParameterKind::Range { decimals, .. } => decimals,
        }
    }
}

/// Values for one configuration's parameters.
pub type ParameterValues = HashMap<&'static str, f32>;

#[cfg(test)]
mod parameter_kind_tests {
    use super::{Parameter, ParameterKind};

    #[test]
    fn switches_and_ranges_declare_their_kind_explicitly() {
        let readonly = Parameter::switch("readonly", "只读", false);
        assert!(readonly.is_switch());
        assert_eq!(readonly.kind, ParameterKind::Switch);
        assert_eq!((readonly.step(), readonly.decimals()), (1.0, 0));
        assert_eq!((readonly.min, readonly.max, readonly.default), (0.0, 1.0, 0.0));

        let outline = Parameter::switch("outline", "config-outline", true);
        assert!(outline.is_switch());
        assert_eq!(outline.default, 1.0);

        let zoom = Parameter::range("zoom", "zoom-label", 10.0, 400.0, 100.0);
        assert!(!zoom.is_switch());
        assert_eq!(zoom.kind, ParameterKind::Range { step: 1.0, decimals: 0 });
        assert_eq!((zoom.step(), zoom.decimals()), (1.0, 0));
        assert_eq!((zoom.min, zoom.max, zoom.default), (10.0, 400.0, 100.0));
    }
}
