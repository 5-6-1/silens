//! What the pointer looks like over each part of the page: a hand over a control, text over text.

use super::flow::Drawn;
use super::page_input::cursor_at;
use std::ops::Range;

fn run(text: &str, source: Range<usize>, at: egui::Pos2, url: Option<&str>) -> Drawn {
    Drawn {
        run: super::map::Run {
            text: text.to_owned(),
            source,
            style: super::map::Style::Plain,
            url: url.map(str::to_owned),
            picture: None,
        },
        rect: egui::Rect::from_min_size(at, egui::vec2(20.0, 16.0)),
        block: 0,
        galley: None,
        cell: None,
    }
}

#[test]
fn the_box_of_a_task_shows_the_hand() {
    let shown = "- [ ] 待办\n";
    let runs = vec![
        run("☐ ", 2..5, egui::pos2(10.0, 20.0), None),
        run("待办", 5..11, egui::pos2(30.0, 20.0), None),
    ];
    let over = egui::pos2(40.0, 28.0);
    assert_eq!(cursor_at(&runs, shown, over), egui::CursorIcon::PointingHand);
}

#[test]
fn a_picture_shows_the_hand() {
    let shown = "![说明](a.png)\n";
    let mut picture = run("![说明](a.png)", 0..13, egui::pos2(0.0, 0.0), Some("a.png"));
    picture.run.picture = Some(0..13);
    let runs = vec![picture];
    assert_eq!(cursor_at(&runs, shown, egui::pos2(5.0, 5.0)), egui::CursorIcon::PointingHand);
}

#[test]
fn prose_shows_the_text_cursor() {
    let shown = "普通文字\n";
    let runs = vec![run("普通文字", 0..12, egui::pos2(0.0, 0.0), None)];
    assert_eq!(cursor_at(&runs, shown, egui::pos2(5.0, 5.0)), egui::CursorIcon::Text);
}

#[test]
fn empty_space_shows_the_arrow() {
    let shown = "普通文字\n";
    let runs = vec![run("普通文字", 0..12, egui::pos2(0.0, 0.0), None)];
    assert_eq!(cursor_at(&runs, shown, egui::pos2(200.0, 200.0)), egui::CursorIcon::Default);
}
