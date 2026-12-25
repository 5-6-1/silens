use super::literal_span;
use crate::configure::markdown::map::{self, Style};

fn styles(source: &str) -> Vec<Style> {
    map::blocks(source).into_iter().flat_map(|b| b.runs).map(|r| r.style).collect()
}

#[test]
fn a_leading_star_left_behind_still_paints_a_slanted_word() {
    // What a backspace out of `**a**` leaves: the parser reads the remaining `*` as emphasis.
    assert!(styles("*a**").contains(&Style::Italic), "the case the window is for");
}

#[test]
fn a_deletion_draws_its_line_as_written() {
    let source = "*a**";
    let mut blocks = map::blocks(source);
    literal_span(&mut blocks, source, 0..0);
    let left: Vec<Style> = blocks.iter().flat_map(|b| &b.runs).map(|r| r.style).collect();
    assert!(
        !left.contains(&Style::Italic),
        "the marks are on screen, so nothing is slanted: {left:?}"
    );
}

#[test]
fn a_deletion_leaves_another_line_rendered() {
    let source = "**bold**\n\n*after*";
    let mut blocks = map::blocks(source);
    literal_span(&mut blocks, source, 3..3);
    let second: Vec<Style> = blocks
        .iter()
        .filter(|b| b.source.start > 5)
        .flat_map(|b| &b.runs)
        .map(|r| r.style)
        .collect();
    assert_eq!(second, vec![Style::Italic], "the line below is untouched");
}

#[test]
fn the_backslash_of_a_written_break_stays_off_the_page() {
    // The reader pressed Enter at the end of a line: the source holds `abc\`, the page shows `abc`.
    let source = "abc\\\ndef";
    let mut blocks = map::blocks(source);
    literal_span(&mut blocks, source, 4..4);
    let texts: Vec<&str> = blocks.iter().flat_map(|b| &b.runs).map(|r| r.text.as_str()).collect();
    assert!(texts.contains(&"abc"), "the break is not a character: {texts:?}");
    assert!(!texts.iter().any(|text| text.ends_with('\\')), "no backslash on screen: {texts:?}");
}

#[test]
fn a_deletion_at_the_end_of_the_document_draws_only_its_own_block() {
    // Deleting the last character left an empty paragraph behind: nothing there to draw as
    // written, and asking again with the same empty block would never come back.
    let source = "abc\n";
    let mut blocks = map::blocks(source);
    literal_span(&mut blocks, source, 4..4);
    let texts: Vec<&str> = blocks.iter().flat_map(|b| &b.runs).map(|r| r.text.as_str()).collect();
    assert_eq!(texts.concat(), "abc", "the line is drawn once, not over and over: {texts:?}");
}

#[test]
fn a_window_inside_a_code_span_keeps_the_code_on_both_sides() {
    // The marks of every inline style are source bytes the reader never sees, so cutting a run in
    // half has to be done on its own text, not on the bytes of its range.
    let source = "`abc`";
    let mut blocks = map::blocks(source);
    literal_span(&mut blocks, source, 2..3);
    let runs: Vec<(String, Style)> =
        blocks.iter().flat_map(|b| &b.runs).map(|r| (r.text.clone(), r.style)).collect();
    assert_eq!(
        runs,
        vec![
            ("a".to_owned(), Style::Code),
            ("b".to_owned(), Style::Plain),
            ("c".to_owned(), Style::Code),
        ],
        "the code around the typed letter stays code"
    );
}

#[test]
fn a_deletion_on_the_second_line_leaves_the_first_one_rendered() {
    // A hard break makes two lines of one block; deleting a character on the second one must not
    // put the first one's marks back on screen.
    let source = "段落 **粗体**\\\n1\n";
    let mut blocks = map::blocks(source);
    let at = source.find('1').expect("the second line");
    literal_span(&mut blocks, source, at..at);
    let first: Vec<Style> =
        blocks[0].runs.iter().filter(|run| run.source.end <= at).map(|r| r.style).collect();
    assert!(first.contains(&Style::Bold), "the first line keeps its bold: {first:?}");
}

#[test]
fn a_deletion_does_not_reach_the_heading_below_it() {
    // The window used to be the whole line, so deleting inside a paragraph could pull the next
    // heading into it and show its `##`.
    let source = "段落一\n\n## 二级标题\n";
    let mut blocks = map::blocks(source);
    let end = source.find("\n\n").expect("the paragraph ends") + 1;
    literal_span(&mut blocks, source, end..end);
    let heading = blocks.iter().find(|b| b.source.start > 3).expect("the heading");
    assert!(
        !heading.runs.iter().any(|run| run.text.contains('#')),
        "the heading keeps its hashes to itself: {:?}",
        heading.runs.iter().map(|run| &run.text).collect::<Vec<_>>()
    );
}
