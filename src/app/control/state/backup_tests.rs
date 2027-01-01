//! The crash copy: what it keeps, what it refuses, and what comes back.

use super::*;

/// A backup directory of this test's own.
fn backup_in(dir: &str) -> Backup {
    let path = std::env::temp_dir().join(dir);
    std::fs::create_dir_all(&path).expect("a place for the backups");
    Backup { dir: Some(path), last: std::time::Instant::now(), written: Default::default() }
}

fn fixture(dir: &str, name: &str, text: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(dir);
    std::fs::create_dir_all(&directory).expect("a place for the fixture");
    let path = directory.join(name);
    std::fs::write(&path, text).expect("the fixture is written");
    path
}

fn editor_text(app: &crate::App) -> String {
    app.state[0].edit.editor.as_ref().expect("an editor").text().into_owned()
}

#[test]
fn a_backup_comes_back_with_its_text_and_caret() {
    let backup = backup_in("jo-backup-round");
    let path = std::path::Path::new("C:/some/where/notes.txt");
    let key = Backup::key(path);
    backup.write(&key, &path.display().to_string(), "edited text\n", 7).expect("written");
    let entry = backup.take(&key, path).expect("read back");
    assert_eq!(entry.text, "edited text\n");
    assert_eq!(entry.caret, 7);
    backup.clear(&key);
    assert!(backup.take(&key, path).is_none(), "cleared means gone");
}

/// A backup that matches the file on disk is not a recovery: it only made the tab look dirty.
#[test]
fn a_backup_saying_what_the_file_says_is_dropped() {
    let backup = backup_in("jo-backup-same");
    let path = fixture("jo-backup-same", "same.txt", "one\ntwo\n");
    let key = Backup::key(&path);
    backup
        .write(&key, &path.display().to_string(), "one\ntwo\n", 0)
        .expect("the same text is written down");
    assert!(backup.take(&key, &path).is_none(), "nothing to recover means nothing comes back");
    assert!(!backup.path_of(&key, "txt").expect("a path").exists(), "and it is cleared away");
}

#[test]
fn a_backup_for_another_file_is_not_offered() {
    let backup = backup_in("jo-backup-other");
    let theirs = std::path::Path::new("C:/some/where/a.txt");
    let ours = std::path::Path::new("C:/some/where/b.txt");
    let key = Backup::key(theirs);
    backup.write(&key, &theirs.display().to_string(), "theirs", 0).expect("written");
    // The hash decides which file is looked up; the path in the description decides whether
    // the answer belongs to the file that asked.
    assert!(backup.take(&key, ours).is_none());
    backup.clear(&key);
}

#[test]
fn a_description_without_a_body_restores_nothing() {
    let backup = backup_in("jo-backup-half");
    let path = std::path::Path::new("C:/some/where/half.txt");
    let key = Backup::key(path);
    backup.write(&key, &path.display().to_string(), "text", 0).expect("written");
    std::fs::remove_file(backup.path_of(&key, "txt").expect("a path")).expect("removed");
    // A write that stopped halfway must not come back as an empty document.
    assert!(backup.take(&key, path).is_none());
    backup.clear(&key);
}

#[test]
fn a_dirty_tab_leaves_a_backup_and_gets_it_back_on_the_next_open() {
    let dir = "jo-backup-restore";
    let path = fixture(dir, "edited.txt", "one\ntwo\n");
    let mut app = crate::App::new();
    app.backup = backup_in(dir);
    app.open(path.clone());
    // What the frame does on the way in: the model is built from the file, then edited.
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("three\none\ntwo\n".to_owned()));
    app.state[0].edit.dirty = true;
    assert!(app.state[0].edit.dirty, "the edit is unsaved");
    app.backup_force();
    let key = Backup::key(&path);
    assert!(
        app.backup.path_of(&key, "txt").is_some_and(|path| path.exists()),
        "a dirty tab is written beside the settings"
    );

    // A second process, as after a crash: the file on disk is still the old text.
    let mut next = crate::App::new();
    next.backup = backup_in(dir);
    next.open(path.clone());
    let text = editor_text(&next);
    assert!(text.contains("three"), "the unsaved line comes back: {text}");
    assert!(next.state[0].edit.dirty, "a restored edit is unsaved again");
    next.forget_backup(0);
}

