//! The formatting commands, on the source text: what the toolbar and the chords do.

use crate::app::doc::Doc;
use crate::configure::markdown::format::{Format, apply, link_written};

/// `Doc` has no `text()` in non-test builds; the tests read the buffer through the editor.
fn text(doc: &Doc) -> String {
    doc.slice(0, doc.len())
}

/// A document with one caret, placed by hand.
fn doc_with(text: &str, caret: usize) -> Doc {
    let mut doc = Doc::new(text.to_owned());
    doc.move_caret(caret, false);
    doc
}

#[test]
fn bold_puts_the_marker_on_both_sides_and_keeps_the_text_selected() {
    let mut doc = doc_with("one two\n", 4);
    doc.move_caret(7, true);
    assert!(apply(&mut doc, Format::Bold, None));
    assert_eq!(text(&doc), "one **two**\n");
    // The selection still covers the word, so the reader's next keystroke replaces what they were
    // working on rather than appending after the closing marker.
    assert_eq!(doc.selection(), Some((6, 9)));
}

#[test]
fn an_empty_selection_still_writes_a_pair() {
    let mut doc = doc_with("ab\n", 2);
    assert!(apply(&mut doc, Format::Italic, None));
    assert_eq!(text(&doc), "ab**\n");
}

#[test]
fn a_heading_toggles_between_its_level_and_plain_text() {
    let mut doc = doc_with("title\ntext\n", 0);
    assert!(apply(&mut doc, Format::Heading(2), None));
    assert_eq!(text(&doc), "## title\ntext\n");
    assert!(apply(&mut doc, Format::Heading(2), None));
    assert_eq!(text(&doc), "title\ntext\n", "the same level takes the marker away again");

    assert!(apply(&mut doc, Format::Heading(1), None));
    assert_eq!(text(&doc), "# title\ntext\n");
    assert!(apply(&mut doc, Format::Heading(3), None));
    assert_eq!(text(&doc), "### title\ntext\n", "a different level replaces, not stacks");
}

#[test]
fn a_bullet_applies_to_every_line_the_selection_touches() {
    let mut doc = doc_with("a\nb\nc\n", 0);
    doc.move_caret(4, true);
    assert!(apply(&mut doc, Format::Bullet, None));
    assert_eq!(text(&doc), "- a\n- b\nc\n");
    assert!(apply(&mut doc, Format::Bullet, None));
    assert_eq!(text(&doc), "a\nb\nc\n", "again removes them, line by line");
}

#[test]
fn an_ordered_list_replaces_a_bullet_instead_of_stacking() {
    let mut doc = doc_with("- a\n", 0);
    assert!(apply(&mut doc, Format::Ordered, None));
    assert_eq!(text(&doc), "1. a\n");
    assert!(apply(&mut doc, Format::Ordered, None));
    assert_eq!(text(&doc), "a\n");
}

#[test]
fn a_link_wraps_the_selection_and_leaves_its_text_selected() {
    let mut doc = doc_with("see docs here\n", 4);
    doc.move_caret(8, true);
    assert!(apply(&mut doc, Format::Link, Some("https://example.com")));
    assert_eq!(text(&doc), "see [docs](https://example.com) here\n");
    assert_eq!(doc.selection(), Some((5, 9)));
}

#[test]
fn the_break_of_a_rewritten_line_survives() {
    let mut doc = doc_with("a\n\nb\n", 0);
    doc.move_caret(5, true);
    assert!(apply(&mut doc, Format::Bullet, None));
    assert_eq!(text(&doc), "- a\n- \n- b\n", "the empty line keeps its own break");
}

#[test]
fn a_table_lands_below_the_caret_line_with_its_header_filled_in() {
    let mut doc = doc_with("intro\n", 0);
    assert!(apply(&mut doc, Format::Table { rows: 2, cols: 2 }, None));
    assert_eq!(text(&doc), "intro\n| 列1 | 列2 |\n| --- | --- |\n|  |  |");
}

#[test]
fn a_table_on_the_last_line_starts_itself_on_a_new_line() {
    let mut doc = doc_with("intro", 0);
    assert!(apply(&mut doc, Format::Table { rows: 2, cols: 1 }, None));
    assert_eq!(text(&doc), "intro\n| 列1 |\n| --- |\n|  |");
}
#[test]
fn a_whole_line_selection_wraps_only_the_words() {
    let mut doc = doc_with("alpha\nbeta\n", 0);
    doc.move_caret(0, false);
    doc.move_caret(6, true);
    assert!(apply(&mut doc, Format::Bold, None));
    assert_eq!(text(&doc), "**alpha**\nbeta\n");
}
#[test]
fn the_link_dialog_writes_the_words_and_the_address() {
    // The dialog leaves the text field empty, so the selected words are what the link shows.
    let (written, words) = link_written("more", "", "https://example.com", 4).expect("written");
    assert_eq!(written, "[more](https://example.com)");
    // The words stay selected, so the reader can keep typing over them.
    assert_eq!(words, 5..9);
    let (written, _) = link_written("", "", "https://example.com", 0).expect("placeholder");
    assert!(written.starts_with('[') && written.ends_with("](https://example.com)"));
    assert!(link_written("more", "more", "   ", 4).is_none(), "an empty address writes nothing");
}
