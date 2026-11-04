//! Tests for the editing model.

use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn typing_inserts_at_the_caret() {
    let mut doc = doc("");
    doc.insert("ab");
    doc.insert("c");
    assert_eq!(&*doc.text(), "abc");
    assert_eq!(doc.caret(), 3);
}

#[test]
fn typing_inserts_chinese_without_breaking_the_caret() {
    let mut doc = doc("第行");
    doc.move_caret(1, false);
    doc.insert("中文");
    assert_eq!(&*doc.text(), "第中文行");
    assert_eq!(doc.caret(), 3, "caret counted in characters");
}

#[test]
fn backspace_removes_one_character_not_one_byte() {
    let mut doc = doc("中文");
    doc.move_caret(2, false);
    doc.backspace();
    assert_eq!(&*doc.text(), "中");
    doc.backspace();
    assert_eq!(&*doc.text(), "");
    doc.backspace();
    assert_eq!(&*doc.text(), "", "nothing left to delete");
}

#[test]
fn delete_forward_stops_at_the_end() {
    let mut doc = doc("ab");
    doc.move_caret(1, false);
    doc.delete_forward();
    assert_eq!(&*doc.text(), "a");
    doc.delete_forward();
    assert_eq!(&*doc.text(), "a");
}

#[test]
fn a_selection_is_replaced_by_typing() {
    let mut doc = doc("hello world");
    doc.move_caret(0, false);
    doc.move_caret(5, true);
    assert_eq!(doc.selection(), Some((0, 5)));
    assert_eq!(doc.selected_text().as_deref(), Some("hello"));
    doc.insert("bye");
    assert_eq!(&*doc.text(), "bye world");
    assert_eq!(doc.selection(), None);
}

#[test]
fn undo_and_redo_walk_the_history_both_ways() {
    let mut doc = doc("");
    doc.insert("abc");
    doc.backspace();
    assert_eq!(&*doc.text(), "ab");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "abc", "the deleted character comes back");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "");
    assert!(!doc.undo(), "nothing left to undo");
    assert!(doc.redo());
    assert_eq!(&*doc.text(), "abc");
    assert!(doc.redo());
    assert_eq!(&*doc.text(), "ab");
    assert!(!doc.redo());
}

#[test]
fn deleting_a_selection_is_one_undo_step() {
    let mut doc = doc("one two");
    doc.move_caret(4, false);
    doc.move_caret(7, true);
    doc.backspace();
    assert_eq!(&*doc.text(), "one ");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "one two");
}

#[test]
fn caret_moves_clamp_to_the_buffer() {
    let mut doc = doc("abc");
    doc.move_caret(99, false);
    assert_eq!(doc.caret(), 3);
    doc.move_caret(0, false);
    doc.move_caret(99, true);
    assert_eq!(doc.selection(), Some((0, 3)));
}

#[test]
fn a_composition_is_shown_but_not_part_of_the_text() {
    let mut doc = doc("ab");
    doc.move_caret(1, false);
    doc.set_preedit("zhong".to_owned());
    assert_eq!(doc.preedit(), "zhong");
    assert_eq!(&*doc.text(), "ab", "the pre-edit must not touch the buffer");
    doc.commit("中");
    assert_eq!(doc.preedit(), "");
    assert_eq!(&*doc.text(), "a中b", "committed once, at the caret");
    assert_eq!(doc.caret(), 2);
}

#[test]
fn a_committed_composition_is_one_undo_step() {
    let mut doc = doc("");
    doc.set_preedit("nihao".to_owned());
    doc.commit("你好");
    assert_eq!(&*doc.text(), "你好");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "");
}

#[test]
fn an_ime_frame_owns_its_text() {
    let mut doc = Doc::new(String::new());
    assert!(!doc.ime_owns_text(), "ordinary typing is not IME text");
    // A composition in progress owns the text until it is committed.
    doc.set_preedit("ce".to_owned());
    assert!(doc.ime_owns_text());
    doc.commit("测试");
    assert_eq!(&*doc.text(), "测试", "the commit inserted exactly once");
    assert!(doc.ime_owns_text(), "the commit's duplicate text event is still dropped");
    doc.end_input_frame();
    assert!(!doc.ime_owns_text(), "the next frame accepts plain typing again");
}
