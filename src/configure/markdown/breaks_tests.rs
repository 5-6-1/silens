//! The four writings of a line break, and the two passes that have to agree about them.

use crate::configure::markdown::map;

/// The runs of the first block, as text only.
fn texts(source: &str) -> Vec<String> {
    map::blocks(source)[0].runs.iter().map(|run| run.text.clone()).collect()
}

#[test]
fn a_trailing_backslash_ends_the_line() {
    assert_eq!(texts("甲\\\n乙\n"), vec!["甲", "\n", "乙"]);
}

#[test]
fn two_trailing_spaces_end_the_line() {
    assert_eq!(texts("甲  \n乙\n"), vec!["甲", "\n", "乙"]);
}

#[test]
fn a_br_tag_ends_the_line() {
    assert_eq!(texts("甲<br>乙\n"), vec!["甲", "\n", "乙"]);
}

#[test]
fn a_bare_newline_ends_the_line_too() {
    assert_eq!(texts("甲\n乙\n"), vec!["甲", "\n", "乙"]);
}

#[test]
fn a_break_between_two_paragraphs_is_not_drawn() {
    // A blank line closes the paragraph: the blocks are already apart, and a break run there
    // would put an empty line inside the first one.
    assert_eq!(texts("甲\n\n乙\n"), vec!["甲"]);
}

#[test]
fn the_estimator_puts_the_second_line_below_the_first() {
    let blocks = map::blocks("甲\n乙\n");
    let ctx = egui::Context::default();
    let mut placed = Vec::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        placed = super::super::flow::drawn(
            ui.ctx(),
            &blocks,
            600.0,
            egui::FontFamily::Proportional,
            egui::pos2(10.0, 5.0),
            13.0,
        );
    });
    let first = placed.iter().find(|run| run.run.text == "甲").expect("the first line");
    let second = placed.iter().find(|run| run.run.text == "乙").expect("the second line");
    assert!(second.rect.top() >= first.rect.bottom(), "乙 sits below 甲");
    let brk = placed.iter().find(|run| run.run.text == "\n").expect("the break has a rectangle");
    assert!(brk.rect.height() > 0.0, "a break is one line tall");
    assert_eq!(brk.rect.width(), 0.0, "and has no width of its own");
}
