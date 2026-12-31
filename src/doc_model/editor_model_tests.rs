//! Tests for the editor model.

use super::Editor;

fn backspace(editor: &mut Editor) {
    let (start, end) = match editor.selection() {
        Some(range) => range,
        None => {
            if editor.caret() == 0 {
                return;
            }
            let rope = editor.snapshot().as_rope().clone();
            (rope.floor_char_boundary(editor.caret() - 1), editor.caret())
        }
    };
    editor.replace_range_run(start, end, "", super::super::editor_model::RunKind::Deletion);
}

#[test]
fn typing_inserts_at_the_caret() {
    let mut editor = Editor::new();
    editor.insert("abc");
    assert_eq!(editor.text(), "abc");
    assert_eq!(editor.caret(), 3);
}

#[test]
fn a_chinese_character_is_one_character() {
    let mut editor = Editor::new();
    editor.insert("中文行");
    assert_eq!(editor.line_count(), 1);
    assert_eq!(editor.line_col(editor.caret()), (0, 9), "three bytes per character");
    editor.move_caret(3, false);
    editor.insert("第");
    assert_eq!(editor.text(), "中第文行");
}

#[test]
fn backspace_removes_a_whole_character() {
    let mut editor = Editor::new();
    editor.insert("第中");
    backspace(&mut editor);
    assert_eq!(editor.text(), "第");
    assert_eq!(editor.caret(), 3);
}

#[test]
fn a_newline_makes_a_row() {
    let mut editor = Editor::new();
    editor.insert("a\nb");
    assert_eq!(editor.line_count(), 2);
    assert_eq!(editor.line_text(0), "a");
    assert_eq!(editor.line_text(1), "b");
    assert_eq!(editor.line_col(editor.caret()), (1, 1));
}

#[test]
fn undo_restores_the_previous_text() {
    let mut editor = Editor::new();
    editor.insert("hello");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
    assert!(editor.redo());
    assert_eq!(editor.text(), "hello");
}

#[test]
fn a_repeated_pre_edit_replaces_the_composition() {
    let mut editor = Editor::new();
    editor.ime_preedit("z");
    editor.ime_preedit("zh");
    editor.ime_preedit("zhong");
    assert_eq!(editor.text(), "zhong", "refining a composition never appends");
    assert_eq!(editor.composition(), Some((0, 5)));
}

#[test]
fn a_commit_keeps_the_text_once() {
    let mut editor = Editor::new();
    editor.ime_preedit("zhong");
    editor.ime_commit("中");
    assert_eq!(editor.text(), "中");
    assert_eq!(editor.composition(), None);
    assert!(editor.ime_owns_text());
    editor.end_input_frame();
    assert!(!editor.ime_owns_text());
}

#[test]
fn a_cancelled_composition_leaves_nothing_behind() {
    let mut editor = Editor::new();
    editor.ime_preedit("zhong");
    editor.ime_cancel();
    assert_eq!(editor.text(), "");
    assert_eq!(editor.composition(), None);
}
#[test]
fn an_undo_reports_a_change_so_the_mark_can_be_re_derived() {
    // The bug this pins: Ctrl+Z used to be forwarded to the widget, which undid its own copy of
    // the text. The document never changed, so `take_changed` stayed false and the tab kept its
    // "未保存" mark no matter how far the reader undid.
    let mut editor = Editor::new();
    editor.insert("abc");
    assert!(editor.take_changed(), "typing is a change");
    assert!(editor.undo(), "there is something to undo");
    assert_eq!(editor.text(), "", "the model really went back");
    assert!(editor.take_changed(), "the viewer watches this flag");
    assert!(editor.redo());
    assert_eq!(editor.text(), "abc");
    assert!(editor.take_changed(), "and a redo is a change too");
}

#[test]
fn consecutive_typing_is_one_undo_step() {
    let mut editor = Editor::new();
    editor.insert("a");
    editor.insert("b");
    editor.insert("c");
    assert_eq!(editor.text(), "abc");
    assert!(editor.undo());
    assert_eq!(editor.text(), "", "the whole typing run goes back together");
    assert!(editor.redo());
    assert_eq!(editor.text(), "abc");
}

