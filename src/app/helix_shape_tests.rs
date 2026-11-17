use super::apply;
use crate::app::doc::Doc;
use crate::app::helix::{Helix, Range, Step};

fn view(text: &str, range: (usize, usize), others: &[(usize, usize)]) -> (Doc, Helix) {
    let doc = Doc::new(text.to_owned());
    let mut helix = Helix::default();
    helix.range = Range::new(range.0, range.1);
    helix.others = others.iter().map(|(a, b)| Range::new(*a, *b)).collect();
    (doc, helix)
}

/// The primary and the rest, in document order, as `(from, to)` pairs.
fn shape(helix: &Helix) -> Vec<(usize, usize)> {
    let mut all: Vec<(usize, usize)> =
        helix.others.iter().map(|range| (range.from(), range.to())).collect();
    all.push((helix.range.from(), helix.range.to()));
    all.sort();
    all
}

#[test]
fn flip_turns_a_selection_around_and_back() {
    let (mut doc, mut helix) = view("one two three\n", (0, 4), &[]);
    apply(&mut doc, Step::FlipSelections, &mut helix);
    assert_eq!((helix.range.anchor, helix.range.head), (4, 0), "the anchor and head swap");
    assert_eq!(helix.range.cursor(&doc), 0, "and the cursor is on the other end, as in hx");
    assert_eq!(doc.selection(), Some((0, 4)), "the text the range covers does not move");
    apply(&mut doc, Step::FlipSelections, &mut helix);
    assert_eq!((helix.range.anchor, helix.range.head), (0, 4), "flipping twice comes back");
}

#[test]
fn forward_leaves_only_the_backwards_ones_flipped() {
    let (mut doc, mut helix) = view("aaa\nbbb\nccc\n", (0, 1), &[(4, 5), (8, 9)]);
    // Make the first one backwards by hand: `A-;` then `A-:` must undo it.
    helix.range = Range::new(1, 0);
    apply(&mut doc, Step::ForwardSelections, &mut helix);
    assert_eq!((helix.range.anchor, helix.range.head), (0, 1));
    assert_eq!(shape(&helix), vec![(0, 1), (4, 5), (8, 9)]);
}

#[test]
fn removing_the_primary_leaves_the_rest_and_can_run_out() {
    let (mut doc, mut helix) = view("aaa\nbbb\nccc\n", (0, 1), &[(4, 5), (8, 9)]);
    assert_eq!(apply(&mut doc, Step::RemovePrimary, &mut helix), None);
    assert_eq!(shape(&helix), vec![(4, 5), (8, 9)], "the primary is gone, the rest stay");
    assert_eq!(apply(&mut doc, Step::RemovePrimary, &mut helix), None);
    assert_eq!(shape(&helix), vec![(8, 9)]);
    assert_eq!(
        apply(&mut doc, Step::RemovePrimary, &mut helix),
        Some("no selections remaining"),
        "hx refuses to drop the last one"
    );
    assert_eq!(shape(&helix), vec![(8, 9)], "and leaves it alone");
}

#[test]
fn merge_takes_one_range_that_spans_them_all() {
    let (mut doc, mut helix) = view("aaa\nbbb\nccc\n", (0, 1), &[(4, 5), (8, 9)]);
    apply(&mut doc, Step::MergeSelections, &mut helix);
    assert_eq!(shape(&helix), vec![(0, 9)], "one range from the first to the last");
    assert!(helix.others.is_empty());
}

#[test]
fn merging_consecutive_leaves_the_gaps_alone() {
    let (mut doc, mut helix) = view("abcdef\n", (0, 2), &[(2, 4), (8, 9)]);
    apply(&mut doc, Step::MergeConsecutive, &mut helix);
    assert_eq!(shape(&helix), vec![(0, 4), (8, 9)], "0..2 and 2..4 touch, 8..9 does not");
}

#[test]
fn the_verbs_never_touch_the_text() {
    let (mut doc, mut helix) = view("one two three\n", (0, 4), &[(4, 8)]);
    for step in [
        Step::FlipSelections,
        Step::ForwardSelections,
        Step::MergeSelections,
        Step::MergeConsecutive,
    ] {
        apply(&mut doc, step, &mut helix);
        assert_eq!(doc.text(), "one two three\n", "{step:?} is a selection, not an edit");
    }
}

#[test]
fn shrinking_keeps_the_line_break_of_the_last_row() {
    // hx: a selection that starts mid-line loses that partial line, and one that ends mid-line
    // keeps the break before the last row.
    let (mut doc, mut helix) = view("one\ntwo\nthree\n", (1, 8), &[]);
    apply(&mut doc, Step::ShrinkToLineBounds, &mut helix);
    assert_eq!(shape(&helix), vec![(4, 8)], "the second line, with its own line break");
    assert_eq!(doc.text(), "one\ntwo\nthree\n", "no text changes");
}

#[test]
fn shrinking_a_selection_that_ends_mid_line_keeps_only_the_start_row() {
    let (mut doc, mut helix) = view("one\ntwo\nthree\n", (1, 6), &[]);
    apply(&mut doc, Step::ShrinkToLineBounds, &mut helix);
    assert_eq!(shape(&helix), vec![(4, 4)], "the trailing partial line is trimmed away");
}

#[test]
fn shrinking_leaves_a_selection_inside_one_line_alone() {
    let (mut doc, mut helix) = view("one two\n", (1, 4), &[]);
    apply(&mut doc, Step::ShrinkToLineBounds, &mut helix);
    assert_eq!(shape(&helix), vec![(1, 4)], "hx only adjusts a selection that spans lines");
}

#[test]
fn rotating_forward_hands_each_selection_the_next_ones_text() {
    // hx, measured with three cursors on one two three: `C C A-)` leaves each selection holding
    // the previous line's character, so the last one moves to the top.
    let (mut doc, mut helix) = view("a\nb\nc\n", (0, 1), &[(2, 3), (4, 5)]);
    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "c\na\nb\n");
    assert_eq!(shape(&helix), vec![(0, 1), (2, 3), (4, 5)], "the selections keep their places");
}

#[test]
fn rotating_backward_hands_each_selection_the_previous_ones_text() {
    let (mut doc, mut helix) = view("a\nb\nc\n", (0, 1), &[(2, 3), (4, 5)]);
    apply(&mut doc, Step::RotateBackward, &mut helix);
    assert_eq!(doc.text(), "b\nc\na\n");
}

#[test]
fn rotating_one_selection_changes_nothing() {
    let (mut doc, mut helix) = view("one two\n", (0, 4), &[]);
    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "one two\n", "hx rotates a group of one into itself");
    assert_eq!(shape(&helix), vec![(0, 4)]);
}
