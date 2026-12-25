//! A click on a link follows the address, and a click next to one puts a caret instead.

use super::flow::Drawn;
use super::page::link_under;
use std::ops::Range;

fn run(source: Range<usize>, url: Option<&str>, x: f32) -> Drawn {
    Drawn {
        run: super::map::Run {
            text: String::new(),
            source,
            style: super::map::Style::Plain,
            url: url.map(str::to_owned),
            picture: None,
        },
        rect: egui::Rect::from_min_size(egui::pos2(x, 0.0), egui::vec2(20.0, 10.0)),
        block: 0,
        galley: None,
        cell: None,
    }
}

#[test]
fn a_click_on_a_link_follows_it() {
    let runs = vec![run(0..6, None, 0.0), run(6..12, Some("https://example.com"), 20.0)];
    assert_eq!(link_under(&runs, egui::pos2(25.0, 5.0)).as_deref(), Some("https://example.com"));
}

#[test]
fn a_click_beside_a_link_only_puts_a_caret() {
    let runs = vec![
        run(0..6, None, 0.0),
        run(6..12, Some("https://example.com"), 20.0),
        run(12..18, None, 40.0),
    ];
    assert_eq!(link_under(&runs, egui::pos2(5.0, 5.0)), None, "text before it is not the link");
    assert_eq!(link_under(&runs, egui::pos2(45.0, 5.0)), None, "text after it is not either");
}

#[test]
fn a_click_a_row_away_from_a_link_is_not_on_it() {
    let runs = vec![run(0..6, None, 0.0), run(6..12, Some("https://example.com"), 20.0)];
    assert_eq!(
        link_under(&runs, egui::pos2(25.0, 40.0)),
        None,
        "the same column several rows down used to be answered as the link"
    );
}

#[test]
fn the_edge_of_a_link_still_belongs_to_it() {
    let runs = vec![run(6..12, Some("https://example.com"), 20.0)];
    assert_eq!(
        link_under(&runs, egui::pos2(40.0, 10.0)).as_deref(),
        Some("https://example.com"),
        "a click on the last pixel of the link is still on it"
    );
}

/// A scroll moves the column the page is drawn in, and the rectangles kept from the last pass have
/// to go with it. Laying them out again is a page the reader waits for: it measured all 7 808 runs
/// of a 188 KB note to produce the same rectangles a few points lower.
#[test]
fn a_scrolled_page_carries_its_rectangles_along() {
    let mut page = super::page::Page::new();
    page.place(vec![run(0..6, None, 0.0)], "abcdef");
    assert!(!page.wants_layout(), "a page that was just placed is up to date");
    assert!(!page.moved_to(egui::pos2(40.0, 100.0)), "the first frame only records where it is");
    assert!(!page.moved_to(egui::pos2(40.0, 100.0)), "the same place has nothing to move");
    assert!(page.moved_to(egui::pos2(40.0, 60.0)), "a scroll moves the picture");
    let top = page.rects()[0].rect.top();
    assert_eq!(top, -40.0, "the rectangle went up with the column");
    assert!(!page.wants_layout(), "and the page was not laid out again to do it");
}
