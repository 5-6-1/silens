//! Which file is the settings file, so a save of it is put into force at once.
//!
//! The reload itself is `App::reload_settings`, which the mount commands already exercise; what
//! this file pins is the comparison that decides whether a save is a settings save.

#[test]
fn the_settings_file_is_known_by_its_own_path() {
    let path = crate::settings::path().expect("a test settings path");
    assert!(super::is_settings(&path), "the settings path is the settings file");
    assert!(!super::is_settings(&path.with_file_name("other.conf")), "a file beside it is not");
}

/// A warning about a change made outside has to be answerable: the reader is told the next save
/// overwrites, so the next save must actually write. It did not — the half-second watch put the
/// flag back the instant it was cleared, because the save that would have refreshed `mtime` is
/// the one the warning stops. The warning then repeated forever.
#[test]
fn a_warning_about_an_outside_change_lets_the_next_save_through() {
    let dir = std::env::temp_dir().join("silens-tests").join("conflict");
    std::fs::create_dir_all(&dir).expect("a fixture directory");
    let path = dir.join("changed.txt");
    std::fs::write(&path, "mine\n").expect("a fixture file");
    let mut app = crate::App::new();
    app.open(path.clone());
    let active = app.active;
    // The reader typed something: dirt is all the watch looks at.
    app.state[active].edit.dirty = true;
    // Somebody else writes the file.
    std::fs::write(&path, "theirs\n").expect("an outside write");
    app.watch_external_changes();
    assert!(app.conflicts.contains(&active), "the outside change is held back");
    // The first save only warns; the disk is left alone.
    app.save();
    assert_eq!(std::fs::read_to_string(&path).expect("the file"), "theirs\n");
    // The watch runs every half second. Without adopting the change it just reported, it puts the
    // flag back here and the reader can never get past the warning.
    std::thread::sleep(std::time::Duration::from_millis(520));
    app.watch_external_changes();
    app.save();
    assert_eq!(
        std::fs::read_to_string(&path).expect("the file after the save"),
        "mine\n",
        "the second save writes the tab"
    );
}

#[test]
fn save_as_drops_the_untitled_crash_copy_and_remembers_the_file() {
    let dir = std::env::temp_dir().join(format!("silens-save-as-untitled-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a save-as fixture directory");
    let scratch = dir.join("backup");
    let target = dir.join("kept.txt");
    let mut app = crate::App::new();
    app.set_backup_dir(scratch.clone());
    app.new_untitled();
    let id = app.active;
    app.state[id].edit.editor =
        Some(crate::app::doc::Doc::new("kept from a new buffer\n".to_owned()));
    app.state[id].edit.dirty = true;
    app.backup_force();
    let key = format!("{:016x}", crate::text_hash(app.tabs[id].name()));
    assert!(scratch.join(format!("{key}.txt")).exists(), "the untitled draft has a crash copy");
    assert!(scratch.join(format!("{key}.meta")).exists(), "with its description");

    app.save_as_to(&target);

    assert!(
        !scratch.join(format!("{key}.txt")).exists(),
        "the saved draft leaves no untitled copy"
    );
    assert!(!scratch.join(format!("{key}.meta")).exists(), "nor its description");
    assert!(
        app.settings.session.iter().any(|line| line.contains("kept.txt")),
        "the session records the saved file"
    );
    let saved_session = app.settings.session.clone();
    let mut next = crate::App::new();
    next.set_backup_dir(scratch.clone());
    next.settings.session = saved_session;
    next.restore_session();
    next.restore_backups();
    let kept = next
        .tabs
        .iter()
        .position(|doc| doc.name() == "kept.txt")
        .expect("the saved file is restored by the session");
    assert!(!next.state[kept].file.untitled);
    assert_eq!(next.tabs.len(), 1, "the saved buffer must not come back as an untitled tab");
    std::fs::remove_dir_all(dir).expect("clean up the save-as fixture");
}

#[test]
fn utf16_crlf_survives_a_save_in_both_byte_orders() {
    let dir = std::env::temp_dir()
        .join("silens-tests")
        .join(format!("utf16-crlf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a UTF-16 fixture directory");
    for (name, encoding) in [("little.txt", "UTF-16 LE"), ("big.txt", "UTF-16 BE")] {
        let path = dir.join(name);
        let original = crate::encoding::encode("one\r\ntwo\r\n", encoding);
        std::fs::write(&path, &original).expect("a UTF-16 fixture");
        let mut app = crate::App::new();
        app.open(path.clone());
        app.ensure_buffer();
        assert!(app.active_uses_crlf(), "{encoding} CRLF was detected");
        app.save();
        assert_eq!(std::fs::read(&path).expect("saved bytes"), original, "{encoding}");
        assert!(app.active_uses_crlf(), "{encoding} remains CRLF after the save");
        assert!(app.state[app.active].edit.saved.crlf, "{encoding} snapshot keeps CRLF");
    }
    std::fs::remove_dir_all(dir).expect("clean up the UTF-16 fixture");
}

#[test]
fn the_status_strip_forgets_the_old_disk_size_after_a_save() {
    let dir =
        std::env::temp_dir().join("silens-tests").join(format!("disk-size-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a disk-size fixture directory");
    let path = dir.join("growing.txt");
    std::fs::write(&path, "0123456789abcde\n").expect("a sixteen-byte file");
    let mut app = crate::App::new();
    app.open(path.clone());
    app.ensure_buffer();
    app.state[app.active].edit.editor =
        Some(crate::app::doc::Doc::new("0123456789abcdef\n".to_owned()));
    app.note_edit_changed(app.active);
    app.notice_at -= std::time::Duration::from_secs(30);
    let before = app.status_row();
    assert!(before.contains("16 B"), "before saving the old disk size is real: {before}");
    app.save();
    assert_eq!(std::fs::metadata(&path).expect("metadata").len(), 17);
    app.notice_at -= std::time::Duration::from_secs(30);
    let row = app.status_row();
    assert!(!row.contains("16 B"), "the old disk size must be gone: {row}");
    assert!(row.contains("17 B"), "the saved size is reported: {row}");
    assert!(!row.contains("On disk"), "a clean save agrees with the disk: {row}");
    std::fs::remove_dir_all(dir).expect("clean up the disk-size fixture");
}

#[test]
fn saving_as_another_suffix_replaces_the_old_rule_with_the_new_one() {
    let dir = std::env::temp_dir().join(format!("silens-save-rule-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let old = dir.join("old.log");
    let new = dir.join("new.txt");
    std::fs::write(&old, "plain words\n").expect("fixture");
    let mut app = crate::App::new();
    assert!(app.settings.set("rule.log.size", "16").is_ok());
    assert!(app.settings.set("rule.txt.size", "20").is_ok());
    app.open(old);
    assert_eq!(app.active_value("size"), Some(16.0));

    app.save_as_to(&new);

    assert_eq!(app.active_value("size"), Some(20.0), "the target suffix's rule owns the tab");
    assert!(new.exists(), "the target file was written");
    let _ = std::fs::remove_dir_all(&dir);
}
