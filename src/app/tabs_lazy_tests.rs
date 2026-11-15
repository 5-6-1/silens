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
        crate::app::session::format_session_line(&first, Mode::Edit, "", ""),
        crate::app::session::format_session_line(&second, Mode::Edit, "", ""),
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
