//! Finding and chapter marks on the page: the two questions that used to be answered by a library
//! which no longer draws this page.

use super::*;
use crate::configure::markdown_outline::chapter_index;

fn drawn(source: std::ops::Range<usize>, rect: egui::Rect) -> flow::Drawn {
    flow::Drawn {
        run: map::Run {
            text: String::new(),
            source,
            style: map::Style::Plain,
            url: None,
            picture: None,
        },
        rect,
        block: 0,
        galley: None,
        cell: None,
    }
}

fn line(y: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(0.0, y), egui::vec2(100.0, 12.0))
}

#[test]
fn a_search_finds_every_match_and_walks_them_without_leaving_the_list() {
    let mut nav = Navigation::default();
    assert!(nav.search("第一段正文\n\n第二段正文\n\n第三段正文\n", "正文"), "a new search");
    assert!(nav.found(), "three paragraphs, three matches");
    nav.advance(1);
    nav.advance(1);
    nav.advance(1);
    assert!(nav.found(), "walking past the last match comes back to the first");
}

#[test]
fn a_search_that_finds_nothing_has_nothing_to_step_through() {
    let mut nav = Navigation::default();
    assert!(!nav.search("# 标题\n\n正文", "缺席"), "a search with no match has nowhere to go");
    nav.advance(1);
    assert!(!nav.found());
    assert!(nav.match_offset(&[]).is_none(), "nothing to scroll to");
}

#[test]
fn the_band_of_the_reader_s_match_is_marked_as_the_current_one() {
    let mut nav = Navigation::default();
    nav.search("alpha beta alpha", "alpha");
    let runs = vec![drawn(0..5, line(0.0)), drawn(6..10, line(0.0)), drawn(11..16, line(0.0))];
    let bands = nav.bands(&runs);
    assert_eq!(bands.len(), 2, "two matches on the page");
    assert!(bands[0].1, "the first match is where the reader is");
    assert!(!bands[1].1, "the second one is only a mark");
    nav.advance(1);
    let bands = nav.bands(&runs);
    assert!(!bands[0].1 && bands[1].1, "Enter moved the mark");
}

#[test]
fn a_match_is_converted_to_a_page_offset_through_the_frame_it_was_drawn_in() {
    let mut nav = Navigation::default();
    nav.record(&[], &[], egui::pos2(100.0, 40.0));
    nav.scrolled(120.0);
    nav.search("alpha", "alpha");
    // The run was drawn 60 points below the content top, and the page is 120 down already.
    let runs = vec![drawn(0..5, line(160.0))];
    let offset = nav.match_offset(&runs).expect("the match is on the page");
    assert_eq!(offset, 240.0, "40 of origin, 120 of scroll, 80 of its own y");
}

#[test]
fn the_current_chapter_is_the_last_heading_above_the_viewport() {
    let ys = [10.0, 50.0, 90.0];
    // Before anything has scrolled the document title is the chapter, not "none".
    assert_eq!(chapter_index(&ys, 0.0), Some(0));
    assert_eq!(chapter_index(&ys, 49.0), Some(0));
    // Crossing a heading switches the mark exactly at its position.
    assert_eq!(chapter_index(&ys, 50.0), Some(1));
    assert_eq!(chapter_index(&ys, 89.0), Some(1));
    assert_eq!(chapter_index(&ys, 90.0), Some(2));
    assert_eq!(chapter_index(&ys, 10_000.0), Some(2), "the last chapter sticks");
    // A heading whose position is not known yet can never be current.
    assert_eq!(chapter_index(&[f32::MAX, 40.0], 60.0), Some(1));
    assert_eq!(chapter_index(&[], 0.0), None);
}

#[test]
fn a_byte_told_to_the_navigation_comes_back_as_where_it_was_drawn() {
    let mut nav = Navigation::default();
    nav.record(&[], &[], egui::pos2(100.0, 40.0));
    nav.scrolled(120.0);
    // Three runs: the first two lines of a paragraph, then the one after the blank line.
    let runs = vec![drawn(0..5, line(40.0)), drawn(6..11, line(60.0)), drawn(20..25, line(200.0))];
    assert_eq!(
        nav.offset_of_byte(&runs, 0),
        Some(120.0),
        "40 of origin, 120 of scroll, none of its own"
    );
    // A byte in the middle of a run belongs to that run: only a block has a rectangle.
    assert_eq!(nav.offset_of_byte(&runs, 8), Some(140.0), "the run holding it is the second line");
    assert_eq!(nav.offset_of_byte(&runs, 22), Some(280.0), "the third block is 160 below the top");
    assert_eq!(
        nav.offset_of_byte(&runs, 1_000),
        Some(280.0),
        "a byte past the end keeps the last run"
    );
    assert_eq!(nav.offset_of_byte(&[], 0), None, "a page with nothing drawn has nowhere to go");
}
