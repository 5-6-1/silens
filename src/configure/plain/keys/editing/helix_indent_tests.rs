//! The `>` / `<` cases from hx's `indent` / `unindent` and from its own measurements.
//!
//! hx reads these off `get_lines` + a per-line change, so the cases are: which lines a selection
//! covers, that a blank line is skipped, that a count repeats the level, and that dedenting takes
//! the widest leading blank run that fits one level.
use crate::app::doc::Doc;
use crate::app::helix::Range;
use crate::app::helix_indent::shift_lines;

fn shifted(
    text: &str, at: usize, unit: &str, dedent: bool, count: usize,
) -> (String, Option<usize>) {
    let mut doc = Doc::new(text.to_owned());
    let landed = shift_lines(&mut doc, Range::point(at), unit, dedent, count);
    (doc.slice(0, doc.len()), landed.map(|range| range.head))
}

/// One line, one level: hx inserts the reader's level at the line start and the cursor moves with
/// the line.
#[test]
fn a_line_takes_one_level_and_the_cursor_moves_with_it() {
    assert_eq!(shifted("a\nb\n", 0, "\t", false, 1), ("\ta\nb\n".to_owned(), Some(1)));
    assert_eq!(shifted("a\nb\n", 0, "    ", false, 1), ("    a\nb\n".to_owned(), Some(4)));
}

/// `2>` repeats the level, and the count comes from hx's `cx.count()`.
#[test]
fn a_count_repeats_the_level() {
    assert_eq!(shifted("a\n", 0, "\t", false, 2), ("\t\ta\n".to_owned(), Some(2)));
}

/// A selection covers the line of its start through the line of its end: `v j >` indents both, and
/// a blank line in between is skipped instead of collecting an indent it would have to carry.
#[test]
fn a_selection_shifts_every_line_it_covers_and_skips_blank_ones() {
    let mut doc = Doc::new("a\nb\nc\n".to_owned());
    // hx's `line_range` reads the line of the character before `to`, so a range ending on the
    // break of line two covers lines one and two.
    let landed = shift_lines(&mut doc, Range::new(0, 3), "\t", false, 1).expect("two lines move");
    assert_eq!(doc.slice(0, doc.len()), "\ta\n\tb\nc\n");
    // The selection survives the shift: hx maps the ranges through the same transaction, so a
    // second `>` indents the same two lines instead of collapsing to the caret.
    assert_eq!((landed.from(), landed.to()), (1, 5), "the selection moves with its lines");

    let mut doc = Doc::new("a\n\nb\n".to_owned());
    shift_lines(&mut doc, Range::new(0, 3), "\t", false, 1).expect("the first line moves");
    assert_eq!(doc.slice(0, doc.len()), "\ta\n\nb\n", "the blank line stays blank");
}

/// hx's unindent walks the leading blanks, counting a space one column and a tab to the next stop,
/// and stops once it has one level's worth: two spaces go when the tab width is four.
#[test]
fn dedent_takes_the_widest_blank_run_that_fits_one_level() {
    assert_eq!(shifted("  a\n", 0, "\t", true, 1), ("a\n".to_owned(), Some(0)));
    assert_eq!(shifted("    a\n", 0, "\t", true, 1), ("a\n".to_owned(), Some(0)));
    assert_eq!(shifted(" a\n", 0, "    ", true, 1), ("a\n".to_owned(), Some(0)));
    assert_eq!(shifted("\ta\n", 0, "\t", true, 1), ("a\n".to_owned(), Some(0)));
    // A line with no leading blank is left alone, and nothing moves.
    assert_eq!(shifted("a\n", 0, "\t", true, 1), ("a\n".to_owned(), None));
}
