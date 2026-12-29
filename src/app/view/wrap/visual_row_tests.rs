//! The shared row window: multibyte text, wrapping, folding and cache identity.

use super::*;
use crate::app::edit::folds::Folds;
use crate::app::wrap_map::WrapMap;

fn metrics() -> Metrics {
    Metrics { narrow: 5.0, wide: 10.0 }
}

fn layout(doc: &Doc, wrap: Option<&WrapMap>) -> VisualLayout {
    VisualLayout::new(doc, wrap, metrics(), usize::MAX)
}

fn wrapped_doc(text: &str, usable: f32) -> (Doc, WrapMap) {
    let doc = Doc::new(text.to_owned());
    let mut map = WrapMap::new(usable, metrics(), doc.line_count());
    map.extend(&doc, 8);
    (doc, map)
}

#[test]
fn wrapped_windows_partition_multibyte_text_without_breaking_characters() {
    let text = "ab中文字cd🙂e 下一行abc";
    let usable = 22.0;
    let (doc, map) = wrapped_doc(text, usable);
    let starts = super::super::wrap::chunk_starts(text, usable, metrics());
    assert!(starts.len() > 2, "the fixture has to wrap more than once: {starts:?}");
    assert_eq!(map.total(), starts.len(), "wrapping and its cached map agree");
    let layout = layout(&doc, Some(&map));
    let mut joined = String::new();
    for chunk in 0..starts.len() {
        let cells = layout.cells(text, chunk);
        assert_eq!(cells.first.get(), starts[chunk]);
        assert_eq!(cells.end.get(), starts.get(chunk + 1).copied().unwrap_or(text.chars().count()));
        let piece = cells.slice(text);
        assert_eq!(piece.chars().count(), cells.end.get() - cells.first.get());
        assert_eq!(&text[cells.bytes.clone()], piece);
        joined.push_str(piece);
    }
    assert_eq!(joined, text, "every character is painted exactly once");
}

#[test]
fn an_unwrapped_window_stops_after_cells_not_bytes() {
    let doc = Doc::new("a中é🙂b".to_owned());
    let layout = VisualLayout::new(&doc, None, metrics(), 3);
    let cells = layout.cells("a中é🙂b", 0);
    assert_eq!((cells.first.get(), cells.end.get()), (0, 3));
    assert_eq!(cells.slice("a中é🙂b"), "a中é");
    assert_eq!(cells.bytes, 0..6, "one ASCII, one three-byte and one two-byte char");
    let capped = VisualLayout::new(&doc, None, metrics(), 4);
    assert_eq!(capped.cells("a中é🙂b", 0).slice("a中é🙂b"), "a中é🙂");
}

#[test]
fn a_visual_line_resolves_through_wrap_and_carries_its_cells() {
    let text = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMN";
    let usable = 45.0;
    let (doc, map) = wrapped_doc(text, usable);
    let starts = super::super::wrap::chunk_starts(text, usable, metrics());
    assert!(starts.len() > 1);
    let layout = layout(&doc, Some(&map));
    for (chunk, first) in starts.iter().enumerate() {
        let visual = Visual::of(chunk);
        let line = layout.at(Mapping::new(Some(&map), None), visual, text);
        assert_eq!(line.visual, visual);
        assert_eq!(line.row, Row::ZERO);
        assert_eq!(line.chunk, chunk);
        assert_eq!(line.cells.first.get(), *first);
        assert_eq!(line.text.chars().count(), line.cells.end.get() - line.cells.first.get());
    }
}

#[test]
fn a_column_finds_the_same_chunk_as_its_visual_line() {
    let text = "ab中文字cd🙂e 下一行abc";
    let (doc, map) = wrapped_doc(text, 22.0);
    let layout = layout(&doc, Some(&map));
    for column in 0..=text.chars().count() {
        let (chunk, cells) = layout.chunk_at(text, column);
        let line = layout.at(Mapping::new(Some(&map), None), Visual::of(chunk), text);
        assert_eq!(cells, line.cells);
        assert!(cells.first.get() <= column, "{column} falls inside its chunk");
    }
}

#[test]
fn a_fold_moves_a_visual_line_to_its_next_visible_row() {
    let doc = Doc::new("aa\nbbb\ncccc\nddd".to_owned());
    let mut folds = Folds::default();
    folds.fold(0, 3);
    assert_eq!(folds.hidden_total(), 2);
    let layout = layout(&doc, None);
    let mapping = Mapping::new(None, Some(&folds));
    let line = layout.at(mapping, Visual::of(1), "ddd");
    assert_eq!(line.row.get(), 3);
    assert_eq!(line.visual.get(), 1);
    assert_eq!(line.chunk, 0);
    assert_eq!(line.text, "ddd");
    assert_eq!(line.cells.bytes, 0..3);
}

