//! The crash copy: what it keeps, what it refuses, and what comes back.

use super::*;

/// A backup directory of this test's own.
fn backup_in(dir: &str) -> Backup {
    let path = std::env::temp_dir().join(dir);
    std::fs::create_dir_all(&path).expect("a place for the backups");
    Backup { dir: Some(path), last: std::time::Instant::now() }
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
