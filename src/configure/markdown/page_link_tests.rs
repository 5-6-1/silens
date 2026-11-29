//! A click on a link follows the address, and a click next to one puts a caret instead.

use super::flow::Drawn;
use super::page::link_at;
use std::ops::Range;

fn run(source: Range<usize>, url: Option<&str>) -> Drawn {
    Drawn {
        run: super::map::Run {
            text: String::new(),
            source,
            style: super::map::Style::Plain,
            url: url.map(str::to_owned),
            picture: None,
        },
        rect: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(20.0, 10.0)),
        block: 0,
        galley: None,
        cell: None,
    }
}

#[test]
fn a_click_inside_a_link_follows_it() {
    let runs = vec![run(0..6, None), run(6..12, Some("https://example.com")), run(12..18, None)];
    assert_eq!(link_at(&runs, 8).as_deref(), Some("https://example.com"));
}

#[test]
fn a_click_beside_a_link_only_puts_a_caret() {
    let runs = vec![run(0..6, None), run(6..12, Some("https://example.com")), run(12..18, None)];
    assert_eq!(link_at(&runs, 3), None, "text before the link is not the link");
    assert_eq!(link_at(&runs, 15), None, "text after it is not either");
}

#[test]
fn the_end_of_a_link_still_belongs_to_it() {
    let runs = vec![run(6..12, Some("https://example.com"))];
    assert_eq!(
        link_at(&runs, 12).as_deref(),
        Some("https://example.com"),
        "a caret that sits just after the last letter is still on the link"
    );
}

/// A scroll moves the column the page is drawn in, and the rectangles kept from the last pass are
/// where the text used to be. Reusing them is a page the reader cannot scroll: the offset moves
/// and the picture does not.
#[test]
fn a_scrolled_page_lays_itself_out_again() {
    let mut page = super::page::Page::new();
    assert!(!page.moved_to(egui::pos2(40.0, 100.0)), "the first frame only records where it is");
    assert!(!page.moved_to(egui::pos2(40.0, 100.0)), "the same place has nothing to redraw");
    assert!(page.moved_to(egui::pos2(40.0, 60.0)), "a scroll asks for a new projection");
}