#[test]
fn folded_rows_carry_their_wrapped_chunks_into_the_visible_sequence() {
    let first = "abcdefghijkl";
    let doc = Doc::new(format!("{first}\nbbbbbbbbbb\ncccccccccc\ndddddddddd"));
    let usable = 30.0;
    let metrics = metrics();
    let mut map = WrapMap::new(usable, metrics, doc.line_count());
    map.extend(&doc, 8);
    let mut folds = Folds::default();
    folds.fold(0, 3);
    assert_eq!(folds.hidden_total(), 2);
    let layout = VisualLayout::new(&doc, Some(&map), metrics, usize::MAX);
    let mapping = Mapping::new(Some(&map), Some(&folds));
    let second = layout.at(mapping, Visual::of(1), first);
    assert_eq!((second.row.get(), second.chunk), (0, 1));
    assert_eq!(second.text, "ghijkl");
    let after = layout.at(mapping, Visual::of(2), "dddddddddd");
    assert_eq!((after.row.get(), after.chunk), (3, 0));
    assert_eq!(after.text, "dddddd");
}

#[test]
fn places_cover_the_visible_lines_once_and_keep_the_mapping_order() {
    let doc = Doc::new("abcdefghijkl\nbbbbbbbbbb\ncccccccccc\ndddddddddd".to_owned());
    let mut map = WrapMap::new(30.0, metrics(), doc.line_count());
    map.extend(&doc, 8);
    let mut folds = Folds::default();
    folds.fold(0, 3);
    let mapping = Mapping::new(Some(&map), Some(&folds));
    let layout = VisualLayout::new(&doc, Some(&map), metrics(), usize::MAX);
    let places: Vec<_> = layout.places(mapping, Visual::of(0), Visual::of(4)).collect();
    assert_eq!(
        places,
        vec![
            VisualPlace { visual: Visual::of(0), row: Row::of(0), chunk: 0 },
            VisualPlace { visual: Visual::of(1), row: Row::of(0), chunk: 1 },
            VisualPlace { visual: Visual::of(2), row: Row::of(3), chunk: 0 },
            VisualPlace { visual: Visual::of(3), row: Row::of(3), chunk: 1 },
        ],
        "hidden rows are skipped and a wrapped row keeps all its chunks"
    );
    let rows = ["abcdefghijkl", "bbbbbbbbbb", "cccccccccc", "dddddddddd"];
    for place in places {
        let text = rows[place.row.get()];
        let direct = layout.at(mapping, place.visual, text);
        let resolved = layout.at_place(place, text);
        assert_eq!(
            (direct.visual, direct.row, direct.chunk),
            (place.visual, place.row, place.chunk)
        );
        assert_eq!(resolved.cells, direct.cells);
        assert_eq!(resolved.text, direct.text);
        assert_eq!(mapping.resolve(place.visual), (place.row, place.chunk));
    }
}

#[test]
fn a_long_rows_step_boundary_is_where_its_cells_start() {
    // The fetched text starts at a long-row step boundary; columns are relative to that text.
    let tail = "qrstuvwxyz";
    let doc = Doc::new("0123456789abcdefghijklmnop".to_owned());
    let layout = VisualLayout::new(&doc, None, metrics(), 4);
    let cells = layout.cells(tail, 0);
    assert_eq!(cells.slice(tail), "qrst");
    assert_eq!(cells.first, Column::ZERO);
    assert_eq!(cells.bytes, 0..4);
}

#[test]
fn every_layout_input_invalidates_the_cache_key() {
    let text = "0123456789abcde";
    let (mut doc, map) = wrapped_doc(text, 30.0);
    let base = VisualLayout::new(&doc, Some(&map), metrics(), 64).key();
    let same = VisualLayout::new(&doc, Some(&map), metrics(), 64).key();
    assert_eq!(base, same, "an unchanged layout is reusable");
    let wider = WrapMap::new(40.0, metrics(), 1);
    assert_ne!(base, VisualLayout::new(&doc, Some(&wider), metrics(), 64).key());
    let other_metrics = Metrics { narrow: 6.0, wide: 10.0 };
    assert_ne!(base, VisualLayout::new(&doc, Some(&map), other_metrics, 64).key());
    assert_ne!(base, VisualLayout::new(&doc, Some(&map), metrics(), 65).key());
    assert_ne!(base, VisualLayout::new(&doc, None, metrics(), 64).key());
    let before = doc.revision();
    doc.insert("x");
    assert!(doc.revision() > before);
    let edited = VisualLayout::new(&doc, Some(&map), metrics(), 64).key();
    assert_ne!(base, edited, "an edit never reuses old cells");
}

#[test]
fn undo_redo_and_replace_also_move_the_revision() {
    let mut doc = Doc::new("abc".to_owned());
    let mut seen = doc.revision();
    for step in ["insert", "replace", "undo", "redo"] {
        match step {
            "insert" => doc.insert("x"),
            "replace" => {
                let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(0, 1, "中")]);
            }
            "undo" => assert!(doc.undo(), "there is an edit to undo"),
            "redo" => assert!(doc.redo(), "there is an edit to redo"),
            _ => unreachable!(),
        }
        assert!(doc.revision() > seen, "{step} must invalidate a layout");
        seen = doc.revision();
    }
}
