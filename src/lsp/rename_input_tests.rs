use super::*;
use egui::Modifiers;

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

#[test]
fn typed_pasted_and_composed_names_survive_as_clean_insertions() {
    let actions = actions(&[
        Event::Text("wallet".into()),
        Event::Text("\n\t".into()),
        Event::Paste("余额\r\n".into()),
        Event::Ime(ImeEvent::Commit("\u{7}新名".into())),
        Event::Cut,
    ]);
    assert_eq!(
        actions.ops,
        [Op::Insert("wallet".into()), Op::Insert("余额".into()), Op::Insert("新名".into())]
    );
    assert!(!actions.cancel && !actions.confirm);
}

#[test]
fn editing_keys_stay_in_the_order_they_were_pressed() {
    let actions = actions(&[
        Event::Text("a".into()),
        key(Key::Backspace, Modifiers::NONE),
        key(Key::Delete, Modifiers::NONE),
        Event::Text("b".into()),
        key(Key::A, Modifiers::NONE),
    ]);
    assert_eq!(
        actions.ops,
        [Op::Insert("a".into()), Op::Backspace, Op::Delete, Op::Insert("b".into())]
    );
}

#[test]
fn enter_confirms_plain_and_shift_enter_but_not_shortcut_chords() {
    assert!(actions(&[key(Key::Enter, Modifiers::NONE)]).confirm);
    assert!(actions(&[key(Key::Enter, Modifiers::SHIFT)]).confirm);
    assert!(!actions(&[key(Key::Enter, Modifiers::COMMAND)]).confirm);
    assert!(!actions(&[key(Key::Enter, Modifiers::ALT)]).confirm);
    assert!(actions(&[key(Key::Escape, Modifiers::NONE)]).cancel);
}
