//! The editing model: caret, selection, typing, and undo.
//!
//! Two bodies: a rope (BOM stripped, line endings normalised to LF) or a [`Mapped`] file (raw
//! file bytes, offsets are file offsets). [`Doc::line_col`] derives character columns;
//! [`Editor::line_col`] returns rope byte columns, so do not mix the two.

use std::borrow::Cow;
use std::path::Path;

use super::editor_model::Editor;
use super::mapped::Mapped;

/// Where a document's text comes from: a rope to edit, a mapping to read.
pub(crate) enum Body {
    Rope(Box<Editor>),
    Mapped(std::sync::Arc<Mapped>),
}

pub(crate) struct Doc {
    encoding: &'static str,
    body: Body,
    caret: usize,
    anchor: Option<usize>,
    revision: u64,
}

impl Doc {
    pub(crate) fn new(text: String) -> Self {
        Self::wrap(Editor::from_text(text), "UTF-8")
    }

    fn wrap(editor: Editor, encoding: &'static str) -> Self {
        Self { body: Body::Rope(Box::new(editor)), encoding, caret: 0, anchor: None, revision: 0 }
    }

    pub(crate) fn from_rope(rope: text::Rope, encoding: &'static str) -> Self {
        Self::wrap(Editor::from_rope(rope, encoding), encoding)
    }

    pub(crate) fn load(path: &Path) -> std::io::Result<Self> {
        let editor = Editor::open(path)?;
        let encoding = editor.encoding();
        Ok(Self::wrap(editor, encoding))
    }

    pub(crate) fn from_mapped(mapped: std::sync::Arc<Mapped>) -> Self {
        // The mapping is the file, so the label comes from its first bytes; the body stays a
        // mapping even when those bytes are not UTF-8 (the viewer decodes per row).
        let head = crate::encoding::decode(&mapped.slice(0, 8 * 1024));
        Self {
            body: Body::Mapped(mapped),
            encoding: head.label,
            caret: 0,
            anchor: None,
            revision: 0,
        }
    }

    /// Counts text edits; layouts key their cached cells on this.
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
    fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn mapped_arc(&self) -> Option<std::sync::Arc<Mapped>> {
        match &self.body {
            Body::Rope(_) => None,
            Body::Mapped(mapped) => Some(mapped.clone()),
        }
    }

    /// How far the index scan got; `None` for a rope or a finished scan.
    pub(crate) fn mapped_progress(&self) -> Option<u8> {
        match &self.body {
            Body::Rope(_) => None,
            Body::Mapped(mapped) => mapped.progress(),
        }
    }