#[test]
fn a_saved_file_keeps_no_crash_copy() {
    let dir = "jo-backup-saved";
    let path = fixture(dir, "saved.txt", "keep\n");
    let mut app = crate::App::new();
    app.backup = backup_in(dir);
    app.open(path.clone());
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("keep\nmore\n".to_owned()));
    app.state[0].edit.dirty = true;
    app.backup_force();
    let key = Backup::key(&path);
    let body = app.backup.path_of(&key, "txt").expect("a path");
    assert!(body.exists());
    // What a successful save does: the text is on disk, so the copy is stale.
    app.forget_backup(0);
    assert!(!body.exists(), "a saved file keeps no crash copy");
}

/// Wait for the hash worker that decides a same-length edit, as the frames do.
fn settle_hash(app: &mut crate::App) {
    let mut turns = 0;
    while app.poll_hash_jobs() {
        turns += 1;
        assert!(turns < 400, "the hash worker finishes");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Undoing back to the saved text must drop the backup written while the tab was dirty: the
/// tab is clean again, and closing the window now must not restore it as unsaved tomorrow.
#[test]
fn a_tab_undone_back_to_clean_takes_its_backup_with_it() {
    let dir = "jo-backup-undone";
    let original = "one\ntwo\n";
    let path = fixture(dir, "undone.txt", original);
    let mut app = crate::App::new();
    app.backup = backup_in(dir);
    app.open(path.clone());
    let key = Backup::key(&path);
    let body = app.backup.path_of(&key, "txt").expect("a path");

    // Edit: a different length is proof of unsaved at once, and the frame writes the backup.
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("one\ntwo\nmore\n".to_owned()));
    app.note_edit_changed(0);
    assert!(app.state[0].edit.dirty, "the edit is unsaved");
    app.backup_force();
    assert!(body.exists(), "a dirty tab leaves a backup");

    // Undo back to the saved text: the same length as the saved snapshot, so the hash worker
    // decides exactly as it does after a real undo.
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new(original.to_owned()));
    app.note_edit_changed(0);
    settle_hash(&mut app);
    assert!(!app.state[0].edit.dirty, "back at the saved text the tab is clean");
    app.backup_force();
    assert!(!body.exists(), "a clean tab keeps no crash copy");

    // The next launch opens the file on disk, clean.
    let mut next = crate::App::new();
    next.backup = backup_in(dir);
    next.open(path.clone());
    assert!(!next.state[0].edit.dirty, "nothing came back as unsaved");
    assert!(next.state[0].edit.editor.is_none(), "no edit was adopted over the disk text");
    assert_eq!(next.state[0].edit.saved.len, path.metadata().expect("readable").len() as usize);
}

/// A restored crash copy is unsaved again: undoing it back to the file on disk must drop the
/// restored backup too, or the tab keeps coming back dirty after every restart.
#[test]
fn a_restored_backup_undone_back_to_the_file_is_dropped() {
    let dir = "jo-backup-restored-undone";
    let original = "one\ntwo\n";
    let path = fixture(dir, "restored.txt", original);
    // First session: an edit, then a crash leaves the backup behind.
    let mut first = crate::App::new();
    first.backup = backup_in(dir);
    first.open(path.clone());
    first.state[0].edit.editor = Some(crate::app::doc::Doc::new("one\ntwo\nmore\n".to_owned()));
    first.state[0].edit.dirty = true;
    first.backup_force();

    // Second session: the backup comes back dirty; undo it back to the file on disk.
    let mut second = crate::App::new();
    second.backup = backup_in(dir);
    second.open(path.clone());
    assert!(second.state[0].edit.dirty, "the crash copy came back as an edit");
    let key = Backup::key(&path);
    let body = second.backup.path_of(&key, "txt").expect("a path");
    assert!(body.exists(), "the crash copy is on disk");
    second.state[0].edit.editor = Some(crate::app::doc::Doc::new(original.to_owned()));
    second.note_edit_changed(0);
    settle_hash(&mut second);
    assert!(!second.state[0].edit.dirty, "back at the disk text the tab is clean");
    second.backup_force();
    assert!(!body.exists(), "the restored copy is stale once the tab matches the file");

    let mut third = crate::App::new();
    third.backup = backup_in(dir);
    third.open(path);
    assert!(!third.state[0].edit.dirty, "a clean session does not resurrect the edit");
    assert!(third.state[0].edit.editor.is_none(), "no edit was adopted over the disk text");
}
