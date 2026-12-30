//! The plain key session belongs to the active tab's configuration instance for its whole life.

use super::*;
use crate::configure::plain::session;

fn plain_config() -> usize {
    crate::CONFIGURES.iter().position(|one| one.name() == "默认").expect("the plain configuration")
}

#[test]
fn each_tab_owns_its_own_plain_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();

    app.open(fixture("session-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| session.scroll_rows = 1.0);

    app.open(fixture("session-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| {
        assert_eq!(session.scroll_rows, 0.0, "a new tab starts without the first tab's rows");
        session.scroll_rows = 2.0;
    });

    app.focus_tab(first);
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| assert_eq!(session.scroll_rows, 1.0));

    app.focus_tab(second);
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| assert_eq!(session.scroll_rows, 2.0));
    app.close_plain_session(&ctx);
}

#[test]
fn closing_the_frame_points_later_readers_at_the_live_tab() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("point-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| session.scroll_rows = 1.0);

    app.open(fixture("point-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| session.scroll_rows = 2.0);

    app.focus_tab(first);
    app.close_plain_session(&ctx);
    session::with(&ctx, |session| assert_eq!(session.scroll_rows, 1.0));
    app.focus_tab(second);
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| {
        assert_eq!(session.scroll_rows, 2.0, "switching tabs keeps each tab's own session")
    });
}

#[test]
fn switching_configuration_creates_a_fresh_plain_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    let plain = plain_config();
    let markdown =
        crate::CONFIGURES.iter().position(|one| one.name() == "Markdown").expect("markdown exists");
    app.open(fixture("switch-config.md", "# Title\n"));
    app.choose_config(plain);
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| session.scroll_rows = 5.0);

    app.choose_config(markdown);
    app.close_plain_session(&ctx);
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| {
        assert_eq!(session.scroll_rows, 0.0, "the Markdown instance does not inherit the plain tab")
    });

    app.choose_config(plain);
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| {
        assert_eq!(session.scroll_rows, 0.0, "a fresh plain instance starts empty")
    });
}

#[test]
fn a_configuration_without_a_plain_body_installs_an_empty_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("session-data.json", "{\"a\": 1}"));
    app.open_plain_session(&ctx);
    session::with(&ctx, |session| assert_eq!(session.scroll_rows, 0.0));
    assert!(
        app.instance().and_then(|render| render.plain_session_handle()).is_none(),
        "json owns no plain key session"
    );
}

#[test]
fn a_row_scroll_request_is_spent_once_and_stays_in_its_tab() {
    use crate::app::view::viewer_scroll;

    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("scroll-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.open_plain_session(&ctx);
    viewer_scroll::ask(&ctx, 3.0);

    app.open(fixture("scroll-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.open_plain_session(&ctx);
    assert_eq!(viewer_scroll::take(&ctx, 10.0), 0.0, "the second tab has nothing to scroll");

    app.focus_tab(first);
    app.open_plain_session(&ctx);
    assert_eq!(viewer_scroll::take(&ctx, 10.0), 30.0, "the first tab's rows become points");
    assert_eq!(viewer_scroll::take(&ctx, 10.0), 0.0, "a scroll request is spent once");
    app.focus_tab(second);
}
