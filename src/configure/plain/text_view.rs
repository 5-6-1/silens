//! The shared text view tool: one text frame, painted from copied inputs and handed back as values.
//!
//! The shell gathers the inputs and lends the tab's document and state for this frame; the tool
//! runs the same frame sequence as the plain body and returns what the shell has to put back and
//! carry out. It never reaches into the shell.

use std::path::PathBuf;

use egui::Ui;

use super::frame::{FrameStart, Settled};
use super::viewer::{TextPaint, ViewInputs};
use crate::{Data, Document, TabState};

use crate::app::view::binary_body::{self, BinaryChoice};

/// The per-frame flags the text view needs besides its copied paint inputs.
pub(crate) struct TextViewFlags {
    pub(crate) read_only: bool,
    pub(crate) wrap_on: bool,
    pub(crate) key_mode: crate::settings::KeyMode,
    pub(crate) overlay: Option<&'static crate::highlight_overlay::Overlay>,
}

/// What one text frame produced, for the shell to put back and carry out.
pub(crate) struct TextViewOutcome {
    pub(crate) index: usize,
    pub(crate) doc: Option<Document>,
    pub(crate) state: Option<TabState>,
    pub(crate) next_gen: u64,
    pub(crate) settled: Option<Settled>,
    pub(crate) binary: Option<BinaryChoice>,
}

struct TextViewText {
    doc: Document,
    state: TabState,
    path: Option<PathBuf>,
    flags: TextViewFlags,
    paint: TextPaint,
}

enum TextViewBody {
    Text(Box<TextViewText>),
    Binary { path: Option<PathBuf>, size: u64 },
}

/// The body of a text configuration, handed the active document and tab state for one frame.
pub(crate) struct TextView {
    index: usize,
    next_gen: u64,
    body: TextViewBody,
    settled: Option<Settled>,
    binary: Option<BinaryChoice>,
}

impl TextView {
    /// A binary notice body: the shell's binary page, with no document to paint.
    pub(crate) fn binary(index: usize, next_gen: u64, path: Option<PathBuf>, size: u64) -> Self {
        Self {
            index,
            next_gen,
            body: TextViewBody::Binary { path, size },
            settled: None,
            binary: None,
        }
    }

    /// A text body borrowed from the shell for one frame.
    pub(crate) fn text(
        index: usize, next_gen: u64, doc: Document, state: TabState, path: Option<PathBuf>,
        flags: TextViewFlags, paint: TextPaint,
    ) -> Self {
        Self {
            index,
            next_gen,
            body: TextViewBody::Text(Box::new(TextViewText { doc, state, path, flags, paint })),
            settled: None,
            binary: None,
        }
    }

    /// Draw the frame through the plain body sequence, or the binary notice.
    pub(crate) fn show(&mut self, ui: &mut Ui, editable: bool) {
        let index = self.index;
        let next_gen = &mut self.next_gen;
        match &mut self.body {
            TextViewBody::Binary { path, size } => {
                self.binary = Some(binary_body::binary_body(ui, path.as_deref(), *size));
            }
            TextViewBody::Text(text_view) => {
                let TextViewText { doc, state, path, flags, paint } = text_view.as_mut();
                let Data::Text(text) = doc.data_mut() else {
                    return;
                };
                let start = FrameStart {
                    text,
                    path: path.as_deref(),
                    read_only: flags.read_only,
                    wrap_on: flags.wrap_on,
                    key_mode: flags.key_mode,
                    editable,
                    overlay: flags.overlay,
                    completing: paint.completing,
                };
                let paint: ViewInputs<'_> = paint.inputs(editable);
                self.settled = Some(super::frame::show(ui, state, index, start, paint, next_gen));
            }
        }
    }

    /// Split the frame into what the shell borrowed and what the frame decided.
    pub(crate) fn into_parts(self) -> TextViewOutcome {
        let (doc, state) = match self.body {
            TextViewBody::Text(text_view) => (Some(text_view.doc), Some(text_view.state)),
            TextViewBody::Binary { .. } => (None, None),
        };
        TextViewOutcome {
            index: self.index,
            doc,
            state,
            next_gen: self.next_gen,
            settled: self.settled,
            binary: self.binary,
        }
    }
}
