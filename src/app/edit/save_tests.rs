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
    let dir = std::env::temp_dir().join("just-open-tests").join("conflict");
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
