use super::*;
use crate::lsp::client::uri;

fn scratch(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("silens-workspace-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("project")).expect("project directory");
    base
}

fn edit_for(path: &Path, edits: Value) -> Value {
    let mut changes = serde_json::Map::new();
    changes.insert(uri(path), edits);
    serde_json::json!({"changes": changes})
}

fn line_edit(old: &str, new: &str) -> Value {
    serde_json::json!([{
        "range": {
            "start": {"line": 0, "character": 0},
            "end": {"line": 0, "character": old.chars().count()}
        },
        "newText": new
    }])
}

fn replace(path: &Path, old: &str, new: &str) -> Value {
    edit_for(path, line_edit(old, new))
}

#[test]
fn closed_file_is_written_and_outside_file_is_refused() {
    let base = scratch("closed");
    let root = friendly_canonical(&base.join("project"));
    let inside = root.join("main.rs");
    let outside = base.join("outside.rs");
    std::fs::write(&inside, "fn old_name() {}\n").expect("inside fixture");
    std::fs::write(&outside, "fn old_name() {}\n").expect("outside fixture");
    let mut app = crate::App::new();
    let roots = vec![root.clone()];
    assert_eq!(
        apply_against(
            &mut app,
            &replace(&inside, "fn old_name", "fn new_name"),
            &Versions::new(),
            &roots
        ),
        Ok(true)
    );
    assert_eq!(std::fs::read_to_string(&inside).unwrap(), "fn new_name() {}\n");
    let error = apply_against(
        &mut app,
        &replace(&outside, "fn old_name", "fn new_name"),
        &Versions::new(),
        &roots,
    )
    .unwrap_err();
    assert!(error.contains("outside this project"), "{error}");
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "fn old_name() {}\n");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn overlapping_or_stale_batches_touch_nothing() {
    let base = scratch("reject");
    let root = friendly_canonical(&base.join("project"));
    let first = root.join("first.rs");
    let second = root.join("second.rs");
    std::fs::write(&first, "let name = 1;\n").expect("first fixture");
    std::fs::write(&second, "abcdef").expect("second fixture");
    let mut app = crate::App::new();
    let roots = vec![root.clone()];
    let both = serde_json::json!({"documentChanges": [
        {"textDocument": {"uri": uri(&first)}, "edits": line_edit("let name", "let title")},
        {"textDocument": {"uri": uri(&second)}, "edits": [
            {"range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 3}}, "newText": "X"},
            {"range": {"start": {"line": 0, "character": 1}, "end": {"line": 0, "character": 4}}, "newText": "Y"}
        ]}
    ]});
    let error = apply_against(&mut app, &both, &Versions::new(), &roots).unwrap_err();
    assert!(error.contains("overlapping edits"), "{error}");
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "let name = 1;\n");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "abcdef");
    let versions = Versions::from([(first.clone(), 2)]);
    let stale = serde_json::json!({"documentChanges": [{
        "textDocument": {"uri": uri(&first), "version": 1},
        "edits": line_edit("let name", "let title")
    }]});
    let error = apply_against(&mut app, &stale, &versions, &roots).unwrap_err();
    assert!(error.contains("stale edits"), "{error}");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn open_tab_uses_undo_history_and_keeps_disk_until_saved() {
    let base = scratch("open");
    let root = friendly_canonical(&base.join("project"));
    let path = root.join("main.rs");
    std::fs::write(&path, "let old = 1;\n").expect("fixture");
    let mut app = crate::App::new();
    app.open(path.clone());
    app.active = 0;
    let text = std::fs::read_to_string(&path).expect("fixture text");
    app.state[0].edit.editor = Some(crate::app::edit::doc::Doc::new(text));
    app.mode = crate::Mode::Edit;
    let versions = Versions::from([(friendly_canonical(&path), 3)]);
    let edit = replace(&path, "let old", "let new");
    assert_eq!(apply_against(&mut app, &edit, &versions, &[root]), Ok(true));
    let doc = app.state[0].edit.editor.as_ref().expect("editor");
    assert_eq!(doc.text().as_ref(), "let new = 1;\n");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "let old = 1;\n");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn applying_while_the_frame_owns_the_host_keeps_the_batch_undoable() {
    let base = scratch("host");
    let root = friendly_canonical(&base.join("project"));
    let path = root.join("main.rs");
    std::fs::write(&path, "let old = 1;\n").expect("fixture");
    let mut app = crate::App::new();
    app.open(path.clone());
    app.active = 0;
    let text = std::fs::read_to_string(&path).expect("fixture text");
    app.state[0].edit.editor = Some(crate::app::edit::doc::Doc::new(text));
    app.mode = crate::Mode::Edit;
    let versions = Versions::from([(friendly_canonical(&path), 3)]);
    let plan = plan_against(&app, &replace(&path, "let old", "let new"), &versions, &[root], None)
        .expect("plan");
    let mut host = LspHost::default();
    assert_eq!(plan.apply_in_host(&mut app, &mut host), Ok(true));
    assert_eq!(host.workspace_undo.len(), 1);
    assert!(app.lsp.workspace_undo.is_empty());
    assert_eq!(
        app.state[0].edit.editor.as_ref().expect("editor").text().as_ref(),
        "let new = 1;\n"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "let old = 1;\n");
    let _ = std::fs::remove_dir_all(&base);
}

fn span(line: usize, from: usize, to: usize, new_text: &str) -> Value {
    serde_json::json!({
        "range": {
            "start": {"line": line, "character": from},
            "end": {"line": line, "character": to}
        },
        "newText": new_text
    })
}

#[test]
fn rename_sites_reads_only_the_active_file_including_crlf_and_utf16_offsets() {
    let base = scratch("rename-sites");
    let root = friendly_canonical(&base.join("project"));
    let active = root.join("main.rs");
    let other = root.join("lib.rs");
    let text = "let 名 = 1;\nlet name = name;\n";
    let encoded = uri(&active);
    let edit = serde_json::json!({"documentChanges": [
        {"textDocument": {"uri": uri(&other)}, "edits": [span(0, 0, 3, "probe")]},
        {"textDocument": {"uri": encoded}, "edits": [
            // "名" is one UTF-16 unit but three UTF-8 bytes.
            span(0, 4, 5, "probe"),
            span(1, 11, 15, "probe"),
            span(1, 4, 8, "probe")
        ]}
    ]});
    let sites = rename_sites(&edit, &active, text).unwrap();
    assert_eq!(sites, vec![(4, 7), (17, 21), (24, 28)]);

    let no_active = serde_json::json!({"changes": {uri(&other): [span(0, 0, 1, "probe")]}});
    assert!(rename_sites(&no_active, &active, text).unwrap().is_empty());

    let overlapping = serde_json::json!({"changes": {uri(&active): [
        span(1, 4, 8, "probe"), span(1, 6, 10, "probe")
    ]}});
    assert!(rename_sites(&overlapping, &active, text).unwrap_err().contains("overlapping"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn rewrite_new_text_swaps_the_probe_in_both_edit_shapes() {
    let raw = serde_json::json!({
        "documentChanges": [{"textDocument": {"uri": "file:///a.rs"}, "edits": [
            {"range": {}, "newText": "silensRenameProbe1"},
            {"range": {}, "newText": "crate::silensRenameProbe1"}
        ]}],
        "changes": {"file:///b.rs": [
            {"range": {}, "newText": "silensRenameProbe1"},
            {"range": {}, "newText": "somethingElse"}
        ]}
    });
    let out = rewrite_new_text(&raw, "silensRenameProbe1", "OutputOptions");
    assert_eq!(out["documentChanges"][0]["edits"][0]["newText"], "OutputOptions");
    assert_eq!(out["documentChanges"][0]["edits"][1]["newText"], "crate::OutputOptions");
    assert_eq!(out["changes"]["file:///b.rs"][0]["newText"], "OutputOptions");
    assert_eq!(out["changes"]["file:///b.rs"][1]["newText"], "somethingElse");
    // The server's original answer is left alone for a later retry or inspection.
    assert_eq!(raw["documentChanges"][0]["edits"][0]["newText"], "silensRenameProbe1");
}

fn prepare_pair(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = scratch(name);
    let root = friendly_canonical(&base.join("project"));
    let first = root.join("first.rs");
    let second = root.join("second.rs");
    std::fs::write(&first, "fn old_name() {}\n").expect("first fixture");
    std::fs::write(&second, "fn old_name() {}\n").expect("second fixture");
    (root, first, second)
}

fn pair_rename(first: &Path, second: &Path) -> Value {
    let mut changes = serde_json::Map::new();
    changes.insert(uri(first), line_edit("fn old_name", "fn new_name"));
    changes.insert(uri(second), line_edit("fn old_name", "fn new_name"));
    serde_json::json!({"changes": changes})
}

#[test]
fn workspace_rename_undo_and_redo_cover_the_open_tab_and_closed_file_together() {
    let (root, first, second) = prepare_pair("history");
    let mut app = crate::App::new();
    app.open(first.clone());
    app.active = 0;
    let text = std::fs::read_to_string(&first).expect("fixture text");
    app.state[0].edit.editor = Some(crate::app::edit::doc::Doc::new(text));
    app.mode = crate::Mode::Edit;
    let edit = pair_rename(&first, &second);
    assert_eq!(
        apply_against(&mut app, &edit, &Versions::new(), std::slice::from_ref(&root)),
        Ok(true)
    );
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), "fn new_name() {}\n");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn new_name() {}\n");
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "fn old_name() {}\n");

    app.undo_in_model(true);
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), "fn old_name() {}\n");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn old_name() {}\n");
    assert!(app.lsp.workspace_undo.is_empty());
    assert_eq!(app.lsp.workspace_redo.len(), 1);

    app.undo_in_model(false);
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), "fn new_name() {}\n");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn new_name() {}\n");
    assert_eq!(app.lsp.workspace_undo.len(), 1);
    assert!(app.lsp.workspace_redo.is_empty());
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
}

