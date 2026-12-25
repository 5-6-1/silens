//! The mapping layer's own cases: what the page shows, and which source bytes it came from.
//!
//! Every case here is written the way the rule is stated in `map`: a run's range covers
//! only the characters the reader sees, so a click in the middle of a word lands in that word and
//! never on a marker.

use crate::configure::markdown::map::{Kind, Style, blocks, caret_at};

/// The runs of the first block of a document, as `(text, source start, source end)`.
fn runs(text: &str, index: usize) -> Vec<(String, usize, usize)> {
    blocks(text)[index]
        .runs
        .iter()
        .map(|run| (run.text.clone(), run.source.start, run.source.end))
        .collect()
}

#[test]
fn a_bold_word_maps_to_its_letters_and_not_to_its_markers() {
    let text = "see **bold** here\n";
    assert_eq!(
        runs(text, 0),
        vec![("see ".to_owned(), 0, 4), ("bold".to_owned(), 6, 10), (" here".to_owned(), 12, 17),]
    );
    // A click after the word's second character is inside `bold`, not at an asterisk.
    let block = &blocks(text)[0];
    assert_eq!(block.source_at(6), 8, "two characters into the run");
    assert_eq!(text.as_bytes()[block.source_at(6)] as char, 'l');
}

#[test]
fn a_code_span_loses_its_backticks() {
    let text = "run `cargo test` now\n";
    let block = &blocks(text)[0];
    let code = block.runs.iter().find(|run| run.text == "cargo test").expect("the span");
    assert_eq!(&text[code.source.clone()], "cargo test");
}

#[test]
fn a_table_cell_maps_inside_its_cell() {
    let text = "| name | age |\n| --- | --- |\n| Ada | 36 |\n";
    let found = blocks(text);
    let cells: Vec<&str> = found
        .iter()
        .filter(|block| block.kind == Kind::TableCell)
        .flat_map(|block| block.runs.iter().map(|run| run.text.as_str()))
        .collect();
    assert_eq!(cells, vec!["name", "age", "Ada", "36"]);
    let ada = found
        .iter()
        .find(|block| block.kind == Kind::TableCell && block.text() == "Ada")
        .expect("the cell");
    // The cell block spans the pipes; the *run* is the word, so the second character of the block
    // is the word's second byte.
    let start = text.find("Ada").expect("the word in the source");
    let run = ada.runs.iter().find(|run| run.text == "Ada").expect("the cell's word");
    assert_eq!(run.source, start..start + 3);
    assert_eq!(ada.source_at(1), start + 1);
}

#[test]
fn a_heading_keeps_its_level_and_its_words() {
    let text = "## Title\ntext\n";
    let found = blocks(text);
    assert_eq!(found[0].kind, Kind::Heading(2));
    assert_eq!(&text[found[0].runs[0].source.clone()], "Title");
    assert_eq!(found[1].kind, Kind::Paragraph);
}

#[test]
fn a_position_past_the_words_stays_at_the_end_of_the_block() {
    let text = "one two\n";
    let block = &blocks(text)[0];
    assert_eq!(block.source_at(99), 7, "the end of `one two`");
}

#[test]
fn a_click_resolves_through_the_block_index() {
    let text = "alpha\n\nbeta\n";
    let found = blocks(text);
    assert_eq!(caret_at(&found, 1, 0), Some(7), "the first letter of `beta`");
    assert_eq!(caret_at(&found, 9, 0), None, "no such block");
}

#[test]
fn an_empty_paragraph_has_nothing_to_click() {
    // A document of blank lines draws nothing, so it offers no blocks.
    assert!(blocks("\n\n\n").is_empty());
}

#[test]
fn emphasis_travels_with_the_run_it_styles() {
    let text = "a **bold** and *it* plus ~~gone~~ end\n";
    let block = &blocks(text)[0];
    let styled: Vec<(String, Style)> =
        block.runs.iter().map(|run| (run.text.clone(), run.style)).collect();
    assert_eq!(
        styled,
        vec![
            ("a ".to_owned(), Style::Plain),
            ("bold".to_owned(), Style::Bold),
            (" and ".to_owned(), Style::Plain),
            ("it".to_owned(), Style::Italic),
            (" plus ".to_owned(), Style::Plain),
            ("gone".to_owned(), Style::Strike),
            (" end".to_owned(), Style::Plain),
        ]
    );
    // Both markers on one word: the run is bold and slanted, not one of the two.
    let nested = blocks("**bold with *slanted* inside**\n");
    let styles: Vec<Style> = nested[0].runs.iter().map(|run| run.style).collect();
    assert!(styles.contains(&Style::Bold) && styles.contains(&Style::BoldItalic));
}

#[test]
fn a_link_carries_its_address_and_its_words_still_map() {
    let text = "see [docs](https://example.com) now\n";
    let block = &blocks(text)[0];
    let link = block.runs.iter().find(|run| run.text == "docs").expect("the link's word");
    assert_eq!(link.url.as_deref(), Some("https://example.com"));
    assert_eq!(&text[link.source.clone()], "docs", "the word, not the brackets");
    assert_eq!(block.runs[0].url, None, "the plain text stays plain");
}

