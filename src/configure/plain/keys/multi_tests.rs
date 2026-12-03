//! The ordinary key table's extra cursors: taking them, typing at them, and folding them back.

use super::*;

fn doc_with(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

/// Select the word `needle` by its first occurrence, the way a double click would.
fn select(doc: &mut Doc, needle: &str) {
    let at = doc.text().find(needle).expect("the word is in the text");
    doc.move_caret(at, false);
    doc.move_caret(at + needle.len(), true);
}

#[test]
fn ctrl_d_takes_the_word_under_the_caret_first() {
    let ctx = Context::default();
    let mut doc = doc_with("one two\n");
    doc.move_caret(5, false);
    select_next(&ctx, &mut doc);
    assert_eq!(doc.selection(), Some((4, 7)), "the word is selected, not a second cursor added");
    assert!(extras(&ctx).is_empty());
}

#[test]
fn a_second_cursor_types_the_same_text() {
    let ctx = Context::default();
    let mut doc = doc_with("one two\nthree two\n");
    select(&mut doc, "two");
    select_next(&ctx, &mut doc);
    assert_eq!(extras(&ctx).len(), 1, "the next occurrence became a cursor");
    assert!(type_text(&ctx, &mut doc, "x"));
    assert_eq!(doc.text(), "one x\nthree x\n");
    assert_eq!(extras(&ctx).len(), 1, "both cursors are still there after typing");
}

#[test]
fn typing_replaces_what_each_cursor_selected() {
    let ctx = Context::default();
    let mut doc = doc_with("cat sat\ncat ran\n");
    select(&mut doc, "cat");
    select_next(&ctx, &mut doc);
    assert!(type_text(&ctx, &mut doc, "dog"));
    assert_eq!(doc.text(), "dog sat\ndog ran\n");
}

#[test]
fn backspace_takes_one_character_at_every_cursor() {
    let ctx = Context::default();
    let mut doc = doc_with("abc\nabd\n");
    doc.move_caret(3, false);
    toggle(&ctx, 7);
    assert!(backspace(&ctx, &mut doc));
    assert_eq!(doc.text(), "ab\nab\n");
}

#[test]
fn a_cursor_taken_twice_is_taken_away() {
    let ctx = Context::default();
    let mut doc = doc_with("ab\n");
    doc.move_caret(1, false);
    toggle(&ctx, 1);
    assert_eq!(extras(&ctx).len(), 1);
    toggle(&ctx, 1);
    assert!(extras(&ctx).is_empty());
}

#[test]
fn clearing_leaves_only_the_buffer_s_caret() {
    let ctx = Context::default();
    let mut doc = doc_with("ab\ncd\n");
    toggle(&ctx, 3);
    clear(&ctx);
    assert!(extras(&ctx).is_empty());
    // With no extras the typing path declines, so the single-caret path keeps doing its job.
    assert!(!type_text(&ctx, &mut doc, "x"));
    assert_eq!(doc.text(), "ab\ncd\n");
}

#[test]
fn a_selection_above_a_cursor_still_lands_where_it_was_written() {
    let ctx = Context::default();
    let mut doc = doc_with("aaa\nbbb\nccc\n");
    select(&mut doc, "aaa");
    toggle(&ctx, 8);
    // Three characters become one above, so the lower cursor moves back by the two bytes the upper
    // edit took: it typed at 8, the edit above shortened the file by two, so it now sits at 7.
    assert!(type_text(&ctx, &mut doc, "z"));
    assert_eq!(doc.text(), "z\nbbb\nzccc\n");
    assert_eq!(extras(&ctx), vec![Range::point(7)]);
}
