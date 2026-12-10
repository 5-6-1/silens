//! Wrap and folding at the same time: the two indexes have to add up.

use super::super::doc::Doc;
use super::super::folds::Folds;
use super::super::wrap::Metrics;
use super::super::wrap_map::{Measured, WrapMap};
use super::Mapping;
use crate::app::coords::{Column, Row, Visual};

/// An index that says every row holds a given number of visual lines.
fn wrapped(counts: &[usize]) -> WrapMap {
    let mut map = WrapMap::new(20.0, Metrics::estimate(13.0), counts.len());
    map.push_measured(Measured::Counts { from: 0, counts: counts.to_vec() });
    map
}

fn folded(start: usize, end: usize) -> Folds {
    let mut folds = Folds::default();
    folds.fold(start, end);
    folds
}

#[test]
fn wrapping_alone_counts_every_chunk() {
    let map = wrapped(&[2, 3, 1, 1, 2]);
    let mapping = Mapping::new(Some(&map), None);
    assert_eq!(mapping.total(Row::of(5)), 9, "the sum of the chunks");
    assert_eq!(mapping.resolve(Visual::of(0)), (Row::of(0), 0));
    assert_eq!(mapping.resolve(Visual::of(1)), (Row::of(0), 1), "second chunk of the first row");
    assert_eq!(
        mapping.resolve(Visual::of(2)),
        (Row::of(1), 0),
        "the second row starts at visual 2"
    );
    assert_eq!(mapping.resolve(Visual::of(3)), (Row::of(1), 1));
    assert_eq!(mapping.resolve(Visual::of(8)), (Row::of(4), 1), "the last chunk of the last row");
}

#[test]
fn a_fold_takes_away_the_chunks_of_the_rows_it_hides() {
    // Row 2 holds one chunk and is the only row the fold hides.
    let map = wrapped(&[2, 3, 1, 1, 2]);
    let folds = folded(1, 3);
    let mapping = Mapping::new(Some(&map), Some(&folds));
    assert_eq!(mapping.total(Row::of(5)), 8, "nine chunks minus the one hidden row");
    assert_eq!(
        mapping.resolve(Visual::of(4)),
        (Row::of(1), 2),
        "the row above the fold keeps three chunks"
    );
    assert_eq!(
        mapping.resolve(Visual::of(5)),
        (Row::of(3), 0),
        "the row after the block follows straight on"
    );
    assert_eq!(mapping.resolve(Visual::of(7)), (Row::of(4), 1));
}

#[test]
fn a_row_below_a_fold_is_drawn_where_its_chunks_land() {
    let map = wrapped(&[2, 3, 1, 1, 2]);
    let folds = folded(1, 3);
    let mapping = Mapping::new(Some(&map), Some(&folds));
    let doc = Doc::new("aa\nbbb\nc\nd\nee\n".to_owned());
    assert_eq!(mapping.visual_of_doc(&doc, Row::of(0), Column::ZERO), Visual::of(0));
    assert_eq!(
        mapping.visual_of_doc(&doc, Row::of(1), Column::ZERO),
        Visual::of(2),
        "start of the three-chunk row"
    );
    assert_eq!(
        mapping.visual_of_doc(&doc, Row::of(3), Column::ZERO),
        Visual::of(5),
        "the folded row's chunk is gone"
    );
    assert_eq!(mapping.visual_of_doc(&doc, Row::of(4), Column::ZERO), Visual::of(6));
}

#[test]
fn a_fold_that_hides_nothing_changes_nothing() {
    let map = wrapped(&[1, 1, 1]);
    let folds = folded(0, 1);
    assert!(folds.is_empty(), "a one-line block is not a fold");
    let mapping = Mapping::new(Some(&map), Some(&folds));
    assert_eq!(mapping.total(Row::of(3)), 3);
    assert_eq!(mapping.resolve(Visual::of(1)), (Row::of(1), 0));
}

/// The bounded scan is only correct if it agrees with a row-by-row walk over every fold. This
/// lays out a handful of uneven folds over uneven rows and compares `resolve` for every visual
/// line against the naive answer.
#[test]
fn every_visual_line_agrees_with_a_row_by_row_walk() {
    let counts = [2, 1, 3, 1, 1, 2, 1, 4, 1, 1];
    let map = wrapped(&counts);
    let mut folds = Folds::default();
    folds.fold(1, 3);
    folds.fold(5, 7);
    folds.fold(8, 9);
    let mapping = Mapping::new(Some(&map), Some(&folds));

    // The naive model: for each row, its chunks minus the rows a fold hides.
    let hidden = |row: usize| -> bool {
        folds.ranges().iter().any(|fold| fold.start < row && row < fold.end)
    };
    let mut naive: Vec<(usize, usize)> = Vec::new();
    for (row, chunks) in counts.iter().enumerate() {
        if hidden(row) {
            continue;
        }
        for chunk in 0..*chunks {
            naive.push((row, chunk));
        }
    }
    assert_eq!(mapping.total(Row::of(counts.len())), naive.len());
    for (visual, expected) in naive.iter().enumerate() {
        assert_eq!(
            mapping.resolve(Visual::of(visual)),
            (Row::of(expected.0), expected.1),
            "visual {visual}"
        );
    }
}
