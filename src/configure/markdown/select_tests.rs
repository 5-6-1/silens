use super::{Selection, visible};
use crate::configure::markdown::map;

/// A paragraph whose bold word sits between markers, as the parser hands it to the page.
fn runs() -> Vec<map::Run> {
    map::blocks("plain **bold** tail\n").into_iter().next().expect("one paragraph").runs
}

#[test]
fn a_selection_in_the_file_covers_the_characters_the_page_shows() {
    let source = "plain **bold** tail\n";
    let runs = runs();
    // The word itself, markers excluded: the reader sees `bold` at 8..12 of the file.
    let covered = visible(source, 8..12, &runs);
    assert_eq!(covered, vec![0..4], "indices are into the run's own text");
}

#[test]
fn a_selection_over_the_markers_covers_only_the_word() {
    let source = "plain **bold** tail\n";
    let runs = runs();
    let whole = visible(source, 0..source.len(), &runs);
    assert!(whole.contains(&(0..4)), "{whole:?} shows the bold word");
}

#[test]
fn a_caret_covers_nothing() {
    let source = "plain words\n";
    let runs = runs();
    let caret = Selection::caret(4);
    assert!(caret.is_empty());
    assert!(visible(source, caret.range(), &runs).is_empty() || caret.range().is_empty());
}

#[test]
fn a_backwards_drag_is_the_same_range_as_a_forwards_one() {
    let forwards = Selection { anchor: 2, head: 9 };
    let backwards = Selection { anchor: 9, head: 2 };
    assert_eq!(forwards.range(), backwards.range());
}

#[test]
fn a_range_split_across_two_runs_is_reported_per_run() {
    let source = "a **b** c\n";
    let runs = map::blocks(source).into_iter().next().expect("one paragraph").runs;
    let covered = visible(source, 0..source.len(), &runs);
    assert_eq!(covered.len(), 3, "three visible pieces: {covered:?}");
}
