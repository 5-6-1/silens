//! The key specs `--cmd keys` accepts, and the events they become.
use super::parse;
use egui::{Event, Key, Modifiers};

#[test]
fn plain_characters_become_one_text_event_each() {
    let events = parse("4C").expect("`4C` parses");
    assert_eq!(events, vec![Event::Text("4".to_owned()), Event::Text("C".to_owned())]);
}

#[test]
fn a_chord_becomes_a_key_event_with_its_modifiers() {
    assert!(matches!(
        parse("C-a").expect("`C-a` parses").as_slice(),
        [Event::Key { key: Key::A, modifiers, pressed: true, .. }] if modifiers.ctrl
    ));
    assert!(matches!(
        parse("A-;").expect("`A-;` parses").as_slice(),
        [Event::Key { key: Key::Semicolon, modifiers, .. }] if modifiers.alt
    ));
    assert!(matches!(
        parse("S-C-A-x").expect("the whole chord parses").as_slice(),
        [Event::Key { modifiers, .. }] if modifiers.shift && modifiers.ctrl && modifiers.alt
    ));
}

#[test]
fn the_named_keys_are_spelled_out() {
    assert!(matches!(
        parse("Enter").expect("Enter parses").as_slice(),
        [Event::Key { key: Key::Enter, .. }]
    ));
    assert!(matches!(
        parse("Esc").expect("Esc parses").as_slice(),
        [Event::Key { key: Key::Escape, .. }]
    ));
    assert_eq!(parse("Space").expect("Space parses"), vec![Event::Text(" ".to_owned())]);
}

#[test]
fn the_arrows_can_be_named() {
    assert!(matches!(
        parse("Right").expect("Right parses").as_slice(),
        [Event::Key { key: Key::ArrowRight, modifiers, .. }] if modifiers.is_none()
    ));
    assert!(matches!(
        parse("S-ArrowLeft").expect("a shifted arrow parses").as_slice(),
        [Event::Key { key: Key::ArrowLeft, modifiers, .. }] if modifiers.shift
    ));
    assert!(matches!(
        parse("Home End").expect("both parses").as_slice(),
        [Event::Key { key: Key::Home, .. }, Event::Key { key: Key::End, .. }]
    ));
}

/// `Cut` and `Copy` name the events the platform sends for `Ctrl-x` and `Ctrl-c`, so the two
/// chords that never arrive as keys can still be driven through the control channel.
#[test]
fn the_clipboard_events_can_be_named() {
    assert_eq!(parse("Cut").expect("Cut parses"), vec![Event::Cut]);
    assert_eq!(parse("Copy").expect("Copy parses"), vec![Event::Copy]);
}

#[test]
fn a_spec_that_names_nothing_is_refused() {
    assert!(parse("").is_err());
    assert!(parse("   ").is_err());
    assert!(parse("Q-x").is_err(), "`Q` is not a modifier");
}

#[test]
fn keys_are_separated_by_spaces_and_kept_in_order() {
    let events = parse("gg 3 w").expect("the spec parses");
    let text: Vec<&str> = events
        .iter()
        .map(|event| match event {
            Event::Text(text) => text.as_str(),
            _ => "?",
        })
        .collect();
    assert_eq!(text, vec!["g", "g", "3", "w"]);
}

/// The modifiers of a key event, for the assertions above.
#[allow(dead_code)]
fn plain() -> Modifiers {
    Modifiers::NONE
}

#[test]
fn a_chord_may_name_a_digit() {
    // `Alt-9` is how the desktop cannot send `)`; the spec still has to be able to say it.
    assert!(matches!(
        parse("A-9").expect("`A-9` parses").as_slice(),
        [Event::Key { modifiers, .. }] if modifiers.alt
    ));
}

/// The minus key has a single character, so a bare `-` is text; a chord that needs the key
/// itself spells it `Minus`, and `C--` (which leaves nothing between the dashes) means the same.
#[test]
fn the_minus_can_be_named_in_a_chord() {
    assert!(matches!(
        parse("C-Minus").expect("`C-Minus` parses").as_slice(),
        [Event::Key { key: Key::Minus, modifiers, .. }] if modifiers.ctrl
    ));
    assert!(matches!(
        parse("C--").expect("`C--` parses").as_slice(),
        [Event::Key { key: Key::Minus, modifiers, .. }] if modifiers.ctrl
    ));
    assert_eq!(parse("-").expect("a bare dash is text"), vec![Event::Text("-".to_owned())]);
}
