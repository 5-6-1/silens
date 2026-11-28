use super::{Page, offset_at, picture_at, selection_is_current};
use crate::configure::markdown::caret;
use crate::configure::markdown::flow;
use crate::configure::markdown::map;

fn page(source: &str) -> Vec<flow::Drawn> {
    let blocks = map::blocks(source);
    let ctx = egui::Context::default();
    let mut drawn = Vec::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        drawn = flow::drawn(
            ui.ctx(),
            &blocks,
            600.0,
            egui::FontFamily::Proportional,
            egui::pos2(10.0, 5.0),
            13.0,
        );
    });
    drawn
}

/// A click on the page answers with the byte it points at, so the cursor lives in the file.
#[test]
fn a_click_on_the_page_lands_on_a_byte_of_the_file() {
    let source = "plain **bold** tail\n";
    let drawn = page(source);
    let run = drawn.iter().find(|run| run.run.text.contains("bold")).expect("the bold run");
    let point = egui::pos2(run.rect.min.x + 4.0, run.rect.center().y);
    let at = offset_at(source, &drawn, point).expect("a point over text answers");
    let bold = source.find("bold").expect("the word");
    assert!(at >= bold && at <= bold + 4, "{at} is inside the word at {bold}");
}

/// A point past the last line still lands on the last line, the way a text editor does it.
#[test]
fn a_click_below_the_page_lands_on_the_last_line() {
    let source = "one\n\ntwo\n";
    let drawn = page(source);
    let at = caret::near(&drawn, source, egui::pos2(10.0, 10_000.0)).expect("the last line");
    assert!(at >= source.find("two").expect("the word"), "{at} is on the last line");
}

/// A selection paints the runs it covers, and the caret sits at its head.
#[test]
fn a_selection_paints_its_runs_and_its_caret() {
    let source = "plain **bold** tail\n";
    let drawn = page(source);
    let bold = source.find("bold").expect("the word");
    let selection = bold..bold + 4;
    let filled = caret::bands(&drawn, source, selection.clone());
    assert_eq!(filled.len(), 1, "one line, one band: {filled:?}");
    assert!(filled[0].width() > 0.0);
    let head = caret::caret(&drawn, source, selection.end).expect("a caret at the head");
    assert!(head.width() > 0.0 && head.height() > 0.0);
}

/// A caret at the very start of a word still has somewhere to be drawn.
#[test]
fn a_caret_at_the_start_of_a_run_is_placed() {
    let source = "alpha beta\n";
    let drawn = page(source);
    let at = source.find("beta").expect("the word");
    let head = caret::caret(&drawn, source, at).expect("a caret at the start of a run");
    assert!(head.min.x >= 0.0);
}

/// Typing changes the file, not the picture: nothing is projected again until asked.
#[test]
fn a_typed_change_keeps_the_picture_until_a_refresh() {
    let mut page = Page::new();
    page.shown = "one\ntwo\n".to_owned();
    assert!(page.stale("one\ntwo three\n"), "the file moved on");
    page.refresh();
    assert!(page.asked, "a refresh is a request for a new projection");
}

/// A page that was never laid out counts as stale, so the first frame always projects.
#[test]
fn a_page_that_never_painted_is_stale() {
    assert!(Page::new().stale("anything\n"));
}

/// The page admits it is behind only while the reader is still typing in it.
#[test]
fn a_stale_picture_says_so_while_the_reader_types() {
    let mut page = Page::new();
    page.shown = "one\n".to_owned();
    page.typing.focused = true;
    assert_eq!(page.marker("one two\n"), Some("未刷新"));
    page.typing.focused = false;
    assert_eq!(page.marker("one two\n"), None, "leaving the page reprojects it");
    assert_eq!(page.marker("one\n"), None, "a picture that matches says nothing");
}

#[test]
fn a_painted_picture_selects_its_whole_markdown_construct() {
    let source = "![alt](pic.png)\n";
    let span = 0..15;
    let run = map::Run {
        text: source[..15].to_owned(),
        source: span.clone(),
        style: map::Style::Plain,
        url: Some("pic.png".into()),
        picture: Some(span.clone()),
    };
    let drawn = flow::Drawn {
        run,
        rect: egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(120.0, 80.0)),
        block: 0,
        galley: None,
        cell: None,
    };
    let point = egui::pos2(50.0, 50.0);
    assert_eq!(offset_at(source, std::slice::from_ref(&drawn), point), Some(0));
    assert_eq!(picture_at(std::slice::from_ref(&drawn), point), Some(span));
}

#[test]
fn a_selection_from_an_older_source_is_not_current() {
    assert!(selection_is_current("same", "same", &(0..4)));
    assert!(!selection_is_current("new!", "same", &(0..4)));
    assert!(!selection_is_current("short", "same", &(0..99)));
    assert!(selection_is_current("new!", "same", &(0..0)));
}
