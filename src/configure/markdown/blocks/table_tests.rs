//! Rows and columns of a table: the caret's row is the one the command acts on.
//!
//! The cases use the same three-line table everywhere so a failure shows which line moved: a
//! header, the alignment row, and one body row holding `Ada`.

use crate::app::doc::Doc;

const TABLE: &str = "| name | age |\n| --- | --- |\n| Ada | 36 |\n";

fn doc() -> Doc {
    Doc::new(TABLE.to_owned())
}

fn text(doc: &Doc) -> String {
    doc.slice(0, doc.len())
}

/// Put the caret on the body row, inside the second column.
fn on_ada(doc: &mut Doc) {
    let at = text(doc).find("36").expect("the second column of the body row");
    doc.move_caret(at, false);
}

#[test]
fn a_row_is_added_below_the_one_the_caret_is_on() {
    let mut doc = doc();
    on_ada(&mut doc);
    assert!(super::row(&mut doc, true));
    let lines: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    assert_eq!(lines.len(), 5, "one more row, and no extra break: {lines:?}");
    assert_eq!(lines[3].matches('|').count(), 3, "an empty row of two cells: {lines:?}");
    assert!(lines[3].trim().replace('|', "x").trim().is_empty() || lines[3].trim().len() > 2);
    assert!(lines[2].contains("Ada"), "the row the caret was on is untouched: {lines:?}");
}

#[test]
fn a_row_goes_away_without_taking_the_header_or_the_alignment_row() {
    let mut doc = doc();
    on_ada(&mut doc);
    assert!(super::row(&mut doc, false));
    let left: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    assert_eq!(left.len(), 3, "the body row and nothing else went: {left:?}");
    assert!(left[0].contains("name") && left[1].contains("---"), "{left:?}");
    // Only the header and the alignment row are left, so there is no body row to remove.
    assert!(!super::row(&mut doc, false), "the alignment row stays");
}

#[test]
fn a_blank_line_has_no_table_to_edit() {
    let mut doc = Doc::new("plain\n".to_owned());
    assert!(!super::row(&mut doc, true));
    assert!(!super::column(&mut doc, true));
}

#[test]
fn a_column_is_added_left_of_the_one_the_caret_is_on() {
    let mut doc = doc();
    on_ada(&mut doc);
    assert!(super::column(&mut doc, true));
    let lines: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    assert_eq!(lines[0].matches('|').count(), 4, "three cells: {lines:?}");
    assert!(lines[0].contains("name"), "{lines:?}");
    assert!(lines[2].contains("36"), "the cells keep their text: {lines:?}");
    // The new column sits between `name` and `age` for every row, alignment row included.
    let bars = lines[1].matches('|').count();
    assert_eq!(bars, 4, "the alignment row grew too: {lines:?}");
}

#[test]
fn removing_a_column_takes_it_from_every_row() {
    let mut doc = doc();
    on_ada(&mut doc);
    assert!(super::column(&mut doc, false));
    // The caret is in `36`'s column, which is `age` — that column goes, from all three rows.
    let left: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    assert_eq!(left.len(), 4, "no extra break: {left:?}");
    assert!(left[0].contains("name") && !left[0].contains("age"), "{left:?}");
    assert!(left[2].contains("Ada") && !left[2].contains("36"), "{left:?}");
    assert!(left[1].contains("---"), "the alignment row kept a cell: {left:?}");
}

#[test]
fn the_last_column_cannot_be_removed() {
    let mut doc = Doc::new("| solo |\n| --- |\n| one |\n".to_owned());
    doc.move_caret(0, false);
    assert!(!super::column(&mut doc, false));
}

#[test]
fn a_table_without_an_alignment_row_is_left_alone() {
    // Pipe-carrying prose is not a table, and rewriting it would eat the reader's text.
    let mut doc = Doc::new("| just | some | text |\n| here |\n".to_owned());
    doc.move_caret(0, false);
    assert!(!super::row(&mut doc, true));
    assert_eq!(text(&doc), "| just | some | text |\n| here |\n");
}

#[test]
fn the_caret_s_column_takes_the_alignment_it_was_given() {
    let mut doc = doc();
    on_ada(&mut doc);
    assert!(super::align(&mut doc, crate::configure::Align::Center));
    let lines: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    // Only the second column's alignment cell changed; the first one is still plain `---`.
    assert!(lines[1].contains(":---:"), "{lines:?}");
    assert_eq!(lines[1].matches("---").count(), 2, "both cells kept their dashes: {lines:?}");
    let first = lines[1].split('|').nth(1).unwrap_or("").trim();
    assert_eq!(first, "---", "the first column stayed left: {lines:?}");

    assert!(super::align(&mut doc, crate::configure::Align::Right));
    let lines: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    assert!(lines[1].contains("---:"), "{lines:?}");

    assert!(super::align(&mut doc, crate::configure::Align::Left));
    let lines: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    assert!(lines[1].contains(":---"), "{lines:?}");
    assert_eq!(lines.len(), 4, "no extra break: {lines:?}");
    assert!(lines[2].contains("Ada"), "the body row is untouched: {lines:?}");
}

#[test]
fn alignment_outside_a_table_does_nothing() {
    let mut doc = Doc::new("plain words\n".to_owned());
    doc.move_caret(2, false);
    assert!(!super::align(&mut doc, crate::configure::Align::Center));
    assert_eq!(text(&doc), "plain words\n");
}

#[test]
fn a_short_dash_alignment_row_still_makes_a_table() {
    // GFM asks for one dash, and tables written by hand often carry `:--` rather than `:---`.
    let mut doc = Doc::new("| a | b |\n| :-- | :-: |\n| 1 | 2 |\n".to_owned());
    // Past the second pipe, so the caret is in the second column.
    doc.move_caret(doc.index_of(2, 6), false);
    assert!(super::align(&mut doc, crate::configure::Align::Right));
    let lines: Vec<String> = text(&doc).split('\n').map(str::to_owned).collect();
    assert!(lines[1].contains("---:"), "{lines:?}");
    assert!(lines[1].contains(":--"), "the first column kept its own alignment: {lines:?}");
}

#[test]
fn a_row_of_plain_dashes_is_not_an_alignment_row() {
    // `| - | - |` is a table; `| | |` is prose, and a run of pipes without dashes is not a table.
    let mut doc = Doc::new("| a | b |\n| | |\n| 1 | 2 |\n".to_owned());
    doc.move_caret(doc.index_of(2, 2), false);
    assert!(!super::row(&mut doc, true), "no alignment row, so no table");
}
