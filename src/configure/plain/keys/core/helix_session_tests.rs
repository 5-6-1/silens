//! The two things a helix session decides that a single key does not: which mode the reader is in
//! after an edit, and how much one `u` takes back.

use super::super::doc::Doc;
use super::super::helix::{Helix, Key, Mode, Step};

fn apply(doc: &mut Doc, helix: &mut Helix, step: Step) {
    let done = super::super::helix_apply::apply(doc, step, helix, Some(""));
    if !done.yanked.is_empty() {
        helix.paste = done.yanked.join("\n");
    }
}

#[test]
fn a_select_mode_edit_ends_in_normal_mode() {
    // hx: `vwwd` deletes what the extension covered and leaves NORMAL mode behind.
    let mut doc = Doc::new("one two three\n".to_owned());
    let mut helix = Helix::default();
    for ch in "vwwd".chars() {
        if let Some(step) = helix.feed(Key::Char(ch)) {
            apply(&mut doc, &mut helix, step);
        }
    }
    assert_eq!(doc.slice(0, doc.len()), "three\n");
    assert_eq!(helix.mode, Mode::Normal);
}

#[test]
fn one_insert_session_is_one_undo_step_and_undo_follows_the_change() {
    // hx: `i` … Escape is one `u`, however many keys were typed in between.
    let mut doc = Doc::new("x\n".to_owned());
    let mut helix = Helix::default();
    let step = helix.feed(Key::Char('i')).expect("i enters insert mode");
    apply(&mut doc, &mut helix, step);
    doc.insert("abc");
    assert_eq!(doc.slice(0, doc.len()), "abcx\n");
    let step = helix.feed(Key::Escape).expect("Escape leaves insert mode");
    apply(&mut doc, &mut helix, step);
    let step = helix.feed(Key::Char('u')).expect("u undoes");
    apply(&mut doc, &mut helix, step);
    assert_eq!(doc.slice(0, doc.len()), "x\n", "the whole session went back in one step");
    assert_eq!(doc.caret(), 0, "the caret follows the change it undid");
}

#[test]
fn two_sessions_are_two_undo_steps() {
    // hx has no time-based undo merging: a separate session is a separate step, however quickly it
    // followed the last one. `Editor::from_buffer` sets zed's grouping interval to zero for
    // exactly this — explicit sessions never merge, even back to back. Ordinary typing outside a
    // session has its own automatic run instead (see the undo tests).
    let mut doc = Doc::new(String::new());
    doc.begin_session();
    doc.insert("a");
    doc.end_session();
    doc.begin_session();
    doc.insert("b");
    doc.end_session();
    assert!(doc.undo());
    assert_eq!(doc.text(), "a");
    assert!(doc.undo());
    assert_eq!(doc.text(), "");
    assert!(doc.redo());
    assert!(doc.redo());
    assert_eq!(doc.text(), "ab");
}

#[test]
fn the_model_undo_reverts_typing() {
    let mut doc = Doc::new("abc".to_owned());
    doc.move_caret(3, false);
    doc.insert("X");
    assert_eq!(doc.len(), 4, "the insert landed");
    assert!(doc.undo(), "the model must have a transaction to undo");
    assert_eq!(doc.len(), 3, "the insert is gone");
    assert_eq!(doc.text(), "abc");
}
