//! What a find on the page has to answer: the bytes of every match, and the band it occupies.

use std::ops::Range;

use super::*;

fn hits_text(source: &str, query: &str) -> Vec<Range<usize>> {
    hits(source, query)
}

#[test]
fn a_query_finds_every_place_it_appears() {
    let source = "无序一\n无序二\n无序三";
    let found = hits_text(source, "无序");
    assert_eq!(found.len(), 3, "three items, three matches: {found:?}");
    assert_eq!(&source[found[1].clone()], "无序", "the second match is the second item");
}

#[test]
fn an_ascii_query_ignores_case_but_keeps_its_offsets() {
    let source = "let Value = value;";
    let found = hits_text(source, "value");
    assert_eq!(found.len(), 2, "both spellings: {found:?}");
    assert_eq!(&source[found[0].clone()], "Value");
    assert_eq!(&source[found[1].clone()], "value");
}

#[test]
fn a_query_that_is_not_there_finds_nothing() {
    assert!(hits_text("# 标题\n\n正文", "缺席").is_empty());
    assert!(hits_text("abc", "").is_empty(), "an empty query is not a match everywhere");
    assert!(hits_text("ab", "abc").is_empty(), "a longer query cannot fit");
}

#[test]
fn matches_do_not_overlap_each_other() {
    let found = hits_text("aaaa", "aa");
    assert_eq!(found, vec![0..2, 2..4], "the scan resumes after each match");
}

fn drawn(source: Range<usize>, rect: egui::Rect) -> Drawn {
    Drawn {
        run: super::super::map::Run {
            text: String::new(),
            source,
            style: super::super::map::Style::Plain,
            url: None,
            picture: None,
        },
        rect,
        block: 0,
        galley: None,
        cell: None,
    }
}

#[test]
fn a_band_covers_every_run_the_match_was_drawn_in() {
    let runs = vec![
        drawn(0..4, egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(20.0, 10.0))),
        drawn(4..8, egui::Rect::from_min_size(egui::pos2(20.0, 0.0), egui::vec2(20.0, 10.0))),
        drawn(8..12, egui::Rect::from_min_size(egui::pos2(40.0, 0.0), egui::vec2(20.0, 10.0))),
    ];
    let band = band(&runs, &(2..10)).expect("a match over two runs has a band");
    assert_eq!(band.min.x, 0.0, "from the first run it touches");
    assert_eq!(band.max.x, 60.0, "to the end of the last one");
}

#[test]
fn a_match_that_was_not_drawn_has_no_band() {
    let runs =
        vec![drawn(0..4, egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(20.0, 10.0)))];
    assert!(band(&runs, &(4..8)).is_none(), "past the end of what is on the page");
}
