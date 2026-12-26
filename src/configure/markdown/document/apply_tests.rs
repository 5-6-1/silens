use crate::configure::markdown::typing::Action;

fn edit(span: std::ops::Range<usize>, text: &str) -> crate::configure::Command {
    let run = if text.is_empty() {
        crate::configure::EditRun::Deletion
    } else {
        crate::configure::EditRun::Typing
    };
    crate::configure::Command::Edit { span, text: text.to_owned(), run }
}

#[test]
fn typing_and_deleting_announce_runs_the_editor_can_group() {
    let mut cursor = 1;
    let typed = command("ab", &mut cursor, Action::Insert("c".into()));
    assert!(matches!(
        typed,
        Some(crate::configure::Command::Edit { run: crate::configure::EditRun::Typing, .. })
    ));
    let removed = command("ab", &mut cursor, Action::Backspace);
    assert!(matches!(
        removed,
        Some(crate::configure::Command::Edit { run: crate::configure::EditRun::Deletion, .. })
    ));
}

fn command(source: &str, cursor: &mut usize, action: Action) -> Option<crate::configure::Command> {
    let at = (*cursor).min(source.len());
    super::command_in(source, cursor, action, at..at)
}

#[test]
fn a_typed_letter_is_an_insertion_at_the_cursor() {
    let mut cursor = 1;
    let command = command("ab\n", &mut cursor, Action::Insert("X".into()));
    assert_eq!(command, Some(edit(1..1, "X")));
    assert_eq!(cursor, 2);
}

#[test]
fn backspace_removes_the_character_before_the_cursor() {
    let mut cursor = "a中".len();
    let command = command("a中\n", &mut cursor, Action::Backspace);
    assert_eq!(command, Some(edit(1..4, "")));
    assert_eq!(cursor, 1, "the caret steps back a whole character");
}

#[test]
fn delete_removes_the_character_after_the_cursor() {
    let mut cursor = 0;
    let command = command("ab\n", &mut cursor, Action::Delete);
    assert_eq!(command, Some(edit(0..1, "")));
    assert_eq!(cursor, 0);
}

#[test]
fn a_key_at_the_end_of_the_file_changes_nothing() {
    let mut cursor = 3;
    assert_eq!(command("ab\n", &mut cursor, Action::Delete), None);
    assert_eq!(command("ab\n", &mut cursor, Action::Nothing), None);
    assert_eq!(cursor, 3);
}

#[test]
fn typing_over_a_picture_replaces_its_whole_source_range() {
    let source = "before ![alt](pic.png) after\n";
    let picture = source.find('!').expect("the picture")..source.find(" after").expect("the tail");
    let mut cursor = picture.start;
    let command =
        super::command_in(source, &mut cursor, Action::Insert("new".into()), picture.clone());
    assert_eq!(command, Some(edit(picture, "new")));
    assert_eq!(cursor, source.find('!').expect("the picture") + 3);
}

#[test]
fn deleting_a_selected_picture_removes_the_construct_not_a_neighbour() {
    let source = "a ![alt](pic.png) b\n";
    let picture = 2..17;
    let mut cursor = picture.start;
    let command = super::command_in(source, &mut cursor, Action::Delete, picture.clone());
    assert_eq!(command, Some(edit(picture, "")));
    assert_eq!(cursor, 2);
}

#[test]
fn backspace_removes_the_whole_selected_picture() {
    let source = "a ![alt](pic.png) b\n";
    let mut cursor = 2;
    let command = super::command_in(source, &mut cursor, Action::Backspace, 2..17);
    assert_eq!(command, Some(edit(2..17, "")));
    assert_eq!(cursor, 2);
}

#[test]
fn an_invalid_selection_cannot_turn_into_a_caret_edit() {
    let source = "a中b\n";
    let reversed = std::ops::Range { start: 3, end: 1 };
    for selection in [2..3, 0..99, reversed] {
        let mut cursor = 0;
        let command = super::command_in(source, &mut cursor, Action::Delete, selection);
        assert_eq!(command, None);
        assert_eq!(cursor, 0);
    }
}
