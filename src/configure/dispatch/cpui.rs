//! The CPUI half of a configuration's contract, compiled only while the CPUI port is in flight.
//!
//! A configuration keeps one identity and one capability declaration. Its egui renderer and its
//! CPUI renderer are two halves of the same trait implementation: the shell asks the same
//! `Configure` object for either through `cpui_render`, so capability questions and dispatch
//! order cannot drift between the two frontends. Nothing here talks to `App` directly.

#![allow(
    dead_code,
    reason = "the CPUI renderers and shell that consume these hooks land slice by slice"
)]

use std::ops::Range;

use cpui::{Color, Ui};
use silens::types::document::Document;

use super::{Command, Layers, ParameterValues};

/// The semantic colours a CPUI renderer draws with, in CPUI's colour type.
///
/// The egui [`crate::theme::Palette`] stores `egui::Color32`; this mirror is what a CPUI
/// renderer receives, so the render contract itself names no egui type.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CpuiPalette {
    pub(crate) chrome: Color,
    pub(crate) card: Color,
    pub(crate) border: Color,
    pub(crate) border_soft: Color,
    pub(crate) text: Color,
    pub(crate) text2: Color,
    pub(crate) text3: Color,
    pub(crate) accent: Color,
    pub(crate) accent_soft: Color,
    pub(crate) link: Color,
    pub(crate) selection: Color,
    pub(crate) hover: Color,
    pub(crate) pressed: Color,
    pub(crate) close_hover: Color,
    pub(crate) line_band: Color,
    pub(crate) guide: Color,
    pub(crate) gutter: Color,
    pub(crate) syntax: CpuiSyntax,
    pub(crate) error: Color,
}

/// The syntax-highlighting tokens of [`CpuiPalette`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct CpuiSyntax {
    pub(crate) keyword: Color,
    pub(crate) string: Color,
    pub(crate) number: Color,
    pub(crate) comment: Color,
    pub(crate) function: Color,
    pub(crate) kind: Color,
}

/// What a CPUI renderer may touch for one frame, mirroring [`super::View`] without egui types.
pub(crate) struct CpuiView<'a> {
    pub(crate) doc: &'a mut Document,
    pub(crate) width: f32,
    pub(crate) scroll_offset: f32,
    pub(crate) scroll_pending: bool,
    pub(crate) reached_end: bool,
    pub(crate) edited: bool,
    pub(crate) editable: bool,
    pub(crate) params: &'a ParameterValues,
    /// Body text size in points; family selection stays the renderer's own choice for now.
    pub(crate) font_size: f32,
    pub(crate) source: Option<&'a str>,
    pub(crate) find_advance: (u64, i32),
    pub(crate) query: String,
    pub(crate) palette: &'a CpuiPalette,
    pub(crate) caret: usize,
    pub(crate) selection: Option<(usize, usize)>,
    pub(crate) commands: &'a mut Vec<Command>,
}

/// A configuration's CPUI body. The hooks answer the same questions as [`super::Render`]; a
/// renderer that has not been ported yet is absent, never a silent placeholder.
pub(crate) trait CpuiRender {
    fn draw(&mut self, ui: &mut Ui<'_>, view: &mut CpuiView<'_>);

    /// Whether this renderer's body is the shared text view for this frame.
    fn wants_text_body(&self, _editable: bool, _bytes: u64) -> bool {
        false
    }

    /// Whether this renderer's body is the configuration form tool for this frame.
    fn wants_conf_form(&self) -> bool {
        false
    }

    /// The renderer's own floating layers for this frame, and whether one is a modal.
    fn overlays(&mut self, _ui: &mut Ui<'_>, _selection: Option<(Range<usize>, String)>) -> Layers {
        Layers::default()
    }

    /// The document commands this renderer puts in the menu bar's middle slot.
    fn document_tools(&mut self, _ui: &mut Ui<'_>) -> Option<Command> {
        None
    }

    /// Whether it can switch to the other form, given the document.
    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }

    /// Scroll to a source line; renderers without lines report `false`.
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
    fn typed(&mut self, _span: Range<usize>, _len: usize) {}

    /// Whether a projection still wants a frame after the last one was drawn.
    fn wants_repaint(&self) -> bool {
        false
    }

    /// Take the configuration's own key chords out of this frame's input. `None` means no chord
    /// fired; `Some` with an empty list means the renderer consumed a chord itself.
    fn take_chords(
        &mut self, _ui: &Ui<'_>, _selection: &str, _editable: bool,
    ) -> Option<Vec<Command>> {
        None
    }

    /// The source byte under a point of this renderer's own surface, for in-place editing.
    fn byte_at(&self, _x: f32, _y: f32) -> Option<usize> {
        None
    }
}
