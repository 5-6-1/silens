use super::*;

/// A session line written by a build that still recorded the mode must not make the tab
/// read-only: the mode belongs to the window, so a restore always comes back editable.
///
/// The side it comes back on is the configuration's own: `默认` edits, so it lands on the
/// source.
/// A tab whose file has gone is dropped, and the reader is told instead of counting silently.
#[test]
fn a_tab_whose_file_is_gone_is_reported() {
    let dir = std::env::temp_dir().join("silens-session-missing");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let there = dir.join("there.txt");
    std::fs::write(&there, "body\n").expect("fixture");
    let gone = dir.join("gone.txt");
    let _ = std::fs::remove_file(&gone);
    let mut app = crate::App::new();
    app.settings.session = vec![
        format_session_line(&there, Mode::Edit, "", ""),
        format_session_line(&gone, Mode::Edit, "", ""),
    ];
    app.restore_session();
    assert_eq!(app.tabs.len(), 1, "only the file that is still there came back");
    let said = app.notice.as_ref().map(|notice| notice.text.clone()).unwrap_or_default();
    let expected = i18n::tf("session-missing-files", &[("missing", Val::Num(1.0))]);
    assert!(said.contains(&expected), "the loss is said out loud: {said:?}");
}

#[test]
fn a_restored_tab_comes_back_editable() {
    let dir = std::env::temp_dir().join("silens-session-mode");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let path = dir.join("back.txt");
    std::fs::write(&path, "plain body\n").expect("fixture");
    let mut app = crate::App::new();
    app.settings.session = vec![format_session_line(&path, Mode::View, "", "")];
    app.restore_session();
    assert_eq!(app.tabs.len(), 1, "the tab came back");
    assert_eq!(app.state[0].file.mode, Mode::Edit, "the tab is not read-only");
    assert_eq!(app.mode, Mode::Edit, "the window is not read-only");
    assert!(app.editable(), "a restored tab must take an edit");
}

/// A restored Markdown tab comes back as its page, still editable: the page is the face of
/// that configuration, not a read-only stand-in.
#[test]
fn a_restored_page_comes_back_as_its_page() {
    let dir = std::env::temp_dir().join("silens-session-mode");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let path = dir.join("restored-page.md");
    std::fs::write(&path, "# Head\n\nbody\n").expect("fixture");
    let mut app = crate::App::new();
    app.settings.session = vec![format_session_line(&path, Mode::View, "Markdown", "Markdown")];
    app.restore_session();
    assert_eq!(app.tabs.len(), 1, "the tab came back");
    assert_eq!(app.mode, Mode::View, "the page, not the source");
    assert_eq!(
        app.state[0].file.edit_config,
        crate::configure::by_name("Markdown"),
        "the tab is still edited as Markdown (got {:?})",
        app.state[0].file.edit_config
    );
    // Turned over, the same tab is the source and takes a keystroke: opening on the page
    // costs nothing in editability.
    app.set_mode(Mode::Edit);
    assert!(app.editable(), "a restored page is still edited as a text");
}

/// Choosing a configuration says what the tab is, not that it is finished with.
///
/// `默认` is the case: it edits, so a switch to it lands on the editing side. A configuration
/// that opens turned over — Markdown shows its page first — is still editable, and its own
/// case pins that side.
#[test]
fn choosing_a_configuration_leaves_the_tab_editable() {
    let dir = std::env::temp_dir().join("silens-session-mode");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let path = dir.join("switch.txt");
    std::fs::write(&path, "plain words\n").expect("fixture");
    let mut app = crate::App::new();
    app.open(path);
    let plain = crate::configure::by_name("默认").expect("the plain configuration");
    app.switch_config(plain);
    assert_eq!(
        app.mode,
        Mode::Edit,
        "choosing an editable configuration must not make the tab read-only"
    );
    assert!(app.editable(), "the reader can still type after a switch");
}

