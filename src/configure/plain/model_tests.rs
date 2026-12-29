use super::*;
use silens::types::document::TextData;

fn text(source: &str) -> TextData {
    TextData { text: source.to_string(), ..TextData::default() }
}

#[test]
fn a_writable_tab_builds_its_model_and_takes_the_clean_snapshot_once() {
    let mut state = TabState::default();
    let window = text("one\ntwo\nthree\n");
    prepare_model(&mut state, &window, None, false);
    let doc = state.edit.editor.as_ref().expect("a writable tab gets a rope");
    assert_eq!(doc.text(), "one\ntwo\nthree\n");
    assert!(state.edit.saved.matches(doc.len(), doc.hash()));

    // A dirty tab keeps the snapshot it had: its edits are not the saved text.
    let mut dirty = TabState::default();
    dirty.edit.dirty = true;
    prepare_model(&mut dirty, &window, None, false);
    assert_eq!(dirty.edit.saved.len, 0, "the clean snapshot is not taken for a dirty tab");
}

#[test]
fn a_read_only_tab_without_a_mapping_still_draws_from_the_window_text() {
    let mut state = TabState::default();
    let window = text("alpha\nbeta\n");
    prepare_model(&mut state, &window, None, true);
    let doc = state.edit.editor.as_ref().expect("the window text seeds a model");
    assert_eq!(doc.text(), "alpha\nbeta\n");
    assert!(state.edit.saved.matches(doc.len(), doc.hash()));
}

#[test]
fn the_handed_over_caret_lands_on_the_rebuilt_model_and_asks_to_be_revealed() {
    let mut state = TabState::default();
    let window = text("one\ntwo\nthree\n");
    prepare_model(&mut state, &window, None, false);
    state.view.keep_caret = Some((1, 2));
    prepare_model(&mut state, &window, None, false);
    let doc = state.edit.editor.as_ref().expect("the model is kept");
    let caret = doc.index_of(1, 2);
    assert_eq!(doc.caret(), caret);
    assert_eq!(state.view.reveal, Some(caret));
    assert!(state.view.keep_caret.is_none(), "the place is taken once");
}
