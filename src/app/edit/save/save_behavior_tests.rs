fn directory(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("jo-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a save-as fixture directory");
    dir
}

#[test]
fn save_as_adopts_the_target_and_keeps_tracking_new_edits() {
    let dir = directory("save-as-adopt");
    let source = dir.join("source.txt");
    let target = dir.join("target.txt");
    std::fs::write(&source, b"old\r\ntext\r\n").expect("the source fixture");
    let mut app = crate::App::new();
    app.open(source);
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("new\ntext\n".to_owned()));
    app.state[0].edit.dirty = true;

    app.save_as_to(&target);

    assert_eq!(app.active_text().expect("an active file").0, target);
    assert_eq!(std::fs::read(&target).expect("the saved copy"), b"new\r\ntext\r\n");
    assert!(!app.state[0].edit.dirty, "the save-as target is the saved baseline");
    assert_eq!(app.state[0].edit.saved, crate::Snapshot::of("new\ntext\n", true));
    app.state[0].edit.editor.as_mut().expect("the editor").insert("!");
    app.note_edit_changed(0);
    assert!(app.state[0].edit.dirty, "a later edit is unsaved again");
    std::fs::remove_dir_all(dir).expect("clean up the save-as fixture");
}

#[test]
fn a_failed_save_as_leaves_the_original_tab_dirty() {
    let dir = directory("save-as-failure");
    let source = dir.join("source.txt");
    std::fs::write(&source, "old").expect("the source fixture");
    let mut app = crate::App::new();
    app.open(source.clone());
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("new".to_owned()));
    app.state[0].edit.dirty = true;

    app.save_as_to(&dir.join("missing").join("target.txt"));

    assert_eq!(app.active_text().expect("the original file").0, source);
    assert!(app.state[0].edit.dirty, "a failed write must not discard the unsaved mark");
    std::fs::remove_dir_all(dir).expect("clean up the save-as fixture");
}

#[test]
fn save_as_with_the_same_configuration_keeps_the_instance_and_its_parameters() {
    let dir = directory("save-as-same-config");
    let source = dir.join("source.md");
    let target = dir.join("target.md");
    std::fs::write(&source, "# Heading\n\nBody\n").expect("the Markdown fixture");
    let mut app = crate::App::new();
    app.open(source);
    app.ensure_buffer();
    app.ensure_instance();
    let config = app.resolved_config();
    app.set_parameter("outline", 0.0);
    let session = app.state[app.active].instance.as_ref().expect("an instance").session.clone();

    app.save_as_to(&target);
    app.ensure_instance();

    let state = &app.state[app.active];
    assert_eq!(app.active_text().expect("an active file").0, target, "save-as really ran");
    let instance = state.instance.as_ref().expect("the same instance survives");
    assert_eq!(instance.config, config);
    assert!(std::sync::Arc::ptr_eq(&instance.session, &session), "the session is the kept one");
    assert_eq!(app.active_value("outline"), Some(0.0), "tab parameters survive save-as");
    assert_eq!(
        state.file.parameters.get(&config).and_then(|values| values.number("outline")),
        Some(0.0)
    );
    std::fs::remove_dir_all(dir).expect("clean up the save-as fixture");
}

#[test]
fn save_as_under_another_configuration_replaces_the_instance() {
    let dir = directory("save-as-other-config");
    let source = dir.join("source.md");
    let target = dir.join("target.txt");
    std::fs::write(&source, "# Heading\n\nBody\n").expect("the Markdown fixture");
    let mut app = crate::App::new();
    app.open(source);
    app.ensure_instance();
    app.ensure_buffer();
    let old_config = app.resolved_config();
    let old_session = app.state[app.active].instance.as_ref().expect("an instance").session.clone();
    // A tab carrying no stored pick resolves by suffix: save-as to another suffix then moves
    // it to another configuration, which must replace the instance rather than keep it.
    app.state[app.active].file.edit_config = None;
    app.state[app.active].file.view_config = None;

    app.save_as_to(&target);
    app.ensure_instance();

    assert_eq!(app.active_text().expect("an active file").0, target, "save-as really ran");
    let instance = app.state[app.active].instance.as_ref().expect("the replacement instance");
    assert_ne!(app.resolved_config(), old_config);
    assert_ne!(instance.config, old_config);
    assert!(!std::sync::Arc::ptr_eq(&instance.session, &old_session));
    std::fs::remove_dir_all(dir).expect("clean up the save-as fixture");
}

#[test]
fn a_binary_page_is_never_written_back() {
    // The bytes were never decoded, so the window is empty. Writing it erased the file while
    // the command line answered "已保存"; a save with nothing to save must refuse instead.
    let dir = directory("save-binary");
    let file = dir.join("picture.png");
    let bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\0IEND".to_vec();
    std::fs::write(&file, &bytes).expect("the binary fixture");
    let mut app = crate::App::new();
    app.open(file.clone());
    assert_eq!(app.state[0].file.binary, Some(true), "the head says these bytes are not text");

    app.save();

    assert_eq!(
        std::fs::read(&file).expect("the file is still there"),
        bytes,
        "a binary page must never be erased"
    );
    let answer = crate::app::ui::notice::answer_for(app.notice.as_ref());
    assert!(answer.starts_with("error: "), "the command line must not claim success: {answer}");
    std::fs::remove_dir_all(dir).expect("clean up the binary fixture");
}

#[test]
fn a_gbk_file_is_written_back_as_gbk() {
    // "中文" in GBK: the label the tab carries decides the table the save uses.
    let dir = directory("save-gbk");
    let file = dir.join("gbk.txt");
    std::fs::write(&file, [0xD6, 0xD0, 0xCE, 0xC4]).expect("the GBK fixture");
    let mut app = crate::App::new();
    app.open(file.clone());
    app.ensure_buffer();
    let editor = app.state[0].edit.editor.as_mut().expect("a GBK text tab is editable");
    assert_eq!(editor.encoding(), "GBK", "the tab must remember what it was read as");
    editor.insert("测试");
    app.state[0].edit.dirty = true;

    app.save();

    // The caret sits at 0, so the typed text lands in front: 「测试中文」, still as GBK.
    assert_eq!(
        std::fs::read(&file).expect("the saved file"),
        [0xB2, 0xE2, 0xCA, 0xD4, 0xD6, 0xD0, 0xCE, 0xC4],
        "a save must keep the file in the encoding it was read in"
    );
    std::fs::remove_dir_all(dir).expect("clean up the GBK fixture");
}

#[test]
fn a_save_does_not_add_a_trailing_newline() {
    // A file with no final newline must come back byte for byte. A save that appends one
    // turns a tidy 743-byte file into 744 bytes and grows a line the reader never wrote.
    let dir = directory("save-no-final-newline");
    let file = dir.join("plain.txt");
    std::fs::write(&file, b"one\ntwo").expect("the fixture");
    let mut app = crate::App::new();
    app.open(file.clone());
    app.ensure_buffer();
    app.save();

    assert_eq!(std::fs::read(&file).expect("the saved file"), b"one\ntwo", "no newline added");
    std::fs::remove_dir_all(dir).expect("clean up the fixture");
}
