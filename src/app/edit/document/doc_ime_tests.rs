//! Undo boundaries between a composition and the input that interrupts it.

use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn a_focus_change_before_an_ime_commit_does_not_seal_the_pre_edit() {
    let mut doc = doc("ab");
    doc.move_caret(2, false);
    doc.ime_preedit("zhong");
    doc.end_automatic_run();
    doc.ime_commit("中");
    assert_eq!(&*doc.text(), "ab中");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "ab", "the committed word goes back in one step");
    assert!(!doc.undo(), "the initial text was never an edit");
}

#[test]
fn a_focus_change_before_an_ime_cancel_leaves_the_earlier_typing_intact() {
    let mut doc = doc("");
    doc.insert("ab");
    doc.ime_preedit("zhong");
    doc.end_automatic_run();
    doc.ime_cancel();
    assert_eq!(&*doc.text(), "ab");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "", "undo reaches the typing before the composition");
    assert!(doc.redo());
    assert_eq!(&*doc.text(), "ab");
    assert!(!doc.redo(), "the cancelled composition is not redoable");
}
