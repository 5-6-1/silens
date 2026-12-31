//! The arithmetic behind a folded view: what is hidden, and which row each visual line shows.

use super::*;

/// A document of `rows` rows with a fold on 2..5 and one on 10..14.
fn two_folds() -> Folds {
    let mut folds = Folds::default();
    folds.fold(2, 5);
    folds.fold(10, 14);
    folds
}

#[test]
fn remembered_folds_come_back_and_one_past_the_last_row_does_not() {
    let mut folds = Folds::default();
    // The file was edited while it was closed: 9..40 no longer names two real rows.
    folds.restore(&[(1, 4), (9, 40)], 20);
    assert_eq!(folds.len(), 1, "the pair that names no block is dropped");
    assert_eq!(folds.at(0), Fold { start: 1, end: 4 });
    assert!(folds.is_header(1), "the remembered header is the fold's own row");
    assert_eq!(folds.hidden_total(), 2);
}

#[test]
fn what_went_into_the_list_is_what_comes_out_of_it() {
    let folds = two_folds();
    let again = folds.pairs();
    assert_eq!(again, vec![(2, 5), (10, 14)]);
}

#[test]
fn folding_a_block_hides_the_rows_under_it() {
    let mut folds = Folds::default();
    folds.fold(2, 5);
    assert_eq!(folds.len(), 1);
    assert_eq!(folds.hidden_total(), 2, "rows 3 and 4");
    assert!(folds.is_header(2));
    assert_eq!(folds.covering(3), Some(Fold { start: 2, end: 5 }));
    assert!(!folds.covering(5).is_some(), "the row after the block is visible");
    // The header keeps the visual line its row has; everything after shifts up by two.
    assert_eq!(folds.visible(2), 2);
    assert_eq!(folds.visible(5), 3);
    assert_eq!(folds.row_at(3), 5);
}

#[test]
fn every_visible_line_maps_back_to_its_own_row() {
    let folds = two_folds();
    let rows = 30;
    let visible = rows - folds.hidden_total();
    let mut last = None;
    for visual in 0..visible {
        let row = folds.row_at(visual);
        assert!(row < rows, "visual {visual} maps past the end");
        assert!(!folds.covering(row).is_some(), "visual {visual} maps to a hidden row {row}");
        assert_eq!(folds.visible(row), visual, "visual {visual} does not round-trip");
        assert!(last.is_none_or(|previous| row > previous), "rows must climb");
        last = Some(row);
    }
    assert_eq!(folds.row_at(0), 0);
    assert_eq!(folds.row_at(1), 1);
    assert_eq!(folds.row_at(2), 2, "the header is drawn");
    assert_eq!(folds.row_at(3), 5, "the first line after the block");
    assert_eq!(folds.row_at(visible - 1), rows - 1);
}

#[test]
fn a_fold_too_small_to_hide_anything_is_dropped() {
    let mut folds = Folds::default();
    folds.fold(3, 4);
    assert!(folds.is_empty(), "rows 4..4 hide nothing");
    folds.fold(3, 3);
    assert!(folds.is_empty());
}

#[test]
fn folding_an_outer_block_drops_the_inner_one() {
    let mut folds = Folds::default();
    folds.fold(5, 9);
    folds.fold(1, 20);
    assert_eq!(folds.len(), 1, "the inner fold is not on screen any more");
    assert!(folds.is_header(1));
}

#[test]
fn unfolding_the_block_that_hides_a_row_brings_it_back() {
    let mut folds = two_folds();
    folds.unfold(3);
    assert_eq!(folds.len(), 1, "the fold hiding row 3 went away");
    assert!(folds.covering(3).is_none());
    folds.unfold(10);
    assert!(folds.is_empty());
}

#[test]
fn an_edit_before_a_fold_moves_it_with_its_blanks() {
    let mut folds = Folds::default();
    folds.fold(10, 14);
    // Three lines were inserted at row 2, so the block is three rows lower.
    folds.after_edit(2, 3, 40);
    assert!(folds.is_header(13));
    assert_eq!(folds.covering(14), Some(Fold { start: 13, end: 17 }));
    assert_eq!(folds.hidden_total(), 3, "the block still hides its own three rows");
}

#[test]
fn an_edit_inside_a_fold_opens_it() {
    let mut folds = Folds::default();
    folds.fold(10, 14);
    // Typing on row 12: the reader has to see what they typed.
    folds.after_edit(12, 1, 40);
    assert!(folds.is_empty());
}

#[test]
fn an_edit_after_a_fold_leaves_it_alone() {
    let mut folds = Folds::default();
    folds.fold(10, 14);
    folds.after_edit(30, 5, 60);
    assert!(folds.is_header(10));
    assert_eq!(folds.hidden_total(), 3);
}

#[test]
fn an_edit_that_deletes_lines_closes_the_gap() {
    let mut folds = Folds::default();
    folds.fold(10, 20);
    // Five lines removed at row 2: the block starts five rows earlier.
    folds.after_edit(2, -5, 25);
    assert!(folds.is_header(5));
}

#[test]
fn a_reload_that_shrinks_the_document_clips_the_folds() {
    let mut folds = Folds::default();
    folds.fold(10, 20);
    folds.fold(30, 40);
    folds.sync(25);
    assert_eq!(folds.len(), 1, "the second block no longer exists");
    assert!(folds.is_header(10));
    assert_eq!(folds.hidden_total(), 9);
    folds.sync(5);
    assert!(folds.is_empty(), "nothing of the first block survives either");
}

#[test]
fn a_header_knows_how_many_rows_it_hides() {
    let fold = Fold { start: 4, end: 9 };
    assert_eq!(fold.hidden(), 4);
}

#[test]
fn only_the_row_under_the_pointer_and_the_folded_headers_own_the_arrow_slot() {
    // A quiet gutter is the rule: no pointer, no fold, and every number keeps its place.
    assert!(!crate::app::edit::fold_gutter::takes_the_number(None, None, 4, 4));
    // The row under the pointer trades its number for the arrow of the block it opens.
    assert!(crate::app::edit::fold_gutter::takes_the_number(None, Some(4), 4, 4));
    // A folded header keeps its arrow without being touched, or the fold could not be reopened.
    let mut folds = Folds::default();
    folds.fold(2, 7);
    assert!(crate::app::edit::fold_gutter::takes_the_number(Some(&folds), None, 2, 2));
    assert!(!crate::app::edit::fold_gutter::takes_the_number(Some(&folds), None, 0, 0));
}

/// A row inside a folded block is not on screen: asking to fold it must not open the block that
/// hides it.
#[test]
fn folding_a_hidden_row_leaves_the_folds_alone() {
    let mut folds = Folds::default();
    folds.fold(1, 10);
    assert_eq!(folds.len(), 1, "the block is folded");
    let doc = crate::doc_model::doc::Doc::new("x\n".repeat(20));
    folds.toggle(&doc, 5);
    assert_eq!(folds.len(), 1, "the outer fold is still there");
    assert!(folds.is_header(1));
}
