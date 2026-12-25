use super::keystrokes;
use crate::configure::Command;

fn tab(shift: bool, source: &str, caret: usize) -> Vec<Command> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))),
        events: vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers { shift, ..Default::default() },
        }],
        ..Default::default()
    };
    let mut out = Vec::new();
    crate::test_frame::run(&ctx, input, |ui| {
        out = keystrokes(ui, source, source, caret, caret..caret, caret, None);
    });
    out
}

#[test]
fn a_tab_in_a_table_row_walks_to_the_next_cell() {
    let source = "| ab | cd |\n";
    let at = source.find("ab").expect("the first cell");
    match tab(false, source, at).as_slice() {
        [Command::Caret { at, extend: false }] => {
            assert_eq!(*at, source.find("cd").expect("the next cell"));
        }
        other => panic!("a caret move, not {other:?}"),
    }
}

#[test]
fn a_tab_outside_a_table_still_deepens_the_line() {
    let source = "- 一项\n";
    assert!(!tab(false, source, 2).is_empty(), "the list gets two spaces");
}

#[test]
fn a_tab_on_the_last_cell_of_the_last_row_changes_nothing() {
    let source = "| ab | cd |\n| --- | --- |\n| ef | gh |\n";
    let at = source.find("gh").expect("the last cell");
    assert!(tab(false, source, at).is_empty(), "no indent, no edit");
}
