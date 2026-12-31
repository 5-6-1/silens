//! The rule that decides when the page moves to the caret.

use super::Wanted;
use crate::doc_model::doc::Doc;
use crate::view::mapping::Mapping;

fn page(follow: bool, holding: bool) -> Wanted {
    Wanted {
        follow,
        holding,
        scroll: 0.0,
        viewport_h: 400.0,
        row_h: 20.0,
        max_offset: 10_000.0,
        centre: false,
    }
}

fn lines(count: usize) -> Doc {
    let mut text = String::new();
    for n in 0..count {
        text.push_str(&format!("line {n}\n"));
    }
    Doc::new(text)
}

#[test]
fn a_jump_scrolls_to_the_caret() {
    let mut doc = lines(500);
    doc.move_caret(doc.index_of(300, 0), false);
    let offset =
        super::scroll_to_caret(0.0, page(true, false), &doc, Mapping::plain(), doc.caret());
    assert!(offset > 5_000.0, "offset was {offset}");
}

#[test]
fn a_wheel_scroll_leaves_the_caret_behind() {
    let mut doc = lines(500);
    doc.move_caret(doc.index_of(300, 0), false);
    // The reader scrolled to the top; the caret is far below and must stay there.
    let offset =
        super::scroll_to_caret(0.0, page(false, false), &doc, Mapping::plain(), doc.caret());
    assert_eq!(offset, 0.0);
}

#[test]
fn a_step_past_the_scrolloff_margin_scrolls_a_few_rows_not_a_page() {
    let mut doc = lines(500);
    // The page shows rows 0..20; step once past its last row.
    doc.move_caret(doc.index_of(20, 0), false);
    let offset =
        super::scroll_to_caret(0.0, page(true, false), &doc, Mapping::plain(), doc.caret());
    assert!(offset <= 200.0, "a page is 400 px; this scrolled {offset}");
    assert!(offset > 0.0, "the caret still has to come back in view");
}

#[test]
fn a_pinned_page_still_follows_a_caret_that_is_off_screen() {
    let mut doc = lines(500);
    doc.move_caret(doc.index_of(300, 0), false);
    // A re-layout is holding row 0 on top; the caret is nowhere near it.
    let offset =
        super::scroll_to_caret(0.0, page(false, true), &doc, Mapping::plain(), doc.caret());
    assert!(offset > 5_000.0, "offset was {offset}");
}

#[test]
fn a_caret_already_on_the_page_does_not_move_it() {
    let mut doc = lines(500);
    doc.move_caret(doc.index_of(5, 0), false);
    let offset =
        super::scroll_to_caret(0.0, page(true, false), &doc, Mapping::plain(), doc.caret());
    assert_eq!(offset, 0.0);
}
