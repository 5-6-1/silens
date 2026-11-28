use super::{offset_at, picture_at, selection_is_current};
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

/// A copy takes the selected bytes and changes nothing; a cut takes them and replaces them with
/// nothing, so one undo brings the words back.
#[test]
fn a_copy_takes_the_bytes_and_a_cut_also_removes_them() {
    let source = "alpha beta\n";
    let copied = super::take(source, 0..5, false).expect("a selection copies");
    assert_eq!(copied.0, "alpha");
    assert!(copied.1.is_none(), "a copy edits nothing");
    let cut = super::take(source, 0..5, true).expect("a selection cuts");
    assert_eq!(cut.0, "alpha");
    assert!(matches!(cut.1, Some(crate::configure::Command::Edit { span, ref text })
        if span == (0..5) && text.is_empty()));
    assert!(super::take(source, 3..3, true).is_none(), "nothing selected, nothing taken");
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

/// The page paints the editor's selection, whichever way it was dragged.
#[test]
fn the_editor_selection_is_what_the_page_paints() {
    assert_eq!(super::span(4, None), 4..4, "a caret alone covers nothing");
    assert_eq!(super::span(9, Some((2, 9))), 2..9);
    assert_eq!(super::span(2, Some((9, 2))), 2..9, "either direction is the same range");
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
