//! The plain key session is lent to a frame by the active tab's configuration instance.

use super::*;
use crate::configure::plain::session;

fn plain_config() -> usize {
    crate::CONFIGURES.iter().position(|one| one.name() == "默认").expect("the plain configuration")
}

#[test]
fn each_tab_lends_its_own_plain_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();

    app.open(fixture("session-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    session::with(&ctx, |session| session.scroll_rows = 1.0);
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("session-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    session::with(&ctx, |session| {
        assert_eq!(session.scroll_rows, 0.0, "a new tab starts without the first tab's rows");
        session.scroll_rows = 2.0;
    });
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(first);
    let owner = app.open_plain_session(&ctx).expect("the first tab still has its instance");
    session::with(&ctx, |session| assert_eq!(session.scroll_rows, 1.0));
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(second);
    let owner = app.open_plain_session(&ctx).expect("the second tab still has its instance");
    session::with(&ctx, |session| assert_eq!(session.scroll_rows, 2.0));
    app.close_plain_session(&ctx, Some(owner));
}

#[test]
fn a_frame_that_switches_tabs_drops_the_old_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("switch-from.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| session.scroll_rows = 1.0);
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("switch-to.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| session.scroll_rows = 2.0);
    app.focus_tab(first);
    app.close_plain_session(&ctx, Some(owner));

    // The second tab's frame state was dropped rather than given to the first tab.
    app.focus_tab(second);
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| {
        assert_eq!(session.scroll_rows, 0.0, "the switched-away tab does not inherit old rows")
    });
    app.close_plain_session(&ctx, Some(owner));
}

#[test]
fn switching_configuration_drops_the_installed_plain_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    let plain = plain_config();
    let markdown =
        crate::CONFIGURES.iter().position(|one| one.name() == "Markdown").expect("markdown exists");
    app.open(fixture("switch-config.md", "# Title\n"));
    app.choose_config(plain);
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| session.scroll_rows = 5.0);

    app.choose_config(markdown);
    app.close_plain_session(&ctx, Some(owner));
    app.ensure_instance();

    app.choose_config(plain);
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| {
        assert_eq!(session.scroll_rows, 0.0, "a fresh plain instance starts empty")
    });
    app.close_plain_session(&ctx, Some(owner));
}

#[test]
fn a_configuration_without_a_plain_body_lends_nothing() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("session-data.json", "{\"a\": 1}"));
    assert!(app.open_plain_session(&ctx).is_none(), "json owns no plain key session");
}

#[test]
fn a_row_scroll_request_is_spent_once_and_stays_in_its_tab() {
    use crate::app::view::viewer_scroll;

    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("scroll-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    viewer_scroll::ask(&ctx, 3.0);
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("scroll-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    assert_eq!(viewer_scroll::take(&ctx, 10.0), 0.0, "the second tab has nothing to scroll");
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(first);
    let owner = app.open_plain_session(&ctx).expect("the first tab still has its instance");
    assert_eq!(viewer_scroll::take(&ctx, 10.0), 30.0, "the first tab's rows become points");
    assert_eq!(viewer_scroll::take(&ctx, 10.0), 0.0, "a scroll request is spent once");
    app.close_plain_session(&ctx, Some(owner));
    app.focus_tab(second);
}
