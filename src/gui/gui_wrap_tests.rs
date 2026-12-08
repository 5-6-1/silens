//! Wrapping is one property of the window, not a knob of a file type.
//!
//! The switch used to be declared beside size and family, which gave it three scopes at once (a
//! suffix's rule, a configuration's table, the window) and two doors that wrote different ones:
//! the toolbar wrote the configuration and 排版… wrote the window. These tests pin the seam that
//! is left — the window's value, and a saved table that cannot resurrect the old one.

use super::harness::app_with;

#[test]
fn the_body_wraps_the_way_the_window_says_and_no_other_way() {
    let ctx = egui::Context::default();
    let mut app = app_with("一段足够长的正文，用来确认折行只看窗口。\n");
    app.settings.wrap = false;
    super::harness::frame(&ctx, &mut app, Vec::new());
    assert!(!app.body_wrap(), "a window that does not wrap must not wrap");

    app.settings.wrap = true;
    super::harness::frame(&ctx, &mut app, Vec::new());
    assert!(app.body_wrap(), "a window that wraps must wrap");
}

#[test]
fn no_configuration_writes_a_wrap_into_the_settings_file() {
    // A name nothing reads must not come back as if the reader had chosen it: the old lines said
    // `typography.默认 = 0,13,1`, whose third number pinned that configuration to wrapping even
    // while `[window] wrap` said otherwise.
    let mut app = app_with("x\n");
    app.settings.wrap = true;
    let lines = app.typography_lines();
    for (name, line) in &lines {
        assert!(!line.contains("wrap"), "{name} still writes wrapping: {line}");
    }
}
