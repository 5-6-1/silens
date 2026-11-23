//! What a click on a task box does to the source line.
//!
//! The box is a picture of two characters inside the item's line, so the whole behaviour is "flip
//! the character between the brackets" — and that is also what makes it one undo step and no layout
//! change.

use crate::app::doc::Doc;
use crate::configure::markdown::task::{box_in, toggle};

fn text(doc: &Doc) -> String {
    doc.slice(0, doc.len())
}

#[test]
fn a_click_fills_the_box_and_a_second_click_empties_it() {
    let mut doc = Doc::new(String::from("- [ ] todo\n- [x] done\n"));
    assert!(toggle(&mut doc, 0));
    assert_eq!(text(&doc), "- [x] todo\n- [x] done\n");
    assert!(toggle(&mut doc, 0));
    assert_eq!(text(&doc), "- [ ] todo\n- [x] done\n");
}

#[test]
fn one_click_is_one_undo_step() {
    let mut doc = Doc::new(String::from("- [ ] todo\n"));
    assert!(toggle(&mut doc, 0));
    assert_eq!(text(&doc), "- [x] todo\n");
    doc.undo();
    assert_eq!(text(&doc), "- [ ] todo\n", "the flip has to be a single step");
}

#[test]
fn a_box_is_found_whatever_marker_the_item_uses() {
    for line in ["- [ ] a", "* [x] b", "+ [ ] c", "1. [ ] d", "  - [x] e"] {
        assert!(box_in(line).is_some(), "{line:?} carries a box");
    }
    for line in ["plain text", "- not a box", "- [long] text", "- [] short"] {
        assert!(box_in(line).is_none(), "{line:?} does not carry a box");
    }
}

#[test]
fn a_box_wide_click_only_touches_the_two_brackets() {
    // The item's own line is all that changes: the rest of the document keeps its bytes.
    let mut doc = Doc::new(String::from("# title\n\n- [ ] one\n- [x] two\n\ntail\n"));
    let at = text(&doc).find("one").expect("the item");
    assert!(toggle(&mut doc, at));
    assert_eq!(text(&doc), "# title\n\n- [x] one\n- [x] two\n\ntail\n");
}

#[test]
fn a_caret_past_the_end_still_finds_its_line() {
    let mut doc = Doc::new(String::from("- [ ] only\n"));
    let end = doc.len();
    assert!(toggle(&mut doc, end));
    assert_eq!(text(&doc), "- [x] only\n");
}
