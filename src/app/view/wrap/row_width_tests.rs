//! One row's width table: the three questions it answers, each with its own case.

use super::*;
use crate::doc_model::doc::Doc;

const SIZE: f32 = 13.0;

fn metrics() -> Metrics {
    Metrics::estimate(SIZE)
}

fn doc_of(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn a_short_row_is_one_step_and_exact() {
    let doc = doc_of("abcdefghij");
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    assert!(!width.is_complete());
    // The byte length promised more than there is, so the walk settles the truth.
    assert!(width.extend(&doc, std::time::Duration::from_secs(1)));
    assert!(width.is_complete());
    let advance = metrics().advance('a');
    assert!((width.width() - 10.0 * advance).abs() < 0.01, "ten characters wide");
}

#[test]
fn the_scroll_bar_can_reach_the_last_character() {
    // 20 000 characters: four steps' worth of walking is not required for the estimate to cover
    // the whole row, but the estimate must never come up short of the real width.
    let doc = doc_of(&"a".repeat(20_000));
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    let estimated = width.width();
    let truth = 20_000.0 * metrics().advance('a');
    assert!(estimated >= truth, "estimated {estimated} was shorter than {truth}");
    // Walked, it is exact.
    while width.extend(&doc, std::time::Duration::from_secs(1)) {}
    assert!((width.width() - truth).abs() < 1.0, "{} vs {truth}", width.width());
}

#[test]
fn the_step_before_the_left_edge_is_where_drawing_starts() {
    let doc = doc_of(&"a".repeat(STEP * 3));
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    while width.extend(&doc, std::time::Duration::from_secs(1)) {}
    let advance = metrics().advance('a');
    let (column, _, x) = width.start_for(advance * (STEP as f32 + 10.0));
    assert_eq!(column, STEP, "the boundary at or before the edge");
    assert!((x - advance * STEP as f32).abs() < 1.0);
    assert_eq!(width.start_for(0.0), (0, 0, 0.0), "the left edge is the first character");
}

#[test]
fn a_click_past_what_was_walked_starts_at_the_walked_end() {
    let doc = doc_of(&"a".repeat(STEP * 4));
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    width.extend(&doc, std::time::Duration::from_millis(0));
    let advance = metrics().advance('a');
    // Ask for a point four screens past the first step. Drawing from the walked end and placing
    // it at the left edge is the answer that keeps text on screen; guessing further would paint
    // from a place the table cannot back up.
    let (column, bytes, x) = width.start_for(advance * 10_000.0);
    assert_eq!(column, width.chars, "from where the walk stopped");
    assert_eq!(bytes, width.bytes, "and its byte offset");
    assert!((x - advance * 10_000.0).abs() < 1.0, "placed at the left edge");
}

#[test]
fn the_walk_survives_wide_characters() {
    let doc = doc_of(&"中".repeat(STEP + 10));
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    while width.extend(&doc, std::time::Duration::from_secs(1)) {}
    assert!(width.is_complete());
    let advance = metrics().advance('中');
    let truth = (STEP + 10) as f32 * advance;
    assert!(
        (width.width() - truth).abs() < 1.0,
        "two cells per character: {} vs {truth}",
        width.width()
    );
}

#[test]
fn a_far_jump_moves_the_window_instead_of_walking_to_it() {
    // Ten thousand characters, of which only the first step has been walked.
    let doc = doc_of(&"a".repeat(10_000));
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    width.extend(&doc, std::time::Duration::from_millis(0));
    let advance = metrics().advance('a');
    let target = advance * 8_000.0;
    assert!(width.seek(&doc, target, None), "the anchor has to move");
    let (column, _, x) = width.start_for(target);
    assert!(
        column.abs_diff(8_000) <= STEP,
        "the anchor lands at the column the bar points at, within a step: {column}"
    );
    assert!((x - target).abs() < 1.0, "and is drawn at the left edge");
    // Walking from the new anchor measures the text there, not the text at column zero.
    while width.extend(&doc, std::time::Duration::from_secs(1)) {}
    assert!(width.is_complete());
    assert!((width.width() - 10_000.0 * advance).abs() < advance * STEP as f32);
}

#[test]
fn a_jump_inside_the_window_is_left_alone() {
    let doc = doc_of(&"a".repeat(STEP * 2));
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    while width.extend(&doc, std::time::Duration::from_secs(1)) {}
    assert!(!width.seek(&doc, 5.0, None), "inside the measured window");
}

#[test]
fn the_caret_is_where_the_window_lands() {
    let doc = doc_of(&"a".repeat(10_000));
    let mut width = RowWidth::new(0, doc.line_bytes(0), metrics());
    width.extend(&doc, std::time::Duration::from_millis(0));
    let advance = metrics().advance('a');
    // A caret column is exact, so the window must land on it, not on a rate estimate of it.
    assert!(width.seek(&doc, advance * 6_000.0, Some(6_321)));
    let (column, _, _) = width.start_for(advance * 6_000.0);
    assert_eq!(column, 6_321, "the column the caret named");
}

#[test]
fn a_table_belongs_to_one_row_and_one_size() {
    let width = RowWidth::new(3, 100, metrics());
    assert!(width.matches(3, 100, metrics()));
    assert!(!width.matches(4, 100, metrics()));
    assert!(!width.matches(3, 101, metrics()));
    assert!(!width.matches(3, 100, Metrics::estimate(SIZE + 2.0)));
}
