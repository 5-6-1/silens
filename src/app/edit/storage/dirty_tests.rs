//! The 未保存 judgement: what proves a file changed, and what must not be asked.

use crate::app::doc::Doc;

fn app_with(doc: Doc, saved: crate::Snapshot) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    let state = crate::TabState {
        edit: crate::TabEdit { editor: Some(doc), saved, ..crate::TabEdit::default() },
        ..crate::TabState::default()
    };
    app.state.push(state);
    app.active = 0;
    app
}

/// The case that used to hash the whole file on the UI thread: a mapping, which cannot change.
#[test]
fn a_mapped_body_is_never_unsaved_and_starts_no_hash() {
    let path = std::env::temp_dir().join("jo-dirty-mapped.txt");
    std::fs::write(&path, b"one\ntwo\n").expect("fixture");
    let mapped = crate::app::find::mapped::Mapped::open(&path).expect("open");
    let mut app = app_with(
        Doc::from_mapped(std::sync::Arc::new(mapped)),
        crate::Snapshot::of("one\ntwo\n", false),
    );
    app.note_edit_changed(0);
    assert!(!app.state[0].edit.dirty, "a mapping cannot be edited");
    assert!(app.state[0].edit.hash_job.is_none(), "no whole-file hash on this thread");
    assert!(app.state[0].view.edit_pending, "the frame still repaints");
    std::fs::remove_file(&path).ok();
}

#[test]
fn a_rope_that_matches_its_saved_text_is_clean() {
    let mut app =
        app_with(Doc::new("alpha\nbeta\n".to_owned()), crate::Snapshot::of("alpha\nbeta\n", false));
    app.note_edit_changed(0);
    assert!(!app.state[0].edit.dirty);
}

#[test]
fn a_rope_of_a_different_length_is_dirty_without_hashing() {
    let mut app =
        app_with(Doc::new("alpha\n".to_owned()), crate::Snapshot::of("alpha\nbeta\n", false));
    app.note_edit_changed(0);
    assert!(app.state[0].edit.dirty, "a different length is proof");
    assert!(app.state[0].edit.hash_job.is_none(), "no hash needed to know");
}

/// The four paths that edit a buffer must all come through `note_edit_changed`, and none of them
/// may write `edit.dirty` themselves: a site that decided on its own is how two answers to "未保存"
/// appear for the same tab.
#[test]
fn every_editor_goes_through_the_one_door() {
    for (name, source) in [
        ("status.rs", include_str!("../../ui/tabs/status.rs")),
        ("actions.rs", include_str!("../../ui/menus/actions.rs")),
        ("tab_keys.rs", include_str!("../../ui/tabs/tab_keys.rs")),
    ] {
        assert!(
            source.contains("note_edit_changed"),
            "{name} edits a buffer without asking the one door"
        );
        assert!(
            !source.contains(".edit.dirty ="),
            "{name} writes the unsaved flag itself instead of asking `note_edit_changed`"
        );
    }
}
