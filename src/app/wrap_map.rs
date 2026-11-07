//! The wrap map: which visual line belongs to which part of which row.

//!
//! With wrap off, visual line `i` is row `i`. With it on, a row can occupy several visual lines,
//! and everything that used to index rows — the scroll range, the visible range, the caret, a
//! click — has to index visual lines instead. That mapping lives here, in one place, so the
//! painter and the hit-test cannot disagree about where a character is on screen.
//!
//! The map is built once per (document version, width, font size) and then only read: building
//! it costs one pass over the rows, which is why wrap is offered for documents below a size cap.

use super::doc::Doc;
use super::wrap;

/// Longest row the wrap map reads.
///
/// The painter must fetch exactly the same amount: if it fetched less, the visual lines
/// beyond its cut were painted empty, which is the blank tail a wrapped long row showed.
pub(crate) const LINE_CAP: usize = 20_000;

/// Visual lines, grouped by the row they belong to.
pub(crate) struct WrapMap {
    /// `starts[row]` is the index of that row's first visual line; `starts` has one extra
    /// entry at the end, holding the total number of visual lines.
    starts: Vec<usize>,
    /// Width available for text, in points.
    usable: f32,
    /// Font size the chunks were computed for.
    font_size: f32,
    /// Document version the map describes.
    generation: u64,
}

impl WrapMap {
    /// Build the map for a whole document.
    pub(crate) fn build(doc: &Doc, usable: f32, font_size: f32, generation: u64) -> Self {
        let rows = doc.line_count();
        let mut starts = Vec::with_capacity(rows + 1);
        let mut total = 0usize;
        for row in 0..rows {
            starts.push(total);
            // The whole row is needed to count its visual lines; a huge single line is capped
            // so one 4 MB line cannot stall the build.
            let text = doc.line_prefix(row, LINE_CAP);
            total += wrap::visual_lines(&text, usable, font_size);
        }
        starts.push(total);
        Self { starts, usable, font_size, generation }
    }

    /// Whether the map still describes this document at this width and size.
    pub(crate) fn matches(&self, usable: f32, font_size: f32, generation: u64) -> bool {
        self.generation == generation
            && (self.usable - usable).abs() < 0.5
            && (self.font_size - font_size).abs() < 0.01
    }

    /// Width the chunks were computed for.
    pub(crate) fn usable(&self) -> f32 {
        self.usable
    }

    /// Visual lines in the document.
    pub(crate) fn total(&self) -> usize {
        self.starts.last().copied().unwrap_or(0)
    }

    /// The row a visual line belongs to, and which of that row's visual lines it is.
    pub(crate) fn resolve(&self, visual: usize) -> (usize, usize) {
        let visual = visual.min(self.total().saturating_sub(1));
        // The row is the last one whose first visual line is <= `visual`.
        let row = match self.starts.binary_search(&visual) {
            Ok(found) => found.min(self.starts.len().saturating_sub(2)),
            Err(insert) => insert.saturating_sub(1),
        };
        let first = self.starts.get(row).copied().unwrap_or(0);
        (row, visual.saturating_sub(first))
    }

    /// The first visual line of a row.
    pub(crate) fn first_visual(&self, row: usize) -> usize {
        self.starts.get(row).copied().unwrap_or_else(|| self.total())
    }

    /// The visual line that holds `column` of `row`.
    pub(crate) fn visual_of(&self, row: usize, column: usize, line: &str) -> usize {
        let first = self.first_visual(row);
        let chunks = wrap::chunk_starts(line, self.usable, self.font_size);
        let chunk = chunks.iter().rposition(|start| *start <= column).unwrap_or(0);
        first + chunk
    }
    /// The chunk a column falls in, and the character index that chunk starts at.
    pub(crate) fn chunk_of(&self, column: usize, line: &str) -> (usize, usize) {
        let chunks = wrap::chunk_starts(line, self.usable, self.font_size);
        let chunk = chunks.iter().rposition(|start| *start <= column).unwrap_or(0);
        (chunk, chunks.get(chunk).copied().unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(rows: &[&str]) -> WrapMap {
        // 10 ASCII characters per visual line.
        let (usable, font_size) = (78.0, 13.0);
        let mut starts = Vec::new();
        let mut total = 0;
        for row in rows {
            starts.push(total);
            total += wrap::visual_lines(row, usable, font_size);
        }
        starts.push(total);
        WrapMap { starts, usable, font_size, generation: 0 }
    }

    #[test]
    fn without_wrapped_rows_every_visual_line_is_a_row() {
        let map = map(&["one", "two", "three"]);
        assert_eq!(map.total(), 3);
        assert_eq!(map.resolve(0), (0, 0));
        assert_eq!(map.resolve(2), (2, 0));
    }

    #[test]
    fn a_wrapped_row_owns_several_visual_lines() {
        let long = "a".repeat(25);
        let map = map(&["one", &long, "three"]);
        // "one" is 1, the long row is 3, "three" is 1.
        assert_eq!(map.total(), 5);
        assert_eq!(map.resolve(1), (1, 0));
        assert_eq!(map.resolve(2), (1, 1));
        assert_eq!(map.resolve(3), (1, 2));
        assert_eq!(map.resolve(4), (2, 0));
    }

    #[test]
    fn a_column_maps_to_the_visual_line_that_holds_it() {
        let long = "a".repeat(25);
        let map = map(&[&long]);
        assert_eq!(map.visual_of(0, 0, &long), 0);
        assert_eq!(map.visual_of(0, 9, &long), 0);
        assert_eq!(map.visual_of(0, 10, &long), 1);
        assert_eq!(map.visual_of(0, 20, &long), 2);
        assert_eq!(map.visual_of(0, 24, &long), 2);
    }

    #[test]
    fn the_map_reports_whether_it_still_matches() {
        let map = map(&["one"]);
        assert!(map.matches(78.0, 13.0, 0));
        assert!(!map.matches(78.0, 13.0, 1), "a new document version");
        assert!(!map.matches(100.0, 13.0, 0), "a new width");
        assert!(!map.matches(78.0, 14.0, 0), "a new font size");
    }
}
