//! The chord table is a pure read of this frame's key events, so it is driven through one frame
//! of an otherwise empty ui — the same path `helix_run::keys` takes.

use super::read;
use crate::app::helix::Step;

fn event(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn chords(events: Vec<egui::Event>) -> super::Chords {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0))),
        events,
        ..Default::default()
    };
    let mut read_out = super::Chords::default();
    let mut seen = false;
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        read_out = read(&crate::configure::input_facts::InputFacts::capture(ui.ctx()), false);
        seen = true;
    });
    assert!(seen, "the frame ran");
    read_out
}

#[test]
fn the_number_and_motion_chords_are_read_off_the_key_events() {
    assert_eq!(chords(vec![event(egui::Key::A, egui::Modifiers::CTRL)]).bump, Some(1));
    assert_eq!(chords(vec![event(egui::Key::X, egui::Modifiers::CTRL)]).bump, Some(-1));
    assert!(chords(vec![event(egui::Key::Period, egui::Modifiers::ALT)]).repeat);
    assert!(chords(vec![event(egui::Key::K, egui::Modifiers::ALT)]).drop_matching);
    assert!(chords(vec![event(egui::Key::S, egui::Modifiers::ALT)]).split_newline);
    assert!(chords(vec![event(egui::Key::C, egui::Modifiers::CTRL)]).comment);
    assert!(chords(vec![event(egui::Key::O, egui::Modifiers::CTRL)]).jump == Some(false));
    assert!(chords(vec![event(egui::Key::I, egui::Modifiers::CTRL)]).jump == Some(true));
}

/// The platform rewrites `Ctrl-x` and `Ctrl-c` into clipboard events before any code sees a key:
/// egui-winit's `is_cut_command` asks for Ctrl with no shift, so the chord arrives as
/// `Event::Cut` and `Event::Copy` never as `Key::X`/`Key::C`. Reading only the key events left
/// `Ctrl-x` doing nothing at all in a real window while `Ctrl-Shift-X` still worked.
#[test]
fn the_clipboard_events_carry_the_two_chords_the_platform_took_away() {
    assert_eq!(chords(vec![egui::Event::Cut]).bump, Some(-1));
    assert!(chords(vec![egui::Event::Copy]).comment);
}

#[test]
fn the_alt_verbs_have_their_own_keys() {
    let same = |key: egui::Key, modifiers: egui::Modifiers| -> Option<Step> {
        chords(vec![event(key, modifiers)]).step
    };
    assert!(matches!(same(egui::Key::Semicolon, egui::Modifiers::ALT), Some(Step::FlipSelections)));
    assert!(matches!(same(egui::Key::Colon, egui::Modifiers::ALT), Some(Step::ForwardSelections)));
    assert!(matches!(same(egui::Key::Comma, egui::Modifiers::ALT), Some(Step::RemovePrimary)));
    assert!(matches!(same(egui::Key::Minus, egui::Modifiers::ALT), Some(Step::MergeSelections)));
    let shifted = egui::Modifiers::ALT.plus(egui::Modifiers::SHIFT);
    assert!(matches!(same(egui::Key::Minus, shifted), Some(Step::MergeConsecutive)));
    assert!(matches!(same(egui::Key::X, egui::Modifiers::ALT), Some(Step::ShrinkToLineBounds)));
    assert!(matches!(same(egui::Key::J, egui::Modifiers::ALT), Some(Step::JoinSelections)));
    assert!(matches!(same(egui::Key::Backtick, egui::Modifiers::ALT), Some(Step::UpperCase)));
    assert!(matches!(same(egui::Key::D, egui::Modifiers::ALT), Some(Step::DeleteNoyank)));
    assert!(matches!(same(egui::Key::C, egui::Modifiers::ALT), Some(Step::ChangeNoyank)));
    assert!(matches!(same(egui::Key::C, shifted), Some(Step::CopyOnPrevLine { count: 1 })));
    // `Alt-*` is `Alt-Shift-8` on a US layout, and egui has no `Asterisk` key.
    assert!(matches!(same(egui::Key::Num8, shifted), Some(Step::SearchSelection)));
    // `Alt-(` and `Alt-)` are `Alt-Shift-9` and `Alt-Shift-0`; hx spells them backward/forward.
    assert!(matches!(same(egui::Key::Num9, shifted), Some(Step::RotateForward)));
    assert!(matches!(same(egui::Key::Num0, shifted), Some(Step::RotateBackward)));
}

#[test]
fn a_plain_key_is_not_a_chord() {
    let plain = chords(vec![event(egui::Key::A, egui::Modifiers::NONE)]);
    assert!(plain.is_empty(), "a bare letter belongs to the translator");
}

#[test]
fn nothing_runs_while_the_editor_owns_the_keys() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0))),
        events: vec![event(egui::Key::A, egui::Modifiers::CTRL)],
        ..Default::default()
    };
    let mut chords = super::Chords::default();
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        chords = read(&crate::configure::input_facts::InputFacts::capture(ui.ctx()), true);
    });
    assert!(chords.is_empty(), "while inserting, the editor owns the keys");
}
