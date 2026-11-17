//! Scrolling the caret into view.
//!
//! The reader scrolls with the wheel and the caret is expected to stay where it is; a jump,
//! a search hit or a fresh document is expected to bring the caret in. Those two pull in
//! opposite directions, so the rule lives here in one place rather than being spread over the
//! frame: follow when the caret moved, and also when a re-layout has pinned the page and the
//! caret is off screen — a jump made in the same breath used to be put back to the old row
//! every frame while the wrap index was still being walked.

/// What the frame is asking for.
pub(crate) struct Wanted {
    /// The caret moved this frame.
    pub(crate) follow: bool,
    /// A re-layout is pinning the row that was on top.
    pub(crate) holding: bool,
    /// Pixels the wheel or the keyboard asked to scroll this frame.
    pub(crate) scroll: f32,
    pub(crate) viewport_h: f32,
    pub(crate) row_h: f32,
    pub(crate) max_offset: f32,
}

/// The scroll offset that shows `caret`, or `offset` when the caret should be left alone.
pub(crate) fn scroll_to_caret(
    offset: f32, wanted: Wanted, doc: &super::doc::Doc, mapping: super::mapping::Mapping<'_>,
    caret: usize,
) -> f32 {
    let offset = (offset + wanted.scroll).clamp(0.0, wanted.max_offset);
    let (row, column) = doc.line_col(caret);
    // With wrap on, a row can sit several lines down from where its number suggests.
    let visual = mapping
        .visual_of_doc(doc, super::coords::Row::of(row), super::coords::Column::of(column))
        .get() as f32;
    let top = visual * wanted.row_h;
    let bottom = top + wanted.row_h;
    let outside = top < offset || bottom > offset + wanted.viewport_h;
    if !outside {
        return offset;
    }
    if !(wanted.follow || wanted.holding) {
        // The reader scrolled away with the wheel; the caret keeps its seat.
        return offset;
    }
    // Scroll by the least that brings the caret back inside, with one row of margin: hx's
    // `ensure_cursor_in_view` does the same, and recentring instead made one `j` past the
    // bottom edge look like a page turn.
    if top < offset {
        return (top - wanted.row_h).clamp(0.0, wanted.max_offset);
    }
    (bottom + wanted.row_h - wanted.viewport_h).clamp(0.0, wanted.max_offset)
}

#[cfg(test)]
#[path = "viewer_follow_tests.rs"]
mod tests;
