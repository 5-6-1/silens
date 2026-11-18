//! The editor: a [`text::Buffer`] plus a caret and a selection.
//!
//! The hard part of a text editor is the model — rope, anchors, transactions, undo. That part
//! is Zed's (vendored under `vendor/zed`); this file remembers the caret and turns a keystroke
//! into one transaction.
//!
//! Offsets here are **byte** offsets, because that is what `text::Buffer` speaks. Line and
//! column are derived from them through the rope, which costs O(log n) instead of a scan.

use std::path::Path;

use text::{Buffer, BufferId, BufferSnapshot, ReplicaId};

/// One editable document.
pub(crate) struct Editor {
    encoding: &'static str,
    buffer: Buffer,
    caret: usize,
    anchor: Option<usize>,
    composition: Option<(usize, usize)>,
    ime_commit: bool,
    changed: bool,
    /// Whether an insert session's undo group is open (`i` … Escape).
    session_open: bool,
}

impl Editor {
    #[cfg(test)]
    pub(crate) fn new() -> Self {
        Self::from_text(String::new())
    }

    pub(crate) fn from_text(text: String) -> Self {
        let text = crate::encoding::normalise_endings(text);
        let buffer = Buffer::new(ReplicaId::LOCAL, BufferId::new(1).expect("buffer id"), text);
        Self::from_buffer(buffer, "UTF-8")
    }

    /// A model from a rope that is already built.
    ///
    /// The big-file path appends chunk by chunk as it reads, so the text never exists as one
    /// `String` — which on a gigabyte file meant three copies at once and 1552 ms spent copying
    /// into the rope. The rope it hands over is already normalised (LF only), which is what
    /// `from_text` would have produced anyway; only the file's stated ending differs.
    pub(crate) fn from_rope(rope: text::Rope, encoding: &'static str) -> Self {
        let buffer = Buffer::new_normalized(
            ReplicaId::LOCAL,
            BufferId::new(1).expect("buffer id"),
            text::LineEnding::Unix,
            rope,
        );
        Self::from_buffer(buffer, encoding)
    }

    fn from_buffer(buffer: Buffer, encoding: &'static str) -> Self {
        Self {
            encoding,
            buffer,
            caret: 0,
            anchor: None,
            composition: None,
            ime_commit: false,
            changed: false,
            session_open: false,
        }
    }

    /// A document read from disk.
    pub(crate) fn open(path: &Path) -> std::io::Result<Self> {
        let bytes = std::fs::read(path)?;
        // One detector for both sides: this path used to lossy-decode and show replacement chars.
        let decoded = crate::encoding::decode(&bytes);
        let mut editor = Self::from_text(decoded.text);
        editor.encoding = decoded.label;
        Ok(editor)
    }

    /// The whole text; a copy, so for saving, not painting.
    /// A cheap clone of the buffer: an Arc bump, safe to hand to a worker.
    pub(crate) fn snapshot(&self) -> BufferSnapshot {
        self.buffer.snapshot().clone()
    }

