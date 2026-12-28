use super::*;
use crate::lsp::client;

fn fixture(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("silens-lsp-edit-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture directory");
    let path = dir.join(name);
    std::fs::write(&path, text).expect("the fixture file");
    path
}

#[test]
fn jumping_to_a_new_tab_seeds_its_editor_at_the_target_byte() {
    let text = "fn one() {}\n\nfn two() {}\n";
    let path = fixture("destination.rs", text);
    let target = text.find("two").expect("the target symbol");
    let mut app = App::new();
    app.open(path.clone());
    assert!(app.state[0].edit.editor.is_none(), "the new tab is still waiting to be built");

    assert!(jump(&mut app, &path, target));

    let state = &app.state[app.active];
    let doc = state.edit.editor.as_ref().expect("the destination buffer was built");
    assert_eq!(doc.caret(), target, "the new tab must not stay at byte zero");
    assert_eq!(state.view.reveal, Some(target));
    let _ = std::fs::remove_dir_all(path.parent().expect("the fixture directory"));
}

#[test]
fn jumping_to_a_missing_file_keeps_the_current_tab() {
    let path = fixture("existing.rs", "fn existing() {}\n");
    let mut app = App::new();
    app.open(path.clone());
    let active = app.active;
    let missing = path.parent().expect("the fixture directory").join("missing.rs");

    assert!(!jump(&mut app, &missing, 3));
    assert_eq!(app.active, active);
    assert_eq!(app.tabs.len(), 1);
    let _ = std::fs::remove_dir_all(path.parent().expect("the fixture directory"));
}

#[test]
fn locations_use_the_unsaved_editor_text_of_another_open_tab() {
    let origin = fixture("origin.rs", "fn origin() {}\n");
    let target = origin.with_file_name("target.rs");
    std::fs::write(&target, "disk only").expect("the target fixture");
    let mut app = App::new();
    app.open(target.clone());
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("α\nneedle\n".to_owned()));
    let location = serde_json::json!({
        "uri": client::uri(&target),
        "range": {
            "start": {"line": 1, "character": 1},
            "end": {"line": 1, "character": 4}
        }
    });

    let (resolved, from, to) =
        apply_locations(&mut app, &origin, &location).expect("a location in the open target");

    assert_eq!(resolved, target);
    assert_eq!((from, to), (4, 7), "UTF-16 columns address the unsaved α/needle buffer");
    let doc = app.state[0].edit.editor.as_ref().expect("the existing editor");
    assert_eq!(&doc.text()[from..to], "eed");
    let _ = std::fs::remove_dir_all(origin.parent().expect("the fixture directory"));
}
