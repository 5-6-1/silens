//! `C` copies the selection onto the next line, and a step then runs at every selection.
use super::super::doc::Doc;
use super::super::helix::{Helix, Mode, Range, Step};
use super::super::helix_multi;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

fn ready(text: &str, at: usize) -> (Doc, Helix) {
    let mut helix = Helix::default();
    helix.range = Range::point(at);
    (doc(text), helix)
}

#[test]
fn c_copies_the_selection_onto_the_next_line() {
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine, &mut helix, None);
    assert_eq!(helix.others.len(), 1, "one copy joined the primary");
    assert_eq!(helix.others[0].from(), 4, "the copy sits at the start of `two`");

    helix_multi::apply(&mut doc, Step::CopyOnNextLine, &mut helix, None);
    assert_eq!(
        helix.others.len(),
        2,
        "the copy `two` already had is not added twice, so three lines hold three cursors"
    );
    assert_eq!(helix.others[1].from(), 8, "the new copy is on `three`");
}

#[test]
fn the_last_line_has_no_copy_below_it() {
    let (mut doc, mut helix) = ready("one\ntwo\n", 8);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine, &mut helix, None);
    assert!(helix.others.is_empty(), "there is no line to copy onto");
}

#[test]
fn d_deletes_at_every_selection() {
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine, &mut helix, None);
    helix_multi::apply(&mut doc, Step::Delete, &mut helix, None);
    assert_eq!(doc.text(), "ne\nwo\nthree\n", "the character under each cursor went");
    assert_eq!(helix.range.from(), 0, "the primary keeps its place");
}

#[test]
fn a_step_moves_every_selection() {
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine, &mut helix, None);
    let step = Step::Move { motion: super::super::helix::Motion::WordNext, count: 1 };
    helix_multi::apply(&mut doc, step, &mut helix, None);
    assert_eq!(helix.range.to(), 3, "the primary moved one word, stopping at the line end");
    let other = helix.others.first().expect("the copy is still there");
    assert_eq!(other.to(), 7, "and so did the copy");
}

#[test]
fn comma_drops_every_selection_but_the_primary() {
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine, &mut helix, None);
    helix_multi::apply(&mut doc, Step::KeepPrimary, &mut helix, None);
    assert!(helix.others.is_empty(), "only the primary is left");
    assert_eq!(helix.mode, Mode::Normal, "and the mode did not change");
}
