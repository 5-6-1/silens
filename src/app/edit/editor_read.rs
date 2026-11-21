//! Reading a model: text, rows and offsets, none of which changes it.
//!
//! These live apart from the editing half so that file stays inside its line budget; every method
//! here goes through `snapshot()` (an `Arc` bump), never through the buffer's own fields.

use text::Point;

use super::editor_model::Editor;

impl Editor {
    /// The whole text; a copy, so for saving, not painting.
    pub(crate) fn text(&self) -> String {
        self.snapshot().text()
    }

    pub(crate) fn text_in(&self, from: usize, to: usize) -> String {
        let snapshot = self.snapshot();
        let to = to.min(snapshot.len());
        snapshot.text_for_range(from.min(to)..to).collect()
    }

    pub(crate) fn len(&self) -> usize {
        self.snapshot().len()
    }

    pub(crate) fn line_count(&self) -> usize {
        // `row_count` is the number of rows, not the index of the last one.
        (self.snapshot().row_count() as usize).max(1)
    }

    /// Characters shown for a row, capped so a 1 MB line is never copied whole.
    pub(crate) fn line_prefix(&self, row: usize, max_chars: usize) -> String {
        self.row_range(row)
            .map(|(start, end)| {
                self.snapshot().chars_for_range(start..end).take(max_chars).collect()
            })
            .unwrap_or_default()
    }

    /// The whole text of a row, without the newline.
    pub(crate) fn line_text(&self, row: usize) -> String {
        self.row_range(row)
            .map(|(start, end)| self.snapshot().chars_for_range(start..end).collect())
            .unwrap_or_default()
    }

    /// Bytes in a row, terminator included: the row's extent without reading it.
    pub(crate) fn line_bytes(&self, row: usize) -> usize {
        self.row_range(row).map(|(start, end)| end.saturating_sub(start)).unwrap_or(0)
    }

    /// Byte offset where a row starts.
    pub(crate) fn row_start(&self, row: usize) -> usize {
        self.row_range(row).map(|(start, _)| start).unwrap_or(0)
    }

    /// Row and column of a byte offset.
    pub(crate) fn line_col(&self, offset: usize) -> (usize, usize) {
        let point = self.snapshot().offset_to_point(offset.min(self.len()));
        (point.row as usize, point.column as usize)
    }

    pub(super) fn row_range(&self, row: usize) -> Option<(usize, usize)> {
        let snapshot = self.snapshot();
        if row as u32 > snapshot.row_count() {
            return None;
        }
        let start = snapshot.point_to_offset(Point::new(row as u32, 0));
        let end = snapshot.point_to_offset(Point::new(row as u32, snapshot.line_len(row as u32)));
        Some((start, end))
    }
}