#[test]
fn a_task_item_remembers_its_box() {
    let text = "- [x] done\n- [ ] todo\n- plain\n";
    let found = blocks(text);
    let tasks: Vec<Option<bool>> =
        found.iter().filter(|block| block.kind == Kind::Item).map(|block| block.task).collect();
    assert_eq!(tasks, vec![Some(true), Some(false), None]);
    // The box is drawn, so the first character of an item's text is still its own word.
    let item = found.iter().find(|block| block.task == Some(true)).expect("the checked item");
    assert_eq!(&text[item.runs[0].source.clone()], "done");
}

#[test]
fn a_list_item_keeps_its_number_and_its_nesting() {
    let found = blocks("- one\n- two\n  - nested\n\n3. three\n4. four\n");
    let items: Vec<_> = found.iter().filter_map(|block| block.list.as_ref()).collect();
    let markers: Vec<&str> = items.iter().map(|item| item.marker.as_str()).collect();
    assert_eq!(markers, vec!["• ", "• ", "◦ ", "3. ", "4. "]);
    assert_eq!(items[2].indent, 2, "the nested item keeps its source indentation");
}

#[test]
fn a_table_remembers_which_row_each_cell_is_in() {
    let text = "| name | age |\n| --- | --- |\n| Ada | 36 |\n| Bo | 7 |\n";
    let rows: Vec<usize> = blocks(text)
        .iter()
        .filter(|block| block.kind == Kind::TableCell)
        .map(|block| block.row)
        .collect();
    // Three cells' worth of lines: the header row, then two body rows. The alignment row has no
    // cells of its own.
    assert_eq!(rows, vec![1, 1, 2, 2, 3, 3]);
    assert!(blocks("plain\n")[0].row == 0, "a paragraph belongs to no row");
}

#[test]
fn an_image_keeps_its_url_and_maps_to_its_alt_text() {
    let text = "see ![the picture](image.png) here\n";
    let blocks = blocks(text);
    let run = blocks
        .iter()
        .flat_map(|block| block.runs.iter())
        .find(|run| run.text == "the picture")
        .expect("the alt text is a run");
    assert_eq!(run.url.as_deref(), Some("image.png"), "the URL stays on the alt run");
    assert_eq!(&text[run.source.clone()], "the picture", "only the reader's text claims bytes");
    let picture = run.picture.clone().expect("the picture's own bytes");
    assert_eq!(
        &text[picture], "![the picture](image.png)",
        "the whole construct is reachable, so its path can be changed too"
    );
}

#[test]
fn a_loose_item_keeps_its_marker_on_its_own_text() {
    // A blank line makes the list loose: the item's text then arrives as a paragraph of its own.
    let text = "1. one\n\n- two\n\n- three\n";
    let blocks = blocks(text);
    for wanted in ["two", "three"] {
        let block = blocks
            .iter()
            .find(|block| block.runs.iter().any(|run| run.text == wanted))
            .expect("the item's text is a block");
        let list = block.list.as_ref().expect("the item still knows its marker");
        assert_eq!(list.marker, "• ", "{wanted} keeps its dot");
        assert!(block.runs.iter().all(|run| !run.text.is_empty()), "the text is not empty");
    }
}

#[test]
fn an_empty_bullet_keeps_its_line_and_its_marker() {
    // The marker is the file's own: the page draws a dot rather than the `-` it was written with,
    // and the line keeps its height so a caret can stand on it.
    let blocks = blocks("- \n");
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].kind, Kind::Item);
    assert_eq!(blocks[0].list.as_ref().expect("the item knows its marker").marker, "• ");
    assert!(blocks[0].runs.is_empty(), "there is no text to draw");
}

#[test]
fn an_empty_ordered_item_keeps_its_number() {
    let blocks = blocks("1. \n");
    assert_eq!(blocks[0].kind, Kind::Item);
    assert_eq!(blocks[0].list.as_ref().expect("a marker").marker, "1. ");
}

#[test]
fn an_empty_task_keeps_its_box() {
    // `- [ ]` left with no text is still a task: a box beside the `-[ ]` it was written from would
    // say the line is both at once, so the page draws only the box.
    let blocks = blocks("- [ ] \n");
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].kind, Kind::Item);
    assert_eq!(blocks[0].task, Some(false));
    assert_eq!(blocks[0].list.as_ref().expect("a marker").marker, "☐ ");
}

#[test]
fn a_checked_task_with_no_text_keeps_its_box_checked() {
    let blocks = blocks("- [x] \n");
    assert_eq!(blocks[0].task, Some(true));
    assert_eq!(blocks[0].list.as_ref().expect("a marker").marker, "☑ ");
}

#[test]
fn an_empty_item_between_two_full_ones_stays_in_order() {
    let blocks = blocks("- a\n- \n- b\n");
    assert_eq!(blocks.len(), 3);
    let markers: Vec<&str> = blocks
        .iter()
        .filter_map(|block| block.list.as_ref().map(|list| list.marker.as_str()))
        .collect();
    assert_eq!(markers, ["• ", "• ", "• "]);
}
