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
fn rotating_forward_hands_each_selection_the_previous_ones_text() {
    // hx's `A-)` is `rotate_selection_contents_forward`, i.e. `chunk.rotate_right(1)`: every
    // selection takes the text of the one before it and the first takes the last one's.
    let (mut doc, mut helix) = view("a\nb\nc\n", (0, 1), &[(2, 3), (4, 5)]);
    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "c\na\nb\n");
    assert_eq!(shape(&helix), vec![(0, 1), (2, 3), (4, 5)], "the selections keep their places");
}

#[test]
fn rotating_backward_hands_each_selection_the_next_ones_text() {
    let (mut doc, mut helix) = view("a\nb\nc\n", (0, 1), &[(2, 3), (4, 5)]);
    apply(&mut doc, Step::RotateBackward, &mut helix);
    assert_eq!(doc.text(), "b\nc\na\n");
}

#[test]
fn rotating_texts_of_different_lengths_keeps_every_range_on_its_own_bytes() {
    // hx's `reorder_selection_contents` writes every selection in one `Transaction::change`, so the
    // ranges follow the widths. Rebuilding from the old offsets alone made the second press write
    // over the wrong bytes.
    let (mut doc, mut helix) = view("aa bbbb c\n", (0, 2), &[(3, 7), (8, 9)]);
    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "c aa bbbb\n", "each selection took the text before it");
    assert_eq!(shape(&helix), vec![(0, 1), (2, 4), (5, 9)], "and every range follows its own text");

    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "bbbb c aa\n");
    assert_eq!(shape(&helix), vec![(0, 4), (5, 6), (7, 9)]);

    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "aa bbbb c\n", "three presses of a three-group come back to the start");
    assert_eq!(shape(&helix), vec![(0, 2), (3, 7), (8, 9)]);
}

#[test]
fn rotating_one_selection_changes_nothing() {
    let (mut doc, mut helix) = view("one two\n", (0, 4), &[]);
    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "one two\n", "hx rotates a group of one into itself");
    assert_eq!(shape(&helix), vec![(0, 4)]);
}

#[test]
fn a_count_is_the_size_of_the_group_that_rotates() {
    // hx: `group = count.unwrap_or(fragments.len())`, then `fragments.chunks_mut(group)`.
    let (mut doc, mut helix) = view("a\nb\nc\n", (0, 1), &[(2, 3), (4, 5)]);
    helix.count = Some(2);
    apply(&mut doc, Step::RotateForward, &mut helix);
    assert_eq!(doc.text(), "b\na\nc\n", "the first two rotate, the third is a group of one");
    assert_eq!(helix.count, None, "the count is spent on the command, as hx's is");
}

#[test]
fn aligning_pads_the_shorter_column_so_the_heads_line_up() {
    // hx's `&` measures each head's column and puts spaces before the one left of it.
    let (mut doc, mut helix) = view("x one\nlong two\n", (2, 3), &[(11, 12)]);
    let note = apply(&mut doc, Step::AlignSelections, &mut helix);
    assert!(note.is_none(), "one-line selections align without a message");
    assert_eq!(doc.text(), "x    one\nlong two\n", "three spaces pad the shorter column");
}

#[test]
fn aligning_refuses_a_selection_that_spans_rows() {
    let (mut doc, mut helix) = view("one\ntwo\n", (0, 5), &[]);
    let note = apply(&mut doc, Step::AlignSelections, &mut helix);
    assert_eq!(note, Some("align cannot work with multi line selections"));
    assert_eq!(doc.text(), "one\ntwo\n", "nothing is written");
}

#[test]
fn the_parens_hand_the_primary_role_to_another_selection() {
    // hx's `)` moves `primary_index` forward by the count, `(` moves it back.
    let (mut doc, mut helix) = view("aa\nbb\ncc\n", (0, 1), &[(3, 4), (6, 7)]);
    apply(&mut doc, Step::RotateSelections { forward: true, count: 1 }, &mut helix);
    assert_eq!((helix.range.from(), helix.range.to()), (3, 4), "the second selection is primary");
    apply(&mut doc, Step::RotateSelections { forward: true, count: 1 }, &mut helix);
    assert_eq!((helix.range.from(), helix.range.to()), (6, 7), "and then the third");
    apply(&mut doc, Step::RotateSelections { forward: false, count: 1 }, &mut helix);
    assert_eq!((helix.range.from(), helix.range.to()), (3, 4), "`(` comes back");
    apply(&mut doc, Step::RotateSelections { forward: true, count: 4 }, &mut helix);
    assert_eq!(helix.others.len(), 2, "three selections stay three");
}
