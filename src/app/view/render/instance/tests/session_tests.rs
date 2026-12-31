//! The plain key session belongs to the active tab's configuration instance for its whole life.

use super::*;

fn plain_config() -> usize {
    crate::CONFIGURES.iter().position(|one| one.name() == "默认").expect("the plain configuration")
}

#[test]
fn each_tab_owns_its_own_plain_session() {
    let mut app = crate::App::new();

    app.open(fixture("session-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    app.session_mut().expect("the first instance").scroll_rows = 1.0;

    app.open(fixture("session-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    {
        let session = app.session_mut().expect("the second instance");
        assert_eq!(session.scroll_rows, 0.0, "a new tab starts without the first tab's rows");
        session.scroll_rows = 2.0;
    }

    app.focus_tab(first);
    assert_eq!(app.session().expect("the first instance").scroll_rows, 1.0);

    app.focus_tab(second);
    assert_eq!(app.session().expect("the second instance").scroll_rows, 2.0);
}

#[test]
fn switching_tabs_keeps_each_tabs_session_with_its_viewer() {
    let mut app = crate::App::new();
    app.open(fixture("point-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    app.session_mut().expect("the first instance").scroll_rows = 1.0;

    app.open(fixture("point-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    app.session_mut().expect("the second instance").scroll_rows = 2.0;

    app.focus_tab(first);
    assert_eq!(app.session().expect("the first instance").scroll_rows, 1.0);
    app.focus_tab(second);
    assert_eq!(
        app.session().expect("the second instance").scroll_rows,
        2.0,
        "switching tabs keeps each tab's own session"
    );
}

#[test]
fn switching_configuration_creates_a_fresh_plain_session() {
    let mut app = crate::App::new();
    let plain = plain_config();
    let markdown =
        crate::CONFIGURES.iter().position(|one| one.name() == "Markdown").expect("markdown exists");
    app.open(fixture("switch-config.md", "# Title\n"));
    app.choose_config(plain);
    app.ensure_instance();
    app.session_mut().expect("the plain instance").scroll_rows = 5.0;

    app.choose_config(markdown);
    app.ensure_instance();
    assert_eq!(
        app.session().expect("the Markdown instance").scroll_rows,
        0.0,
        "the Markdown instance does not inherit the plain tab"
    );

    app.choose_config(plain);
    app.ensure_instance();
    assert_eq!(
        app.session().expect("the plain instance").scroll_rows,
        0.0,
        "a fresh plain instance starts empty"
    );
}

#[test]
fn a_configuration_without_a_plain_body_still_owns_an_empty_session() {
    let mut app = crate::App::new();
    app.open(fixture("session-data.json", "{\"a\": 1}"));
    app.ensure_instance();
    assert_eq!(app.session().expect("the json instance").scroll_rows, 0.0);
    assert!(app.instance().is_some(), "the json instance still exists with an empty session");
}

#[test]
fn a_row_scroll_request_is_spent_once_and_stays_in_its_tab() {
    use crate::configure::viewer_scroll;

    let mut app = crate::App::new();
    app.open(fixture("scroll-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    crate::configure::plain::session::ask_scroll_rows(
        app.session_mut().expect("the first instance"),
        3.0,
    );

    app.open(fixture("scroll-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    assert_eq!(
        viewer_scroll::take(app.session_mut().expect("the second instance"), 10.0),
        0.0,
        "the second tab has nothing to scroll"
    );

    app.focus_tab(first);
    assert_eq!(
        viewer_scroll::take(app.session_mut().expect("the first instance"), 10.0),
        30.0,
        "the first tab's rows become points"
    );
    assert_eq!(
        viewer_scroll::take(app.session_mut().expect("the first instance"), 10.0),
        0.0,
        "a scroll request is spent once"
    );
    app.focus_tab(second);
}
