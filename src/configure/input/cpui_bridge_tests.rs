use std::time::{Duration, Instant};

use cpui::{Input, Key as CpuiKey, Shortcut};

use super::*;

fn capture(input: &Input) -> InputSnapshot {
    CpuiInputCapture::default().capture(input)
}

#[test]
fn shortcut_keys_and_typed_text_become_neutral_events() {
    let mut input = Input::default();
    input.command = true;
    input.push_shortcut(Shortcut::command('s'));
    input.text.push('é');
    let snapshot = capture(&input);
    assert_eq!(
        snapshot.events,
        [
            InputEvent::Key {
                key: Key::S,
                pressed: true,
                modifiers: Modifiers::COMMAND | Modifiers::CTRL,
            },
            InputEvent::Text("é".into()),
        ]
    );
    assert!(snapshot.modifiers.command, "CPUI reports held command keys");
}

#[test]
fn clipboard_shortcuts_are_semantic_and_do_not_leak_a_letter_key() {
    let mut copy = Input::default();
    copy.push_shortcut(Shortcut::command('c'));
    assert_eq!(capture(&copy).events, [InputEvent::Copy]);

    let mut cut = Input::default();
    cut.push_shortcut(Shortcut::command('x'));
    assert_eq!(capture(&cut).events, [InputEvent::Cut]);

    let mut paste = Input::default();
    paste.push_shortcut(Shortcut::command('v'));
    paste.push_paste("line 1\nline 2");
    assert_eq!(capture(&paste).events, [InputEvent::Paste("line 1\nline 2".into())]);

    let mut undo = Input::default();
    undo.push_shortcut(Shortcut::command('z'));
    assert_eq!(
        capture(&undo).events,
        [InputEvent::Key {
            key: Key::Z,
            pressed: true,
            modifiers: Modifiers::COMMAND | Modifiers::CTRL,
        }],
        "a derived editing key must not be reported twice"
    );
}

#[test]
fn hosts_that_fill_keys_directly_are_still_read() {
    let mut input = Input::default();
    input.push_key(CpuiKey::Enter);
    input.push_key(CpuiKey::Copy);
    input.push_key(CpuiKey::Undo);
    input.text.push_str("typed");
    let snapshot = capture(&input);
    assert_eq!(
        snapshot.events,
        [
            InputEvent::Key { key: Key::Enter, pressed: true, modifiers: Modifiers::NONE },
            InputEvent::Copy,
            InputEvent::Key { key: Key::Z, pressed: true, modifiers: Modifiers::COMMAND },
            InputEvent::Text("typed".into()),
        ]
    );
}

#[test]
fn clipboard_commands_with_shift_or_alt_are_plain_key_events() {
    let mut input = Input::default();
    input.push_shortcut(Shortcut::command('c').shift());
    let snapshot = capture(&input);
    assert_eq!(
        snapshot.events,
        [InputEvent::Key {
            key: Key::C,
            pressed: true,
            modifiers: Modifiers::COMMAND | Modifiers::CTRL | Modifiers::SHIFT,
        }]
    );
}

#[test]
fn wheel_travel_flips_into_the_neutral_sign() {
    let mut input = Input::default();
    input.scroll = 40.0;
    input.scroll_x = -8.0;
    let snapshot = capture(&input);
    assert_eq!(
        snapshot.events,
        [InputEvent::MouseWheel { unit: MouseWheelUnit::Point, delta_x: 8.0, delta_y: -40.0 }]
    );
    assert_eq!(snapshot.scroll_delta, Vector { x: 8.0, y: -40.0 });
}

#[test]
fn preedit_is_reported_as_ime_and_not_as_text() {
    let mut input = Input::default();
    input.preedit.push_str("にほん");
    let snapshot = capture(&input);
    assert_eq!(snapshot.events, [InputEvent::ImePreedit("にほん".into())]);
}