    /// Bytes in the document.
    pub(crate) fn encoding(&self) -> &'static str {
        self.encoding
    }

    pub(crate) fn caret(&self) -> usize {
        self.caret
    }

    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        (anchor != self.caret).then(|| (anchor.min(self.caret), anchor.max(self.caret)))
    }

    /// Move the caret, optionally extending the selection.
    pub(crate) fn move_caret(&mut self, offset: usize, extend: bool) {
        let offset = offset.min(self.len());
        if extend {
            self.anchor.get_or_insert(self.caret);
        } else {
            self.anchor = None;
        }
        self.composition = None;
        self.caret = offset;
    }

    /// Insert text at the caret, replacing the selection.
    pub(crate) fn insert(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let (start, end) = self.range();
        self.apply((start, end), text);
        self.caret = start + text.len();
        self.anchor = None;
    }

    pub(crate) fn backspace(&mut self) {
        let (start, end) = match self.selection() {
            Some(range) => range,
            None => {
                if self.caret == 0 {
                    return;
                }
                let rope = self.buffer.snapshot().as_rope().clone();
                (rope.floor_char_boundary(self.caret - 1), self.caret)
            }
        };
        self.apply((start, end), "");
        self.caret = start;
        self.anchor = None;
    }

    pub(crate) fn delete_forward(&mut self) {
        let (start, end) = match self.selection() {
            Some(range) => range,
            None => {
                let len = self.len();
                if self.caret >= len {
                    return;
                }
                let rope = self.buffer.snapshot().as_rope().clone();
                (self.caret, rope.ceil_char_boundary(self.caret + 1))
            }
        };
        self.apply((start, end), "");
        self.caret = start;
        self.anchor = None;
    }

    pub(crate) fn select_all(&mut self) {
        self.anchor = Some(0);
        self.caret = self.len();
    }

    /// One step back or forward; the caret goes to what the step changed, as hx's does.
    pub(crate) fn undo(&mut self) -> bool {
        let Some((id, _)) = self.buffer.undo() else {
            return false;
        };
        self.changed = true;
        self.follow_change(id, false);
        true
    }

    pub(crate) fn redo(&mut self) -> bool {
        let Some((id, _)) = self.buffer.redo() else {
            return false;
        };
        self.changed = true;
        self.follow_change(id, true);
        true
    }

    /// Put the caret on the change `id` made.
    fn follow_change(&mut self, id: text::TransactionId, forward: bool) {
        let mut ranges: Vec<std::ops::Range<usize>> =
            self.buffer.edited_ranges_for_transaction_id::<usize>(id).collect();
        ranges.sort_by_key(|range| range.start);
        let at =
            if forward { ranges.last().map(|r| r.end) } else { ranges.first().map(|r| r.start) };
        if let Some(at) = at {
            self.caret = at.min(self.len());
            self.anchor = None;
        }
    }

    /// Open or close the undo group an insert session fills: `i` … Escape is one step.
    pub(crate) fn session(&mut self, open: bool) {
        if open == self.session_open {
            return;
        }
        if open {
            self.buffer.start_transaction();
        } else {
            self.buffer.end_transaction();
        }
        self.session_open = open;
    }

    pub(crate) fn composition(&self) -> Option<(usize, usize)> {
        self.composition
    }

    /// Show `text` as the composition: it replaces the previous composition text.
    pub(crate) fn ime_preedit(&mut self, text: &str) {
        let at = match self.composition {
            Some((from, to)) => {
                self.apply((from, to), text);
                from
            }
            None => {
                let at = self.caret;
                self.apply((at, at), text);
                at
            }
        };
        let end = at + text.len();
        self.composition = (!text.is_empty()).then_some((at, end));
        self.caret = end;
    }

    /// End a composition with `text`.
    pub(crate) fn ime_commit(&mut self, text: &str) {
        self.ime_preedit(text);
        self.composition = None;
        self.ime_commit = true;
    }

    /// Abandon a composition: the text the IME put there is removed.
    pub(crate) fn ime_cancel(&mut self) {
        if let Some((from, to)) = self.composition.take() {
            self.apply((from, to), "");
            self.caret = from;
        }
    }

    /// Whether this frame's text came from the IME, so a duplicate text event is dropped.
    pub(crate) fn ime_owns_text(&self) -> bool {
        self.ime_commit || self.composition.is_some()
    }

    /// Reset the per-frame input provenance.
    pub(crate) fn end_input_frame(&mut self) {
        self.ime_commit = false;
    }

    /// Whether the document was edited since the last call.
    pub(crate) fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        let len = self.len();
        let from = from.min(len);
        let to = to.min(len).max(from);
        self.buffer.snapshot().chars_for_range(from..to).collect()
    }

    /// The byte offset of the character before `offset`.
    pub(crate) fn prev_char(&self, offset: usize) -> usize {
        let rope = self.buffer.snapshot().as_rope().clone();
        rope.floor_char_boundary(offset.saturating_sub(1))
    }

    /// The byte offset just past the character at `offset`.
    pub(crate) fn next_char(&self, offset: usize) -> usize {
        let rope = self.buffer.snapshot().as_rope().clone();
        rope.ceil_char_boundary((offset + 1).min(self.len())).min(self.len())
    }

    /// Characters between the start of `row` and a byte offset inside it.
    pub(crate) fn char_column(&self, row: usize, offset: usize) -> usize {
        self.row_range(row)
            .map(|(start, _)| {
                let bytes = offset.max(start).min(self.len());
                self.buffer.snapshot().chars_for_range(start..bytes).count()
            })
            .unwrap_or(0)
    }

    /// The byte offset of a character column in a row.
    pub(crate) fn offset_at_column(&self, row: usize, char_column: usize) -> usize {
        let last = self.line_count().saturating_sub(1);
        let Some((start, end)) = self.row_range(row.min(last)) else {
            return self.len();
        };
        self.buffer
            .snapshot()
            .chars_for_range(start..end)
            .take(char_column)
            .map(|character| character.len_utf8())
            .sum::<usize>()
            + start
    }

    /// Every match of `needle`, as byte ranges, reading at most `budget` bytes.
    ///
    /// `budget` is what keeps typing in the search box cheap: the caller passes a few MB while
    /// the query is being typed and `usize::MAX` when the reader presses Enter.
    pub(crate) fn find_within(
        &self, needle: &str, case: bool, budget: usize,
    ) -> Vec<(usize, usize)> {
        if needle.is_empty() {
            return Vec::new();
        }
        let limit = self.len().min(budget);
        let haystack = self.slice(0, limit);
        // `to_ascii_lowercase` keeps byte lengths, so every match still indexes the real buffer.
        let (haystack, needle) = if case {
            (haystack, needle.to_owned())
        } else {
            (haystack.to_ascii_lowercase(), needle.to_ascii_lowercase())
        };
        let mut hits = Vec::new();
        let mut at = 0;
        while let Some(found) = haystack[at..].find(&needle) {
            let start = at + found;
            hits.push((start, start + needle.len()));
            if hits.len() >= 20_000 {
                break;
            }
            at = start + needle.len().max(1);
        }
        hits
    }

    /// The byte range of a row, without its newline.
    /// The byte range an edit would replace.
    fn range(&self) -> (usize, usize) {
        self.selection().unwrap_or((self.caret, self.caret))
    }

    /// Apply one edit as a single transaction.
    fn apply(&mut self, range: (usize, usize), text: &str) {
        let len = self.len();
        let start = range.0.min(len);
        let end = range.1.min(len).max(start);
        self.buffer.edit([(start..end, text.to_owned())]);
        self.changed = true;
        self.anchor = None;
    }
}

#[cfg(test)]
#[path = "editor_model_tests.rs"]
mod editor_model_tests;
