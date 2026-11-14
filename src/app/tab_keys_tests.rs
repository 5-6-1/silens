//! Tab, Shift+Tab and the indentation of a selection — the parts a frame cannot show.
//!
//! The bug these pin down was a whole-line replacement: Tab put the line back with one step in
//! front of it, so the caret landed at the end of the line ("光标自动跳转至行末") and Shift+Tab
//! could only ever work on the line it had just rewritten.

use crate::app::doc::Doc;
use crate::app::tab_keys::indent_rows;

fn doc_of(text: &str, caret: usize) -> Doc {
    let mut doc = Doc::new(text.to_owned());
    doc.move_caret(caret, false);
    doc
}

#[test]
fn a_selection_of_two_lines_moves_both_and_leaves_the_caret_in_place() {
    let mut doc = doc_of("a\nb\nc\n", 0);
    doc.move_caret(4, true);
    indent_rows(&mut doc, 0, 1, 1, "    ");
    assert_eq!(doc.text(), "    a\n    b\nc\n");
    assert_eq!(doc.caret(), 12, "the caret follows the line it was on");
}

#[test]
fn shift_tab_takes_one_step_off_each_selected_line() {
    let mut doc = doc_of("    a\n    b\n", 4);
    doc.move_caret(15, true);
    indent_rows(&mut doc, 0, 1, -1, "    ");
    assert_eq!(doc.text(), "a\nb\n");
}

#[test]
fn a_line_at_the_margin_keeps_whatever_it_does_not_have() {
    let mut doc = doc_of("a\n  b\n", 3);
    indent_rows(&mut doc, 0, 1, -1, "    ");
    assert_eq!(doc.text(), "a\nb\n", "two spaces are one step when the step is wider");
}

#[test]
fn a_tab_indented_line_loses_its_tab_even_when_the_step_is_spaces() {
    let mut doc = doc_of("\ta\n", 0);
    indent_rows(&mut doc, 0, 0, -1, "    ");
    assert_eq!(doc.text(), "a\n");
}

#[test]
fn a_tab_step_inserts_a_tab_character() {
    let mut doc = doc_of("a\n", 0);
    indent_rows(&mut doc, 0, 0, 1, "\t");
    assert_eq!(doc.text(), "\ta\n");
}

#[test]
fn the_caret_never_moves_past_the_first_column() {
    let mut doc = doc_of("abc\n", 2);
    indent_rows(&mut doc, 0, 0, -1, "    ");
    assert_eq!(doc.text(), "abc\n", "nothing to remove, nothing changes");
    assert_eq!(doc.caret(), 2);
}
