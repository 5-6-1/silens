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
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    assert_eq!(helix.range.from(), 4, "the cursor stepped down onto the copy, as hx does");
    assert_eq!(helix.others.len(), 1, "and the old cursor is still there");
    assert_eq!(helix.others[0].from(), 0, "still at the start of `one`");

    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    assert_eq!(helix.range.from(), 8, "the copy on `three` is the primary now");
    assert_eq!(
        helix.others.len(),
        2,
        "the copy `two` already had is not added twice, so three lines hold three cursors"
    );
    assert_eq!(helix.others[0].from(), 0, "`one` keeps its selection");
    assert_eq!(helix.others[1].from(), 4, "`two` keeps the copy it already had");
}

#[test]
fn the_last_line_has_no_copy_below_it() {
    let (mut doc, mut helix) = ready("one\ntwo\n", 8);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    assert!(helix.others.is_empty(), "there is no line to copy onto");
}

#[test]
fn d_deletes_at_every_selection() {
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    helix_multi::apply(&mut doc, Step::Delete, &mut helix, &[]);
    assert_eq!(doc.text(), "ne\nwo\nthree\n", "the character under each cursor went");
    assert_eq!(
        helix.range.from(),
        3,
        "the copy on `two` moved one byte left with the deletion below it"
    );
}

#[test]
fn a_step_moves_every_selection() {
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    let step = Step::Move { motion: super::super::helix::Motion::WordNext, count: 1 };
    helix_multi::apply(&mut doc, step, &mut helix, &[]);
    assert_eq!(helix.range.to(), 7, "the primary moved one word, stopping at the line end");
    let other = helix.others.first().expect("the copy is still there");
    assert_eq!(other.to(), 3, "and so did the copy");
}

#[test]
fn comma_drops_every_selection_but_the_primary() {
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    helix_multi::apply(&mut doc, Step::KeepPrimary, &mut helix, &[]);
    assert!(helix.others.is_empty(), "only the primary is left");
    assert_eq!(helix.mode, Mode::Normal, "and the mode did not change");
}

#[test]
fn a_paste_gives_each_selection_its_own_value() {
    // hx's `paste_impl` walks one register value per selection; `C C "#p` on three lines pastes
    // 1, 2 and 3 after the three cursors.
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    // A normal-mode cursor covers one character in hx, and a paste goes after it.
    helix.range = Range::new(0, 1);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    let values = ["1".to_owned(), "2".to_owned(), "3".to_owned()];
    helix_multi::apply(&mut doc, Step::Paste { before: false }, &mut helix, &values);
    assert_eq!(doc.text(), "o1ne\nt2wo\nt3hree\n");
}

#[test]
fn a_paste_repeats_the_last_value_once_they_run_out() {
    let (mut doc, mut helix) = ready("one\ntwo\n", 0);
    helix.range = Range::new(0, 1);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    helix_multi::apply(&mut doc, Step::Paste { before: false }, &mut helix, &["x".to_owned()]);
    assert_eq!(doc.text(), "oxne\ntxwo\n");
}

#[test]
fn a_yank_takes_one_value_per_selection() {
    // hx's `yank_impl` appends every selection's text to the register, so `C C y p` on three
    // lines puts "o", "t" and "t" back after the three cursors: `oone\nttwo\ntthree`.
    let (mut doc, mut helix) = ready("one\ntwo\nthree\n", 0);
    helix.range = Range::new(0, 1);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    let yanked = helix_multi::apply(&mut doc, Step::Yank, &mut helix, &[]).yanked;
    assert_eq!(yanked, vec!["o".to_owned(), "t".to_owned(), "t".to_owned()]);
    helix_multi::apply(&mut doc, Step::Paste { before: false }, &mut helix, &yanked);
    assert_eq!(doc.text(), "oone\nttwo\ntthree\n");
}

#[test]
fn a_motion_after_copy_grows_a_selection_at_every_cursor() {
    // hx: `C` copies the cursor down, and `w` then covers a word at each of them.
    let (mut doc, mut helix) = ready("one two\nthree four\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 1 }, &mut helix, &[]);
    helix_multi::apply(
        &mut doc,
        Step::Move { motion: super::super::helix::Motion::WordNext, count: 1 },
        &mut helix,
        &[],
    );
    let primary = helix.range;
    assert!(primary.to() > primary.from(), "the primary covers a word");
    for other in &helix.others {
        assert!(other.to() > other.from(), "every copy covers a word too: {other:?}");
    }
}

#[test]
fn a_count_copies_that_many_lines_at_once() {
    // hx: `4C` on a line gives five cursors, the same five four presses of `C` give.
    let (mut doc, mut helix) = ready("a\nb\nc\nd\ne\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 4 }, &mut helix, &[]);
    assert_eq!(helix.others.len(), 4, "four copies plus the original");
    let rows: Vec<usize> = std::iter::once(helix.range)
        .chain(helix.others.iter().copied())
        .map(|range| doc.line_col(range.from()).0)
        .collect();
    let mut rows = rows;
    rows.sort_unstable();
    assert_eq!(rows, vec![0, 1, 2, 3, 4], "one cursor per line");
}

#[test]
fn select_all_drops_the_cursors_before_it() {
    // hx's `%` is `select_all`: one selection over the file, whatever was selected before.
    let (mut doc, mut helix) = ready("a\nb\nc\nd\ne\n", 0);
    helix_multi::apply(&mut doc, Step::CopyOnNextLine { count: 4 }, &mut helix, &[]);
    assert_eq!(helix.others.len(), 4);
    helix_multi::apply(&mut doc, Step::SelectAll, &mut helix, &[]);
    assert!(helix.others.is_empty(), "no cursor survives `%`");
    assert_eq!(helix.range, Range::new(0, doc.len()));
}

#[test]
fn two_ranges_over_the_same_bytes_merge_into_one() {
    // hx's `Selection::push` calls `normalize`, which merges any range that overlaps another.
    // Without it a match appended twice stays two ranges, and the next edit lands on the same
    // bytes twice — the reader's "the text got rewritten at random".
    let (_, mut helix) = ready("one bat two bat\n", 4);
    helix.range = Range::new(4, 7);
    helix.others = vec![Range::new(4, 7), Range::new(14, 17)];
    helix_multi::merge_overlapping(&mut helix);
    assert_eq!(helix.others.len(), 1, "the duplicate at 4..7 is gone");
    assert_eq!(helix.range, Range::new(4, 7), "the primary keeps its bytes");
    assert_eq!(helix.others[0], Range::new(14, 17), "the other bat survives");
}

#[test]
fn a_range_that_holds_the_primary_becomes_the_primary() {
    // hx merges `prev_range`/`curr_range` and keeps the result primary when either side was.
    let (_, mut helix) = ready("one bat two bat\n", 4);
    helix.range = Range::new(4, 7);
    helix.others = vec![Range::new(2, 6)];
    helix_multi::merge_overlapping(&mut helix);
    assert!(helix.others.is_empty(), "the two overlapping ranges became one");
    assert_eq!(helix.range, Range::new(2, 7), "and the union is still the primary");
}
