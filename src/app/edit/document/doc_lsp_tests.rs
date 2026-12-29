//! Language-server edits enter the same document model as typing, one undo step at a time.

use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn language_server_edits_are_one_undo_step_apart_from_typing() {
    let mut doc = doc("");
    doc.insert("let x = 1;");
    doc.insert(" // note");
    let applied = doc.apply_lsp_edits(&[(4, 5, "answer".to_owned()), (8, 9, "42".to_owned())]);
    assert!(applied);
    assert_eq!(&*doc.text(), "let answer = 42; // note");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "let x = 1; // note");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "");
}

#[test]
fn overlapping_or_empty_language_server_edits_change_nothing() {
    let mut doc = doc("abcdef");
    assert!(!doc.apply_lsp_edits(&[(1, 3, "x".to_owned()), (2, 4, "y".to_owned())]));
    assert_eq!(&*doc.text(), "abcdef");
    assert!(!doc.apply_lsp_edits(&[(2, 2, String::new())]));
    assert_eq!(&*doc.text(), "abcdef");
    assert!(!doc.undo(), "a rejected edit leaves no undo entry behind");
}

#[test]
fn a_language_server_edit_keeps_the_bytes_around_cjk_intact() {
    let mut doc = doc("let 名字 = 1;");
    let start = "let ".len();
    let end = start + "名字".len();
    assert!(doc.apply_lsp_edits(&[(start, end, "第二个名字".to_owned())]));
    assert_eq!(&*doc.text(), "let 第二个名字 = 1;");
}

#[test]
fn a_rename_batch_hits_the_original_offsets_and_is_one_undo_step() {
    let before = "struct OldName {\n    next: OldName,\n}\nimpl OldName {\n    fn new() -> Self { OldName }\n}\n";
    let mut doc = doc(before);
    let needle = "OldName";
    let mut positions: Vec<usize> = before.match_indices(needle).map(|(at, _)| at).collect();
    positions.reverse();
    let edits: Vec<(usize, usize, String)> =
        positions.into_iter().map(|at| (at, at + needle.len(), "RenamedType".to_owned())).collect();
    assert!(doc.apply_lsp_edits(&edits));
    assert_eq!(&*doc.text(), before.replace(needle, "RenamedType"));
    assert!(doc.undo());
    assert_eq!(&*doc.text(), before);
    assert!(!doc.undo(), "one undo restores the whole rename");
}

#[test]
fn a_rename_batch_keeps_an_open_insert_session_open() {
    let mut doc = doc("one two one");
    doc.begin_session();
    assert!(doc.apply_lsp_edits(&[(0, 3, "1".to_owned()), (8, 11, "1".to_owned())]));
    assert!(doc.session_open(), "the caller still owns its explicit undo session");
    doc.end_session();
    assert_eq!(&*doc.text(), "1 two 1");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "one two one");
}
