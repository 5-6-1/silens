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
    assert!(caret.range().is_empty());
    assert!(visible(source, caret.range(), &runs).is_empty());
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

/// A point inside a run lands on the character under it, in the file.
#[test]
fn a_click_lands_on_the_byte_it_points_at() {
    let source = "plain **bold** tail\n";
    let runs = runs();
    let run = runs.into_iter().find(|run| run.text.contains("bold")).expect("the bold run");
    // `bold` starts at byte 8 in the file; ask for its third character.
    assert_eq!(super::byte_of_char(source, &run, 2), Some(10));
    assert_eq!(super::byte_of_char(source, &run, 4), Some(12), "one past the word");
}

/// The smallest rectangle wins, so a word inside a paragraph answers before the paragraph does.
#[test]
fn a_point_inside_two_runs_uses_the_smaller_one() {
    let source = "plain **bold** tail\n";
    let drawn: Vec<crate::configure::markdown::flow::Drawn> = runs()
        .into_iter()
        .map(|run| {
            let width = run.text.chars().count() as f32 * 8.0;
            let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(width, 20.0));
            crate::configure::markdown::flow::Drawn {
                run,
                rect,
                block: 0,
                galley: None,
                cell: None,
            }
        })
        .collect();
    let point = egui::pos2(3.0, 10.0);
    let bold = drawn.iter().find(|run| run.run.text.contains("bold")).expect("the bold run");
    let offset = crate::configure::markdown::caret::near(&drawn, source, point);
    assert_eq!(offset, Some(bold.run.source.start), "the smaller rectangle answers first");
}