#[test]
fn pointer_travel_origin_click_and_secondary_release_survive_frames() {
    let mut capture = CpuiInputCapture::default();
    let mut input = Input::default();
    input.pointer = Some((10.0, 10.0));
    let first = capture.capture(&input);
    assert_eq!(first.pointer_hover, Some(Point { x: 10.0, y: 10.0 }));
    assert_eq!(first.pointer_latest, Some(Point { x: 10.0, y: 10.0 }));
    assert_eq!(first.pointer_delta, Vector::ZERO);
    assert!(!first.pointer_any_click);

    let mut input = Input::default();
    input.pointer = Some((15.0, 22.0));
    let second = capture.capture(&input);
    assert_eq!(second.pointer_delta, Vector { x: 5.0, y: 12.0 });
    assert_eq!(second.pointer_latest, Some(Point { x: 15.0, y: 22.0 }));
    assert!(!second.pointer_any_click, "moving without a press is not a click");

    let mut input = Input::default();
    input.pointer = Some((15.0, 22.0));
    input.pressed = true;
    input.down = true;
    let press = capture.capture(&input);
    assert!(press.pointer_primary_pressed);
    assert!(press.pointer_any_down);
    assert_eq!(press.pointer_press_origin, Some(Point { x: 15.0, y: 22.0 }));
    assert_eq!(
        press.events,
        [InputEvent::PointerButton {
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]
    );

    let mut input = Input::default();
    input.pointer = Some((16.0, 23.0));
    input.released = true;
    let release = capture.capture(&input);
    assert!(release.pointer_any_released);
    assert!(release.pointer_any_click);
    assert_eq!(release.pointer_press_origin, None, "the press ended");
    assert_eq!(
        release.events,
        [InputEvent::PointerButton {
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]
    );

    let mut input = Input::default();
    input.pointer = Some((40.0, 60.0));
    input.secondary = true;
    let secondary = capture.capture(&input);
    assert!(secondary.pointer_pressed, "secondary is a pointer press too");
    assert!(secondary.pointer_any_down);
    assert_eq!(
        secondary.events,
        [InputEvent::PointerButton {
            button: PointerButton::Secondary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]
    );

    let mut input = Input::default();
    input.pointer = Some((40.0, 60.0));
    let release = capture.capture(&input);
    assert!(release.pointer_any_released, "CPUI only reports the press, so the bridge closes it");
    assert!(release.pointer_any_click);
    assert_eq!(
        release.events,
        [InputEvent::PointerButton {
            button: PointerButton::Secondary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]
    );
}

#[test]
fn pointer_leaving_keeps_the_latest_position_and_reports_no_hover() {
    let mut capture = CpuiInputCapture::default();
    let mut input = Input::default();
    input.pointer = Some((3.0, 4.0));
    capture.capture(&input);

    let mut input = Input::default();
    input.pointer = None;
    let gone = capture.capture(&input);
    assert_eq!(gone.pointer_hover, None);
    assert_eq!(gone.pointer_latest, Some(Point { x: 3.0, y: 4.0 }));
    assert_eq!(gone.pointer_delta, Vector::ZERO);
}

#[test]
fn repeated_presses_count_double_and_triple_clicks_then_reset() {
    let mut capture = CpuiInputCapture::default();
    let start = Instant::now();
    let at = |pointer: (f32, f32), pressed: bool, down: bool, released: bool, ms: u64| {
        let mut input = Input::default();
        input.time = Some(start + Duration::from_millis(ms));
        input.pointer = Some(pointer);
        input.pressed = pressed;
        input.down = down;
        input.released = released;
        input
    };

    let first = capture.capture(&at((10.0, 10.0), true, true, false, 0));
    assert!(!first.pointer_double_click);
    capture.capture(&at((10.0, 10.0), false, false, true, 10));

    let second = capture.capture(&at((11.0, 10.0), true, true, false, 100));
    assert!(second.pointer_double_click);
    assert!(!second.pointer_triple_click);
    capture.capture(&at((11.0, 10.0), false, false, true, 110));

    let third = capture.capture(&at((11.0, 10.0), true, true, false, 200));
    assert!(!third.pointer_double_click);
    assert!(third.pointer_triple_click);
    capture.capture(&at((11.0, 10.0), false, false, true, 210));

    let fourth = capture.capture(&at((11.0, 10.0), true, true, false, 250));
    assert!(!fourth.pointer_double_click, "a fourth click starts a new streak");
    assert!(!fourth.pointer_triple_click);
    capture.capture(&at((11.0, 10.0), false, false, true, 260));

    let slow = capture.capture(&at((11.0, 10.0), true, true, false, 900));
    assert!(!slow.pointer_double_click, "a slow second click is a single click");
}

#[test]
fn frames_report_elapsed_time_and_delta() {
    let mut capture = CpuiInputCapture::default();
    let start = Instant::now();
    let mut input = Input::default();
    input.time = Some(start);
    let first = capture.capture(&input);
    assert_eq!(first.time, 0.0);
    assert_eq!(first.stable_dt, 0.0);

    let mut input = Input::default();
    input.time = Some(start + Duration::from_millis(16));
    let second = capture.capture(&input);
    assert!(second.time >= 0.016);
    assert!(second.stable_dt >= 0.015 && second.stable_dt <= 0.017);
}

#[test]
fn char_keys_cover_letters_digits_and_symbols() {
    assert_eq!(char_key('a'), Some(Key::A));
    assert_eq!(char_key('Z'), Some(Key::Z));
    assert_eq!(char_key('7'), Some(Key::Num7));
    assert_eq!(char_key('?'), Some(Key::Questionmark));
    assert_eq!(char_key(' '), Some(Key::Space));
    assert_eq!(char_key('€'), None, "a key with no neutral name still types as text");
}

#[test]
fn held_shift_reaches_pointer_events() {
    let mut input = Input::default();
    input.shift = true;
    input.pointer = Some((1.0, 2.0));
    input.pressed = true;
    input.down = true;
    let snapshot = capture(&input);
    assert!(snapshot.modifiers.shift);
    assert!(matches!(
        &snapshot.events[0],
        InputEvent::PointerButton { modifiers, .. } if modifiers.shift
    ));
}
