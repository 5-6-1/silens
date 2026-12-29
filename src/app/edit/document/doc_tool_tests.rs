//! Versioned commits: same-version fast path, stale mapping, context checks and atomic batches.

use super::super::doc_tool::{EditError, TextEdit};
use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

fn replace(from: usize, to: usize, old: &str, new: &str) -> TextEdit {
    TextEdit::verified(from, to, new, old)
}

#[test]
fn a_batch_against_the_current_version_is_atomic_and_one_undo_step() {
    let mut doc = doc("one two one");
    let before = doc.version();
    let edits = [TextEdit::new(8, 11, "1"), TextEdit::new(0, 3, "1")];
    let after = doc.commit(before, &edits).expect("current-version edits apply");
    assert_eq!(&*doc.text(), "1 two 1");
    assert_eq!(after, before + 1);
    assert_eq!(doc.caret(), 1, "the caret rests after the first replacement");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "one two one");
    assert!(!doc.undo(), "the whole batch was one undo step");
}

#[test]
fn a_rejected_batch_changes_neither_text_nor_undo_history() {
    let mut doc = doc("abcdef");
    let edits = [TextEdit::new(0, 2, "X"), TextEdit::new(4, 9, "Y")];
    let before = doc.version();
    assert_eq!(doc.commit(before, &edits), Err(EditError::OutOfBounds { from: 4, to: 9, len: 6 }));
    assert_eq!(&*doc.text(), "abcdef");
    assert_eq!(doc.version(), before);
    assert!(!doc.undo());
}

#[test]
fn overlapping_edits_are_refused_before_anything_is_written() {
    let mut doc = doc("abcdef");
    let before = doc.version();
    let edits = [TextEdit::new(0, 3, "x"), TextEdit::new(2, 4, "y")];
    assert_eq!(doc.commit(before, &edits), Err(EditError::Overlapping));
    assert_eq!(&*doc.text(), "abcdef");
    assert!(!doc.undo());
}

#[test]
fn a_no_op_batch_leaves_the_version_alone() {
    let mut doc = doc("abc");
    let before = doc.version();
    let edits = [TextEdit::new(1, 1, ""), TextEdit::new(3, 3, "")];
    assert_eq!(doc.commit(before, &edits), Ok(before));
    assert_eq!(doc.version(), before);
    assert!(!doc.undo());
}

#[test]
fn same_version_edits_check_their_expected_text() {
    let mut doc = doc("hello world");
    let before = doc.version();
    let edit = TextEdit::verified(0, 5, "hi", "HELLO");
    assert_eq!(doc.commit(before, &[edit]), Err(EditError::ContextMismatch { from: 0, to: 5 }));
    assert_eq!(&*doc.text(), "hello world");
}

#[test]
fn range_endpoints_must_be_valid_character_boundaries() {
    let mut doc = doc("中");
    let before = doc.version();
    let inside = TextEdit::new(1, 2, "x");
    assert_eq!(doc.commit(before, &[inside]), Err(EditError::NotCharBoundary(1)));
    let past = TextEdit::new(0, 4, "x");
    assert_eq!(doc.commit(before, &[past]), Err(EditError::OutOfBounds { from: 0, to: 4, len: 3 }));
    assert_eq!(&*doc.text(), "中");
}

#[test]
fn stale_edits_map_through_insertions_before_their_range() {
    let mut doc = doc("alpha beta gamma");
    let base = doc.version();
    let insert = TextEdit::new(0, 0, "XX ");
    doc.commit(base, &[insert]).expect("the insertion applies");
    assert_eq!(&*doc.text(), "XX alpha beta gamma");
    let stale = replace(6, 10, "beta", "B");
    let after = doc.commit(base, &[stale]).expect("the stale edit maps and applies");
    assert_eq!(&*doc.text(), "XX alpha B gamma");
    assert_eq!(after, base + 2);
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "XX alpha beta gamma");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "alpha beta gamma");
}

