//! The quick tools in the middle of the menu bar.
//!
//! The bar is the one strip that never scrolls away, so a tool that is configured but not drawn
//! is a silent lie. These tests ask the frame how much room the row took, which is the same
//! question the eye asks: one icon per name, and nothing at all when the list is empty.

use egui::{Pos2, Rect, vec2};

/// How wide the bar made the row for the given names.
fn width_for(names: &[&str]) -> f32 {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        ..Default::default()
    };
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let mut action = None;
    let mut width = 0.0;
    let mut ui_width = |ui: &mut egui::Ui, action: &mut Option<crate::Action>| {
        let before = ui.min_rect().right();
        crate::app::toolbar::bar(ui, &names, action);
        width = ui.min_rect().right() - before;
    };
    crate::test_frame::run(&ctx, input, |ui| {
        ui.horizontal(|ui| ui_width(ui, &mut action));
    });
    width
}

/// An empty list is a choice, not an error: the menu bar keeps its shape.
#[test]
fn an_empty_tool_list_draws_nothing() {
    assert_eq!(width_for(&[]), 0.0, "no names must leave the bar as it was");
}

/// Every configured tool takes a button, and an unknown name takes none.
#[test]
fn every_configured_tool_draws_a_button() {
    let one = width_for(&["goto"]);
    assert!(one > 20.0, "one tool should be about a button wide, was {one}");
    // A name this build does not know is skipped rather than drawn blank.
    assert!(
        (width_for(&["goto", "no_such_tool"]) - one).abs() < 0.5,
        "an unknown name must take no room"
    );
    // Save, undo and redo are keys, not buttons: a settings file that still names them must draw
    // nothing rather than a row of icons the reader asked to be rid of. Find is a tool now (the
    // bar had exactly one, which made the 视图 submenu a menu with one entry), so it draws one.
    assert_eq!(width_for(&["save", "undo", "redo"]), 0.0);
    let find = width_for(&["find"]);
    assert!((find - one).abs() < 0.5, "find is one button wide, was {find}");
    assert!(width_for(&["wrap"]) > 20.0, "wrap is a button too");
}
