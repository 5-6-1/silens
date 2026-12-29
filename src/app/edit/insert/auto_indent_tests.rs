//! Enter carries indentation, closing brackets give it back.

use super::{before_typing, enter};
use crate::app::doc::Doc;

const FOUR: Option<&str> = Some("    ");

/// A document with the caret at the end of `text`.
fn at_end(text: &str) -> Doc {
    let mut doc = Doc::new(text.to_owned());
    let end = doc.len();
    doc.move_caret(end, false);
    doc
}

fn text_of(doc: &Doc) -> String {
    doc.text().into_owned()
}

#[test]
fn a_plain_file_gets_a_plain_newline() {
    let mut doc = at_end("    one");
    enter(&mut doc, None);
    assert_eq!(text_of(&doc), "    one\n", "prose keeps no indentation");
}

#[test]
fn a_code_row_carries_its_indentation() {
    let mut doc = at_end("    one");
    enter(&mut doc, FOUR);
    assert_eq!(text_of(&doc), "    one\n    ");
    assert_eq!(doc.line_col(doc.caret()), (1, 4), "the caret lands past the indentation");
}

#[test]
fn an_indented_empty_row_keeps_its_level() {
    let mut doc = at_end("    ");
    enter(&mut doc, FOUR);
    assert_eq!(text_of(&doc), "    \n    ", "Enter twice stays at the block's level");
}

#[test]
fn a_row_with_no_indentation_gets_none() {
    let mut doc = at_end("");
    enter(&mut doc, FOUR);
    assert_eq!(text_of(&doc), "\n", "nothing to copy");
}

#[test]
fn an_opening_bracket_asks_for_one_more_level() {
    let mut doc = at_end("fn main() {");
    enter(&mut doc, FOUR);
    assert_eq!(text_of(&doc), "fn main() {\n    ", "one level under the brace");
}

#[test]
fn a_row_in_the_middle_of_a_line_takes_the_rows_own_indentation() {
    let mut doc = Doc::new("    let a = 1;".to_owned());
    doc.move_caret(9, false);
    enter(&mut doc, FOUR);
    assert_eq!(text_of(&doc), "    let a\n     = 1;", "split at the caret");
}

#[test]
fn a_closing_bracket_at_the_margin_gives_a_level_back() {
    let mut doc = at_end("    ");
    before_typing(&mut doc, "}", FOUR);
    assert_eq!(text_of(&doc), "", "the caret row lost one unit");
    let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(doc.caret(), doc.caret(), "}")]);
    assert_eq!(text_of(&doc), "}");
}

#[test]
fn a_closing_bracket_after_text_is_left_alone() {
    let mut doc = at_end("    let a = }");
    before_typing(&mut doc, "}", FOUR);
    assert_eq!(text_of(&doc), "    let a = }", "nothing to give back");
}

#[test]
fn a_tab_unit_comes_off_whole() {
    let mut doc = at_end("\t\t");
    before_typing(&mut doc, "]", Some("\t"));
    assert_eq!(text_of(&doc), "\t");
}
