//! Tests for the editor model.

use super::Editor;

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
    editor.backspace();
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
