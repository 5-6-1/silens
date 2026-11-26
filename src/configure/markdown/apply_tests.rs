use crate::configure::markdown::typing::Action;

fn edit(span: std::ops::Range<usize>, text: &str) -> crate::configure::Command {
    crate::configure::Command::Edit { span, text: text.to_owned() }
}

#[test]
fn a_typed_letter_is_an_insertion_at_the_cursor() {
    let mut cursor = 1;
    let command = super::command("ab\n", &mut cursor, Action::Insert("X".into()));
    assert_eq!(command, Some(edit(1..1, "X")));
    assert_eq!(cursor, 2);
}

#[test]
fn backspace_removes_the_character_before_the_cursor() {
    let mut cursor = "a中".len();
    let command = super::command("a中\n", &mut cursor, Action::Backspace);
    assert_eq!(command, Some(edit(1..4, "")));
    assert_eq!(cursor, 1, "the caret steps back a whole character");
}

#[test]
fn delete_removes_the_character_after_the_cursor() {
    let mut cursor = 0;
    let command = super::command("ab\n", &mut cursor, Action::Delete);
    assert_eq!(command, Some(edit(0..1, "")));
    assert_eq!(cursor, 0);
}

#[test]
fn a_key_at_the_end_of_the_file_changes_nothing() {
    let mut cursor = 3;
    assert_eq!(super::command("ab\n", &mut cursor, Action::Delete), None);
    assert_eq!(super::command("ab\n", &mut cursor, Action::Nothing), None);
    assert_eq!(cursor, 3);
}
