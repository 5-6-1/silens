//! What a rebuild may and may not do to the reader's place.
//!
//! The arithmetic lives in `wrap_map` (its own tests pin the density); here the question is what
//! the frame does with a half-walked index: it may be shorter than the file, and the page must not
//! be clamped to that guess.

use super::{Phase, lowest_max};

#[test]
fn a_settled_index_bounds_the_scroll_range() {
    // Nothing is being measured, so the measured height is the truth.
    assert_eq!(lowest_max(100.0, Phase::Idle, 5_000.0), 100.0);
    assert_eq!(lowest_max(100.0, Phase::Idle, 20.0), 100.0);
}

#[test]
fn a_half_walked_index_never_clamps_the_page_it_cannot_describe() {
    // Two rows of four hundred measured: the estimate says the file is short, and the reader sits
    // at 5 000 px. Clamping there is what pulled the page up on every rebuild.
    let building = Phase::Building { measured: 2, rows: 400 };
    assert_eq!(lowest_max(100.0, building, 5_000.0), 5_000.0);
    assert_eq!(lowest_max(100.0, Phase::Moving, 5_000.0), 5_000.0);
    // A guess that is generous is still the bound: the guard only ever widens the range.
    assert_eq!(lowest_max(9_000.0, building, 5_000.0), 9_000.0);
}
