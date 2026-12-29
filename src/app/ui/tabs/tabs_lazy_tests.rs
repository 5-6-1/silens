//! A restored tab is a shell until the reader looks at it: these tests hold that line.

use crate::{App, Data, Mode, Source};

/// The text a tab holds right now, whether it lives in the rope or in the window.
fn text_of(app: &App, index: usize) -> String {
    match app.tabs[index].data() {
        Data::Text(text) => text.text.clone(),
        _ => String::new(),
    }
}

/// Two files, two session lines, and a settings file that asks for both.
fn app_with_two_tabs(name: &str) -> (App, std::path::PathBuf, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("jo-lazy-{name}"));
    std::fs::create_dir_all(&dir).expect("dir");
    let first = dir.join("first.txt");
    let second = dir.join("second.txt");
    std::fs::write(&first, "alpha\nbeta\n").expect("write");
    std::fs::write(&second, "gamma\ndelta\n").expect("write");
    let mut app = App::new();
    app.settings.session = vec![
        crate::app::edit::session_line::format_session_line(&first, Mode::Edit, "", ""),
        crate::app::edit::session_line::format_session_line(&second, Mode::Edit, "", ""),
    ];
    (app, first, second)
}

#[test]
fn a_restored_tab_does_not_read_its_file_until_it_is_opened() {
    let (mut app, first, second) = app_with_two_tabs("shells");
    app.restore_session();
    assert_eq!(app.tabs.len(), 2);
    // The one that was in front is a normal open: it has its text.
    assert_eq!(app.active, 1);
    assert_eq!(text_of(&app, 1), "gamma\ndelta\n");
    assert!(!app.state[1].file.unread);
    // The other is a shell: same path, no bytes.
    assert!(app.state[0].file.unread);
    assert_eq!(text_of(&app, 0), "");
    assert!(matches!(app.tabs[0].source(), Source::Direct(path) if path == &first));
    assert!(matches!(app.tabs[1].source(), Source::Direct(path) if path == &second));
}

#[test]
fn opening_a_shell_reads_it_where_it_sits() {
    let (mut app, first, _second) = app_with_two_tabs("fill");
    app.restore_session();
    app.activate(0);
    assert_eq!(app.active, 0);
    assert!(!app.state[0].file.unread);
    assert_eq!(text_of(&app, 0), "alpha\nbeta\n");
    assert_eq!(app.tabs.len(), 2, "filling a shell must not add a tab");
    assert!(matches!(app.tabs[0].source(), Source::Direct(path) if path == &first));
}

#[test]
fn a_shell_keeps_its_place_in_the_strip() {
    let (mut app, first, second) = app_with_two_tabs("order");
    app.restore_session();
    app.activate(0);
    // Still first, and the other file is still second.
    assert!(matches!(app.tabs[0].source(), Source::Direct(path) if path == &first));
    assert!(matches!(app.tabs[1].source(), Source::Direct(path) if path == &second));
}

#[test]
fn a_big_shell_keeps_the_read_it_scheduled() {
    // A file past the read-only threshold is shown from its mapping first and read into the
    // editor afterwards. An old session that recorded 只读 as the configuration must still keep
    // the read it scheduled: 只读 is no longer a configuration, only a file parameter.
    let dir = std::env::temp_dir().join("jo-lazy-big");
    std::fs::create_dir_all(&dir).expect("dir");
    let big = dir.join("big.txt");
    if !big.is_file() {
        let line = "the quick brown fox jumps over the lazy dog\n";
        let threshold = crate::READ_ONLY_BYTES as usize;
        let mut body = String::with_capacity(threshold + line.len());
        while body.len() < threshold {
            body.push_str(line);
        }
        std::fs::write(&big, body).expect("write");
    }
    let mut app = App::new();
    app.settings.session =
        vec![crate::app::edit::session_line::format_session_line(&big, Mode::View, "只读", "只读")];
    app.restore_session();
    assert!(app.state[0].view.pending_load.is_some(), "the read must survive the restore");

    // And the same when the tab is a shell that comes to the front later.
    let mut app = App::new();
    app.settings.session = vec![
        crate::app::edit::session_line::format_session_line(&big, Mode::Edit, "", ""),
        crate::app::edit::session_line::format_session_line(
            &big.with_file_name("small.txt"),
            Mode::Edit,
            "",
            "",
        ),
    ];
    std::fs::write(big.with_file_name("small.txt"), "small\n").expect("write");
    app.restore_session();
    app.activate(0);
    assert!(app.state[0].view.pending_load.is_some(), "activating must keep the read too");
}

#[test]
fn a_restored_tab_with_the_removed_read_only_choice_comes_back_as_default() {
    let dir = std::env::temp_dir().join("jo-lazy-stale-choice");
    std::fs::create_dir_all(&dir).expect("dir");
    let note = dir.join("note.txt");
    std::fs::write(&note, "hello\n").expect("write");
    let mut app = App::new();
    app.settings.session = vec![crate::app::edit::session_line::format_session_line(
        &note,
        Mode::View,
        "只读",
        "只读",
    )];
    app.restore_session();
    assert_eq!(
        crate::configure::CONFIGURES[app.resolved_config()].name(),
        "默认",
        "the removed read-only configuration falls back to the default one"
    );
    assert_eq!(app.state[0].file.forced_read_only, crate::ForcedReadOnly::None);
    assert!(!app.is_read_only(), "the old configuration name must not invent a guard or parameter");
    assert_eq!(text_of(&app, 0), "hello\n");
}