#[test]
fn confirmed_live_rename_undo_and_redo_cover_the_tab_and_other_file_together() {
    let (root, first, second) = prepare_pair("history-live");
    let mut app = crate::App::new();
    app.open(first.clone());
    app.active = 0;
    let before = std::fs::read_to_string(&first).expect("fixture text");
    app.state[0].edit.editor = Some(crate::app::edit::doc::Doc::new(before.clone()));
    app.mode = crate::Mode::Edit;
    let after = "fn new_name() {}\n".to_owned();
    let doc = app.state[0].edit.editor.as_mut().unwrap();
    doc.begin_session();
    assert!(doc.apply_lsp_edits(&[(3, 11, "new_name".to_owned())]));
    doc.end_session();
    app.note_edit_changed(0);

    let edit = edit_for(&second, line_edit("fn old_name", "fn new_name"));
    let plan = plan_against(
        &app,
        &edit,
        &Versions::new(),
        std::slice::from_ref(&root),
        Some(&friendly_canonical(&first)),
    )
    .expect("plan other files");
    assert_eq!(plan.apply_with_open(&mut app, 0, &first, before.clone(), after.clone()), Ok(true));
    assert_eq!(std::fs::read_to_string(&first).unwrap(), before);
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn new_name() {}\n");
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), after);

    app.undo_in_model(true);
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), before);
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn old_name() {}\n");
    assert_eq!(app.lsp.workspace_redo.len(), 1);

    app.undo_in_model(false);
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), after);
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn new_name() {}\n");
    assert_eq!(app.lsp.workspace_undo.len(), 1);
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
}

