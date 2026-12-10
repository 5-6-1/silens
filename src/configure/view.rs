//! What a renderer may touch for one frame.

use just_open::types::document::{Data, Document};

use super::{Cache, Command, ParameterValues};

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
    /// configuration says it is an editing one. No body is chosen from it.
    #[allow(dead_code)]
    pub editable: bool,
    /// Values of the active configuration's parameters.
    pub params: &'a ParameterValues,
    /// The body font of the active configuration: family and size together. A renderer that
    /// lays text out itself (Markdown, HTML) needs this, or the font picker does nothing here.
    pub font: egui::FontId,
    /// The live text of the tab, when it has a buffer: the one model the reader is looking at, so
    /// a renderer draws this and not what was last read from disk. `None` means there is no buffer.
    #[allow(dead_code)]
    pub source: Option<&'a str>,
    /// A nonce bumped when the reader asks for the next/previous match, with its direction.
    #[allow(dead_code)]
    pub find_advance: (u64, i32),
    /// The search query in force this frame; a renderer that highlights its own text needs it.
    pub query: String,
    pub cache: &'a mut Cache,
    /// The frame's palette. Configurations must draw with these colours; that is
    /// what makes a configuration correct in both appearances without knowing
    /// they exist.
    pub palette: &'a crate::theme::Palette,
    /// Where the editor's caret is, in bytes: a page that edits in place draws *this* caret.
    pub caret: usize,
    /// The editor's selection: the two ends of a byte range, when it has one.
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
