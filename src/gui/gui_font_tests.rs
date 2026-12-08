//! The window names the body family and size, one choice for every page.
//!
//! They used to be a configuration's parameters (and before that, a per-suffix rule), so the same
//! window drew a Markdown page and a log at different sizes. The rule that is left: the window
//! names it, `rule.<后缀>.<key>` may still override it for one suffix, and nothing else does.

use super::harness::{app_with, frame};

#[test]
fn the_body_family_is_the_windows_unless_a_suffix_rule_asks_otherwise() {
    let ctx = egui::Context::default();
    let mut app = app_with("x\n");
    app.settings.font = 2;
    app.settings.font_size = 15.0;
    frame(&ctx, &mut app, Vec::new());
    let window = crate::app::typography::Family::from_code(2.0).font_id(15.0);
    assert_eq!(app.body_font(), window, "the window's family and size draw the body");

    // One suffix can still say otherwise; that is what `rule.<后缀>.font` writes.
    let index = app.resolved_config();
    app.config_values[index].insert("font", 1.0);
    frame(&ctx, &mut app, Vec::new());
    let rule = crate::app::typography::Family::from_code(1.0).font_id(15.0);
    assert_eq!(app.body_font(), rule, "a suffix rule is the override that is left");
}

#[test]
fn a_size_beside_a_family_survives_the_text_block() {
    // `[window] font` is a number like the rest of the file, so it reads back as one.
    let text = "[window]\nfont_size = 17\nfont = 3\n";
    let settings = crate::settings::Settings::parse(text);
    assert_eq!(settings.font_size, 17.0);
    assert_eq!(settings.font, 3);
    let back = crate::settings::Settings::parse(&settings.render());
    assert_eq!(back.font, 3, "written, then read back");
    assert_eq!(back.font_size, 17.0);
}