    /// The whole buffer. A copy: for saving, never for painting.
    pub(crate) fn text(&self) -> Cow<'_, str> {
        match &self.body {
            Body::Rope(editor) => Cow::Owned(editor.text()),
            Body::Mapped(mapped) => {
                Cow::Owned(String::from_utf8_lossy(&mapped.slice(0, mapped.len())).into_owned())
            }
        }
    }

    pub(crate) fn spawn_hash(&self) -> super::job::Job<u64> {
        match &self.body {
            Body::Rope(editor) => editor.spawn_hash(),
            Body::Mapped(_) => super::job::Job::ready("hash", self.hash()),
        }
    }

    pub(crate) fn hash(&self) -> u64 {
        match &self.body {
            Body::Rope(editor) => editor.hash(),
            Body::Mapped(_) => crate::text_hash(&self.text()),
        }
    }

    /// How this document was decoded ("UTF-8", "GBK", …).
    pub(crate) fn encoding(&self) -> &'static str {
        self.encoding
    }

    pub(crate) fn len(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.len(),
            Body::Mapped(mapped) => mapped.len() as usize,
        }
    }

    pub(crate) fn caret(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.caret(),
            Body::Mapped(_) => self.caret,
        }
    }

    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        match &self.body {
            Body::Rope(editor) => editor.selection(),
            Body::Mapped(_) => {
                self.anchor.map(|anchor| (anchor.min(self.caret), anchor.max(self.caret)))
            }
        }
    }

    pub(crate) fn selected_text(&self) -> Option<String> {
        let (from, to) = self.selection()?;
        Some(self.slice(from, to))
    }

    /// Open or close the undo group an insert session fills.
    pub(crate) fn session(&mut self, open: bool) {
        if let Body::Rope(editor) = &mut self.body {
            editor.session(open);
        }
    }

    pub(crate) fn move_caret(&mut self, to: usize, select: bool) {
        match &mut self.body {
            Body::Rope(editor) => editor.move_caret(to, select),
            Body::Mapped(_) => {
                let to = to.min(self.len());
                self.anchor = if select { Some(self.anchor.unwrap_or(self.caret)) } else { None };
                self.caret = to;
            }
        }
    }

    /// Move the caret for an edit that is placing it itself (auto-pairing, a grouped replace),
    /// without ending the automatic undo run that edit belongs to.
    pub(crate) fn step_caret(&mut self, to: usize, select: bool) {
        match &mut self.body {
            Body::Rope(editor) => editor.step_caret(to, select),
            Body::Mapped(_) => self.move_caret(to, select),
        }
    }

    /// End an automatic typing or deleting run; an explicit command session stays open.
    pub(crate) fn break_typing(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.break_typing();
        }
    }

    pub(crate) fn select_all(&mut self) {
        match &mut self.body {
            Body::Rope(editor) => editor.select_all(),
            Body::Mapped(_) => {
                self.anchor = Some(0);
                self.caret = self.len();
            }
        }
    }

    pub(crate) fn line_count(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.line_count(),
            Body::Mapped(mapped) => mapped.line_count(),
        }
    }

    /// The byte offset where the last row starts.
    pub(crate) fn offset_of_last_row(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.offset_at_column(editor.line_count().saturating_sub(1), 0),
            Body::Mapped(mapped) => {
                mapped.line_start(mapped.line_count().saturating_sub(1)) as usize
            }
        }
    }

    pub(crate) fn prev_char(&self, offset: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.prev_char(offset),
            Body::Mapped(_) => super::doc_mapped::prev_char(self, offset),
        }
    }

    pub(crate) fn next_char(&self, offset: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.next_char(offset),
            Body::Mapped(_) => super::doc_mapped::next_char(self, offset),
        }
    }

    /// Replace a byte range with `text`.
    pub(crate) fn replace_range(&mut self, from: usize, to: usize, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.replace_range_alone(from, to, text);
            self.touch();
        }
    }

    /// Replace a byte range as part of the automatic undo run `kind` names.
    pub(crate) fn replace_range_run(
        &mut self, from: usize, to: usize, text: &str, kind: super::editor_model::RunKind,
    ) {
        if let Body::Rope(editor) = &mut self.body {
            editor.replace_range_run(from, to, text, kind);
            self.touch();
        }
    }

    /// Row and character column of a byte offset: the painter works in characters.
    pub(crate) fn line_col(&self, index: usize) -> (usize, usize) {
        match &self.body {
            Body::Rope(editor) => {
                let (row, _) = editor.line_col(index);
                (row, editor.char_column(row, index))
            }
            Body::Mapped(mapped) => super::doc_mapped::line_col(mapped, index),
        }
    }

    /// Byte offset of a row and character column: the only place a click becomes an offset.
    pub(crate) fn index_of(&self, line: usize, column: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => {
                if line >= editor.line_count() {
                    return self.offset_of_last_row();
                }
                editor.offset_at_column(line, column)
            }
            Body::Mapped(mapped) => {
                if line >= mapped.line_count() {
                    return self.offset_of_last_row();
                }
                super::doc_mapped::index_of(mapped, line, column)
            }
        }
    }

    /// A range's text: a stepping search reads one window at a time.
    pub(crate) fn bytes_in(&self, from: usize, to: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.text_in(from, to),
            Body::Mapped(mapped) => {
                String::from_utf8_lossy(mapped.slice(from as u64, to as u64).as_slice())
                    .into_owned()
            }
        }
    }

    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.slice(from, to),
            Body::Mapped(mapped) => {
                String::from_utf8_lossy(&mapped.slice(from as u64, to as u64)).into_owned()
            }
        }
    }

    /// Whether the document changed since the last call.
    pub(crate) fn take_changed(&mut self) -> bool {
        match &mut self.body {
            Body::Rope(editor) => editor.take_changed(),
            Body::Mapped(_) => false,
        }
    }

    /// The IME composition range, in bytes.
    pub(crate) fn composition(&self) -> Option<(usize, usize)> {
        match &self.body {
            Body::Rope(editor) => editor.composition(),
            Body::Mapped(_) => None,
        }
    }

    pub(crate) fn ime_preedit(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.ime_preedit(text);
        }
        self.touch();
    }

    pub(crate) fn ime_commit(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.ime_commit(text);
        }
        self.touch();
    }

    pub(crate) fn ime_cancel(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.ime_cancel();
        }
        self.touch();
    }

    pub(crate) fn ime_owns_text(&self) -> bool {
        match &self.body {
            Body::Rope(editor) => editor.ime_owns_text(),
            Body::Mapped(_) => false,
        }
    }

    pub(crate) fn end_input_frame(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.end_input_frame();
        }
        self.touch();
    }
}
#[path = "doc_edit.rs"]
mod doc_edit;
#[path = "doc_find.rs"]
mod doc_find;
#[cfg(test)]
#[path = "doc_invariants.rs"]
mod doc_invariants;

#[cfg(test)]
#[path = "doc_tests.rs"]
mod doc_tests;

#[cfg(test)]
#[path = "doc_ime_tests.rs"]
mod ime_tests;