#[test]
fn newer_local_edits_undo_first_and_replacing_them_drops_the_workspace_redo() {
    let (root, first, second) = prepare_pair("history-local");
    let mut app = crate::App::new();
    app.open(first.clone());
    app.active = 0;
    let text = std::fs::read_to_string(&first).expect("fixture text");
    app.state[0].edit.editor = Some(crate::app::edit::doc::Doc::new(text));
    app.mode = crate::Mode::Edit;
    let edit = pair_rename(&first, &second);
    assert_eq!(
        apply_against(&mut app, &edit, &Versions::new(), std::slice::from_ref(&root)),
        Ok(true)
    );
    app.state[0].edit.editor.as_mut().unwrap().insert_alone("// typed\n");
    app.note_edit_changed(0);

    app.undo_in_model(true);
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), "fn new_name() {}\n");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn new_name() {}\n");
    assert_eq!(app.lsp.workspace_undo.len(), 1);

    app.undo_in_model(true);
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), "fn old_name() {}\n");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn old_name() {}\n");
    assert_eq!(app.lsp.workspace_redo.len(), 1);
    app.state[0].edit.editor.as_mut().unwrap().insert_alone("// replacement\n");
    app.note_edit_changed(0);
    assert!(app.lsp.workspace_redo.is_empty());
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
}

#[test]
fn workspace_undo_refuses_to_overwrite_a_file_changed_since_the_rename() {
    let (root, first, second) = prepare_pair("history-blocked");
    let mut app = crate::App::new();
    app.open(first.clone());
    app.active = 0;
    let text = std::fs::read_to_string(&first).expect("fixture text");
    app.state[0].edit.editor = Some(crate::app::edit::doc::Doc::new(text));
    app.mode = crate::Mode::Edit;
    let edit = pair_rename(&first, &second);
    assert_eq!(
        apply_against(&mut app, &edit, &Versions::new(), std::slice::from_ref(&root)),
        Ok(true)
    );
    std::fs::write(&second, "fn edited_by_someone_else() {}\n").expect("external edit");

    app.undo_in_model(true);
    assert_eq!(app.state[0].edit.editor.as_ref().unwrap().text().as_ref(), "fn new_name() {}\n");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "fn edited_by_someone_else() {}\n");
    assert_eq!(app.lsp.workspace_undo.len(), 1);
    assert!(!app.lsp.history_replaying);
    assert!(app.lsp.notice.as_ref().unwrap().error);
    assert!(app.lsp.notice.as_ref().unwrap().text.contains("changed after the workspace edit"));
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
}
