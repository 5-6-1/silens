//! Whether the reader moved a companion column by hand this frame.
//!
//! Three pages place their column from what the picture looked like last frame: the tree over a
//! JSON document, the boxes over an SVG. Both had to ask the same question about the same little
//! fact — the line this module last forced the column to — and both wrote it as the same three
//! lines. This is that one copy.
//!
//! The question: the column is at `placed`, and this module last put it at `forced`. More than
//! half a point apart means the reader moved it, and a picture that carries on scrolling must
//! leave it where they put it rather than drag them back to where it wanted it.

/// Whether the column has been moved since this module last forced it somewhere.
pub(crate) fn moved_by_reader(forced: Option<f32>, placed: f32) -> bool {
    forced.is_some_and(|forced| (placed - forced).abs() > 0.5)
}

#[cfg(test)]
mod tests {
    use super::moved_by_reader;

    #[test]
    fn nothing_forced_yet_is_not_a_move() {
        assert!(!moved_by_reader(None, 120.0));
    }

    #[test]
    fn a_column_still_where_it_was_put_is_not_a_move() {
        assert!(!moved_by_reader(Some(120.0), 120.4));
    }

    #[test]
    fn a_column_more_than_half_a_point_away_was_moved_by_the_reader() {
        assert!(moved_by_reader(Some(120.0), 121.0));
        assert!(moved_by_reader(Some(120.0), 118.5));
    }
}