/// Opening a page from the sidebar is the same question as restoring one.
///
/// The directory path used to force the edit side, so a markdown file the strip called
/// `Markdown` came up as its source; the side belongs to the configuration, not to the door
/// the file came through.
#[test]
fn a_file_opened_from_the_directory_comes_up_as_its_page() {
    let dir = std::env::temp_dir().join("silens-open-side");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let path = dir.join("opened-page.md");
    std::fs::write(&path, "# Head\n\nbody\n").expect("fixture");
    let mut app = crate::App::new();
    app.settings.config_for.insert("md".to_owned(), "Markdown".to_owned());
    app.open(path);
    assert_eq!(app.mode, Mode::View, "the page, not the source");
    assert_eq!(
        app.state[0].file.edit_config,
        crate::configure::by_name("Markdown"),
        "the tab is edited as Markdown (got {:?})",
        app.state[0].file.edit_config
    );
}

/// The settings file must start empty of typography: nothing was changed yet.
#[test]
fn an_untouched_install_writes_no_typography() {
    let app = crate::App::new();
    assert!(app.typography_lines().is_empty(), "a fresh window wrote {:?}", app.typography_lines());
}

/// Changing one configuration writes that one and only that one.
#[test]
fn only_the_configuration_that_changed_is_written() {
    let mut app = crate::App::new();
    app.set_parameter("size", 16.0);
    let written = app.typography_lines();
    assert_eq!(written.len(), 1, "wrote {written:?}");
    let (name, value) = written.iter().next().expect("one entry");
    assert_eq!(name, configure(app.resolved_config()).name());
    // Only what changed is written, and it says which knob it was: adding one later does not
    // need a new format or a positional guess about which slot it sits in.
    assert_eq!(value, "v=2,size=16");
}

/// Wrapping is the window's, so it is not written into a configuration's line at all.
#[test]
fn wrapping_is_not_written_into_a_configurations_line() {
    let mut app = crate::App::new();
    app.set_parameter("wrap", 1.0);
    let written = app.typography_lines();
    for (name, value) in &written {
        assert!(!value.contains("wrap"), "{name} wrote {value}");
    }
}

#[test]
fn a_non_typography_template_parameter_round_trips_through_the_settings_line() {
    let dir = std::env::temp_dir().join("silens-session-template");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let path = dir.join("template.md");
    std::fs::write(&path, "# Head\n\nbody\n").expect("fixture");
    let mut app = crate::App::new();
    app.settings.config_for.insert("md".to_owned(), "Markdown".to_owned());
    app.open(path);
    app.set_parameter("outline", 0.0);
    let lines = app.typography_lines();
    assert_eq!(lines.get("Markdown").map(String::as_str), Some("v=2,outline=0"));
    assert!(!lines.contains_key("默认"), "the other configuration was untouched");

    let mut restored = crate::app::startup::config_defaults();
    let settings = crate::settings::Settings { typography: lines, ..Default::default() };
    crate::app::startup::apply_saved_typography(&mut restored, &settings);
    let markdown = crate::configure::by_name("Markdown").expect("Markdown");
    assert_eq!(restored[markdown].number("outline"), Some(0.0));
}

#[test]
fn the_active_tab_is_recorded_last_and_restored_in_front() {
    let dir = std::env::temp_dir().join(format!("silens-session-active-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp directory");
    let paths: Vec<_> = ["plain.txt", "goto.txt", "find.txt"]
        .into_iter()
        .map(|name| {
            std::fs::write(dir.join(name), name).expect("temp file");
            dir.join(name)
        })
        .collect();
    let mut app = App::new();
    for path in &paths {
        app.open(path.clone());
    }
    app.activate(1);
    let lines = app.session_lines();
    assert!(lines.last().is_some_and(|line| line.contains("goto.txt")), "{lines:?}");
    let mut next = App::new();
    next.settings.session = lines;
    next.restore_session();
    assert!(
        matches!(next.tabs[next.active].source(), Source::Direct(path) if path == &paths[1]),
        "the tab that was in front before quitting must still be in front"
    );
}
