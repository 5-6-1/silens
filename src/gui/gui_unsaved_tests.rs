//! Saving every dirty tab: the one that fails must be named, not swallowed.
//!
//! The card used to close and take the window with it whatever happened to save, so a read-only
//! or binary tab lost its edits without a word. These tests drive `save_all_dirty` directly.

fn fixture(folder: &str, name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("jo-unsaved-{}-{folder}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a fixture folder");
    let path = dir.join(name);
    std::fs::write(&path, b"hello\n").expect("a fixture file");
    path
}

#[test]
fn a_batch_that_cannot_write_one_file_says_so_and_stops() {
    let good = fixture("batch", "good.txt");
    let bad = fixture("batch", "bad.txt");
    let mut app = crate::App::new();
    for path in [&good, &bad] {
        let mut doc = crate::Document::open(path).expect("a text document");
        doc.load_text_window(0, 4096).expect("its first bytes");
        app.tabs.push(doc);
        app.state.push(crate::TabState::default());
    }
    app.active = 0;
    for index in 0..2 {
        app.state[index].edit.dirty = true;
    }
    // The second tab is bytes that were never text, so `save` refuses it and it stays dirty.
    app.state[1].file.binary = Some(true);
    assert!(!app.save_all_dirty(), "a batch with a file it cannot write must not claim success");
    assert_eq!(app.notice_level(), Some(crate::app::notice::Level::Error));
    let said = app.notice_text().unwrap_or_default().to_owned();
    assert!(said.contains("bad.txt"), "the failing file must be named, said {said}");
    assert!(said.contains("窗口没有关闭"), "the window staying must be said, said {said}");
    assert!(app.state[1].edit.dirty, "a failed save must not clear the dirty mark");
    assert_eq!(
        std::fs::read_to_string(&good).expect("the first file"),
        "hello\n",
        "the batch must not write anything into the file it could not save"
    );
}

#[test]
fn a_batch_where_everything_saves_returns_true() {
    let good = fixture("clean", "good.txt");
    let mut app = crate::App::new();
    let mut doc = crate::Document::open(&good).expect("a text document");
    doc.load_text_window(0, 4096).expect("its first bytes");
    app.tabs.push(doc);
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.state[0].edit.dirty = true;
    assert!(app.save_all_dirty(), "nothing failed, so the batch saved");
    assert!(!app.state[0].edit.dirty, "a successful save clears the mark");
}

#[test]
fn a_tab_that_was_never_read_in_is_not_written_over() {
    let path = fixture("unread", "notes.txt");
    let mut app = crate::App::new();
    // Opened but not loaded: the model is empty while the file still has its six bytes.
    app.tabs.push(crate::Document::open(&path).expect("a text document"));
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.save();
    assert_eq!(app.notice_level(), Some(crate::app::notice::Level::Error));
    let said = app.notice_text().unwrap_or_default().to_owned();
    assert!(said.contains("还没读进来"), "the reason must be said, said {said}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("the file it did not touch"),
        "hello\n",
        "an unread tab must not be written as nothing"
    );
}