#[test]
fn stale_edits_map_through_deletions_before_and_inside_their_range() {
    let mut doc = doc("one two three");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(0, 4, "")]).expect("the prefix deletion applies");
    let stale = replace(4, 7, "two", "2");
    doc.commit(base, &[stale]).expect("the stale edit maps and applies");
    assert_eq!(&*doc.text(), "2 three");

    let mut second = Doc::new("one two three".to_owned());
    let base = second.version();
    second.commit(base, &[TextEdit::new(0, 4, "")]).expect("the prefix deletion applies");
    let touching = replace(0, 3, "one", "1");
    assert!(matches!(second.commit(base, &[touching]), Err(EditError::ContextMismatch { .. })));
    assert_eq!(&*second.text(), "two three");
}

#[test]
fn stale_edits_map_through_undo_and_redo() {
    let mut doc = doc("hello world");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(6, 11, "there")]).expect("the edit applies");
    assert!(doc.undo());
    let stale = replace(6, 11, "world", "silens");
    doc.commit(base, &[stale]).expect("the stale edit maps back to the restored text");
    assert_eq!(&*doc.text(), "hello silens");
}

#[test]
fn stale_point_insertions_land_after_text_inserted_at_the_same_point() {
    let mut doc = doc("ab");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(1, 1, "X")]).expect("the first insertion applies");
    let stale = TextEdit::verified(1, 1, "Y", "");
    doc.commit(base, &[stale]).expect("the stale point maps");
    assert_eq!(&*doc.text(), "aXYb");
}

#[test]
fn stale_edits_after_a_widening_edit_still_target_the_original_text() {
    let mut doc = doc("abc");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(0, 1, "aX")]).expect("the widening edit applies");
    let stale = replace(1, 2, "b", "B");
    doc.commit(base, &[stale]).expect("the old 'b' still sits at the mapped range");
    assert_eq!(&*doc.text(), "aXBc");
}

#[test]
fn a_stale_edit_without_expected_text_is_refused() {
    let mut doc = doc("abc");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(0, 0, "x")]).expect("the insertion applies");
    let unverified = TextEdit::new(1, 2, "B");
    assert_eq!(doc.commit(base, &[unverified]), Err(EditError::MissingContext));
    assert_eq!(&*doc.text(), "xabc");
}

#[test]
fn stale_edits_with_wrong_or_stale_context_are_refused_atomically() {
    let mut doc = doc("abc def");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(0, 3, "ABC")]).expect("the first edit applies");
    let edits = [replace(4, 7, "def", "DEF"), replace(0, 3, "abc", "xyz")];
    assert!(matches!(doc.commit(base, &edits), Err(EditError::ContextMismatch { .. })));
    assert_eq!(&*doc.text(), "ABC def");
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "abc def");
}

#[test]
fn a_stale_batch_whose_second_edit_was_overwritten_writes_nothing() {
    let mut doc = doc("abc def");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(4, 7, "DEF")]).expect("the second word changes");
    let edits = [replace(0, 3, "abc", "ABC"), replace(4, 7, "def", "xyz")];
    assert!(matches!(doc.commit(base, &edits), Err(EditError::ContextMismatch { .. })));
    assert_eq!(&*doc.text(), "abc DEF");
    assert_eq!(doc.caret(), 7);
    assert!(doc.undo());
    assert_eq!(&*doc.text(), "abc def", "the failed batch left no undo entry");
}

#[test]
fn stale_edits_map_around_cjk_characters() {
    let mut doc = doc("let 名字 = 1;");
    let base = doc.version();
    doc.commit(base, &[TextEdit::new(0, 0, "// ")]).expect("the prefix applies");
    let stale = replace(4, 10, "名字", "值");
    doc.commit(base, &[stale]).expect("the stale CJK range maps");
    assert_eq!(&*doc.text(), "// let 值 = 1;");
}

#[test]
fn unknown_versions_are_refused() {
    let mut doc = doc("abc");
    let future = doc.version() + 1;
    assert_eq!(
        doc.commit(future, &[TextEdit::new(0, 0, "x")]),
        Err(EditError::UnknownVersion(future))
    );
    assert_eq!(&*doc.text(), "abc");
}

#[test]
fn versions_beyond_the_remembered_window_are_unknown() {
    let mut doc = doc("");
    for _ in 0..(TRACKED_VERSIONS + 2) {
        let version = doc.version();
        doc.commit(version, &[TextEdit::new(0, 0, "x")]).expect("each append applies");
    }
    let old = TextEdit::verified(0, 0, "y", "");
    assert_eq!(doc.commit(0, &[old]), Err(EditError::UnknownVersion(0)));
}
