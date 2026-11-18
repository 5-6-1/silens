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
