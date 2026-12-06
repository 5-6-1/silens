//! Where the source column sits for the record at the top of the table.
//!
//! A table row is 22 points tall and a line of the source column is 18, so the two surfaces
//! cannot be scrolled in step. What they can share is the record: the one at the top edge of
//! the table is the line the column is placed at, and its bytes are the band that says so.
//!
//! `egui_extras` already counts that record for us — the first row it hands to the body is the
//! one under the top edge, with whole rows hidden above it skipped — so the note the table
//! leaves is simply that row's number.
//!
//! The column is drawn before the table, so the answer is one frame old: the table notes where
//! it was drawn, and the next frame spends that note.

use super::View;
use just_open::types::document::Data;

/// The bytes the table is built from, with the endings the buffer itself would have written.
///
/// The buffer is the truth when there is one: cells are written back into it, and a table drawn
/// from the file on disk would hide the reader's own edit. `None` says this document has no text
/// to show at all.
pub(super) fn text_of(view: &View<'_>) -> Option<String> {
    let text = match view.source {
        Some(source) => source.to_owned(),
        None => match view.doc.data() {
            Data::Text(text) => text.text.clone(),
            _ => return None,
        },
    };
    // A cell's bytes are written back through a span, and the buffer they land in rewrote `\r\n`
    // as `\n` on the way in. Scanning the raw bytes would put every span after the first line two
    // bytes too far, so the text is rewritten the same way the buffer was.
    Some(crate::encoding::normalise_endings(text))
}

/// One table row's height, in points. Fixed, so a record can be placed from a row number.
pub(crate) const ROW_HEIGHT: f32 = 22.0;

/// The record at the top edge of the table: where its bytes are, and which line it begins on.
pub(super) struct Followed {
    /// The record's own bytes, so the column can band the line the reader is looking at.
    pub(super) marks: Vec<(usize, usize)>,
    /// The line the record begins on, counted from zero.
    pub(super) line: usize,
}

/// Read the note the table left: the number of the first row it drew.
///
/// That row is the record at the top edge, counted from zero and counting the header as no
/// record, which is the same count [`crate::configure::csv_cells::field_span`] takes when a
/// cell is written back. `None` when there is no such record, or nothing was drawn yet.
pub(super) fn followed(note: Option<usize>, text: &str, delimiter: u8) -> Option<Followed> {
    let record = note? + 1;
    let span = crate::configure::csv_cells::field_span(text, record, 0, delimiter)?;
    let start = span.start;
    // Past the last line there is no record: `field_span` clamps to the end rather than failing.
    if start >= text.len() {
        return None;
    }
    let end =
        text.get(start..).and_then(|rest| rest.find('\n')).map_or(text.len(), |at| start + at);
    // A quoted cell may hold a line break, so the record's number is not its line: count the
    // lines the buffer actually spent before it.
    let line = text.get(..start).map_or(0, |head| head.matches('\n').count());
    Some(Followed { marks: vec![(start, end)], line })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of `count` records, one column, plus its header.
    fn table(count: usize) -> String {
        let mut text = String::from("name\n");
        for index in 0..count {
            text.push_str(&format!("item{index}\n"));
        }
        text
    }

    #[test]
    fn the_record_at_the_top_edge_is_where_the_column_goes() {
        let text = table(10);
        let read = followed(Some(0), &text, b',').expect("a record");
        // "name\n" is 5 bytes, so the first record starts at 5 and ends at its newline.
        assert_eq!(read.marks, vec![(5, 10)]);
        assert_eq!(read.line, 1);
    }

    #[test]
    fn the_row_the_table_drew_is_the_record_to_follow() {
        let text = table(10);
        // egui_extras hands the body its first visible row, hidden rows already skipped.
        let read = followed(Some(3), &text, b',').expect("a record");
        assert_eq!(read.line, 4);
        assert_eq!(&text[read.marks[0].0..read.marks[0].1], "item3");
    }

    #[test]
    fn a_table_with_no_records_says_nothing() {
        let text = String::from("name\n");
        assert!(followed(Some(0), &text, b',').is_none());
    }

    #[test]
    fn a_table_that_has_not_been_drawn_says_nothing() {
        assert!(followed(None, &table(3), b',').is_none());
    }

    #[test]
    fn the_band_is_the_whole_record_and_only_it() {
        let text = String::from("name,count\napple,3\npear,5\n");
        let read = followed(Some(1), &text, b',').expect("a record");
        assert_eq!(&text[read.marks[0].0..read.marks[0].1], "pear,5");
    }

    #[test]
    fn a_record_with_a_line_break_in_it_counts_the_lines_it_spans() {
        // A quoted cell may hold a newline, so the second record does not start on line two.
        let text = String::from("name\n\"two\nlines\"\nplain\n");
        let read = followed(Some(1), &text, b',').expect("a record");
        assert_eq!(read.line, 3);
        assert_eq!(&text[read.marks[0].0..read.marks[0].1], "plain");
    }

    #[test]
    fn a_file_with_windows_endings_is_measured_after_they_are_rewritten() {
        // The column draws a `Doc`, and a `Doc` rewrites `\r\n` as `\n` on the way in. A table
        // measured over the raw bytes would point at a byte that is two places off in the column
        // for every line above it, so the text is rewritten first — and only then measured.
        let raw = String::from("name,count\r\napple,3\r\npear,5\r\n");
        let read = followed(Some(1), &crate::encoding::normalise_endings(raw.clone()), b',')
            .expect("a record");
        assert_eq!(read.line, 2, "the record is on the third line of the buffer");
        let rewritten = crate::encoding::normalise_endings(raw);
        assert_eq!(&rewritten[read.marks[0].0..read.marks[0].1], "pear,5");
    }
}