#[test]
fn moving_the_caret_ends_the_typing_run() {
    let mut editor = Editor::new();
    editor.insert("ab");
    editor.move_caret(1, false);
    editor.insert("X");
    assert_eq!(editor.text(), "aXb");
    assert!(editor.undo());
    assert_eq!(editor.text(), "ab", "only the typing after the move is undone");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
}

#[test]
fn typing_deleting_and_typing_again_are_three_steps() {
    let mut editor = Editor::new();
    editor.insert("ab");
    backspace(&mut editor);
    editor.insert("c");
    assert_eq!(editor.text(), "ac");
    assert!(editor.undo());
    assert_eq!(editor.text(), "a");
    assert!(editor.undo());
    assert_eq!(editor.text(), "ab");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
}

#[test]
fn consecutive_backspaces_are_one_undo_step() {
    let mut editor = Editor::from_text("abcd".to_owned());
    editor.move_caret(4, false);
    backspace(&mut editor);
    backspace(&mut editor);
    assert_eq!(editor.text(), "ab");
    assert!(editor.undo());
    assert_eq!(editor.text(), "abcd", "the whole deletion run comes back together");
}

#[test]
fn a_newline_is_its_own_step_between_typing_runs() {
    let mut editor = Editor::new();
    editor.insert("ab");
    editor.insert("\n");
    editor.insert("cd");
    assert_eq!(editor.text(), "ab\ncd");
    assert!(editor.undo());
    assert_eq!(editor.text(), "ab\n");
    assert!(editor.undo());
    assert_eq!(editor.text(), "ab", "the newline is not merged into the letters before it");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
}

#[test]
fn a_break_sits_between_typing_runs() {
    let mut editor = Editor::new();
    editor.insert("a");
    editor.break_typing();
    editor.insert("b");
    editor.break_typing();
    editor.insert("c");
    assert_eq!(editor.text(), "abc");
    assert!(editor.undo());
    assert_eq!(editor.text(), "ab");
    assert!(editor.undo());
    assert_eq!(editor.text(), "a");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
}

#[test]
fn one_composition_from_preedit_to_commit_is_one_undo_step() {
    let mut editor = Editor::new();
    editor.ime_preedit("z");
    editor.ime_preedit("zh");
    editor.ime_preedit("zhong");
    editor.ime_commit("中");
    assert_eq!(editor.text(), "中");
    assert!(editor.undo());
    assert_eq!(editor.text(), "", "undo never walks back through the pre-edit");
    assert!(editor.redo());
    assert_eq!(editor.text(), "中");
}

#[test]
fn cancelling_a_composition_leaves_no_undo_step_behind() {
    let mut editor = Editor::new();
    editor.insert("ab");
    editor.ime_preedit("ni");
    assert_eq!(editor.text(), "abni");
    editor.ime_cancel();
    assert_eq!(editor.text(), "ab");
    assert!(editor.undo());
    assert_eq!(editor.text(), "", "the cancelled composition is not its own step");
}

#[test]
fn breaking_a_typing_run_makes_the_next_letters_a_new_step() {
    let mut editor = Editor::new();
    editor.insert("a");
    editor.break_auto();
    editor.insert("b");
    assert_eq!(editor.text(), "ab");
    assert!(editor.undo());
    assert_eq!(editor.text(), "a");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
}

#[test]
fn breaking_typing_leaves_an_open_composition_to_finish_as_one_step() {
    let mut editor = Editor::new();
    editor.insert("ab");
    editor.ime_preedit("ni");
    editor.break_typing();
    editor.ime_commit("你");
    assert_eq!(editor.text(), "ab你");
    assert!(editor.undo());
    assert_eq!(editor.text(), "ab", "the pre-edit is not a history step of its own");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
    assert!(editor.redo());
    assert!(editor.redo());
    assert_eq!(editor.text(), "ab你");
}

#[test]
fn breaking_typing_during_a_composition_still_cancels_without_a_ghost_step() {
    let mut editor = Editor::new();
    editor.insert("ab");
    editor.ime_preedit("ni");
    editor.break_typing();
    editor.ime_cancel();
    assert_eq!(editor.text(), "ab");
    assert!(editor.undo());
    assert_eq!(editor.text(), "");
    assert!(editor.redo());
    assert_eq!(editor.text(), "ab", "the cancelled composition left nothing to redo");
    assert!(!editor.redo());
}
