//! Counting lines in a string the way a scan of raw bytes needs it.
//!
//! Two scanners — the SVG one and the JSON one — each landed a byte offset in the file and had
//! to turn it into a line number. Both wrote the same three lines; this is that one copy.

/// The line `offset` falls on, counted from the top.
pub(crate) fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.get(..end).map_or(0, |head| head.matches('\n').count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_line_needs_no_newline_before_it() {
        assert_eq!(line_of("one\ntwo\nthree", 0), 0);
    }

    #[test]
    fn every_newline_before_the_offset_adds_a_line() {
        assert_eq!(line_of("one\ntwo\nthree", 4), 1);
        assert_eq!(line_of("one\ntwo\nthree", 8), 2);
    }

    #[test]
    fn a_newline_at_the_offset_itself_counts_for_the_line_it_ends() {
        assert_eq!(line_of("one\ntwo", 3), 0);
    }

    #[test]
    fn an_offset_past_the_end_reads_to_the_end() {
        assert_eq!(line_of("one\ntwo", 9_999), 1);
    }
}
