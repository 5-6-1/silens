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
