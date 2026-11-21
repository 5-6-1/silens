use super::{distance, target};
use crate::app::doc::Doc;

fn view(text: &str, caret: usize) -> Doc {
    let mut doc = Doc::new(text.to_owned());
    doc.move_caret(caret, false);
    doc
}

#[test]
fn a_page_is_the_rows_the_view_shows_and_a_half_page_is_half_of_them() {
    assert_eq!(distance(18, false), 18);
    assert_eq!(distance(18, true), 9);
    // A view shorter than the two rows a half page would need still moves one row.
    assert_eq!(distance(1, true), 1);
    assert_eq!(distance(0, false), 1);
}

#[test]
fn a_page_keeps_the_column_and_stops_at_the_last_line() {
    let text = "aaa\nbbb\nccc\nddd\n";
    let mut doc = view(text, 1);
    doc.move_caret(target(&doc, 2, true), false);
    assert_eq!(doc.caret(), 9, "row 3, column 1");
    doc.move_caret(target(&doc, 9, true), false);
    // A trailing newline opens one empty row, and hx pages onto it like any other row.
    assert_eq!(doc.line_col(doc.caret()).0, 4, "no line past the document");
}

#[test]
fn a_half_page_up_stops_at_the_first_line() {
    let mut doc = view("aa\nbb\ncc\n", 7);
    doc.move_caret(target(&doc, 9, false), false);
    assert_eq!(doc.line_col(doc.caret()), (0, 1));
}

#[test]
fn the_target_never_leaves_the_document() {
    let doc = view("one\ntwo\n", 0);
    assert_eq!(target(&doc, 99, false), 0);
}
