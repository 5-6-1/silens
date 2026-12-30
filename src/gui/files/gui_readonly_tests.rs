//! What stays visible when a configuration refuses a change.
//!
//! Two promises: a read-only page still shows the reader where the caret is (a block over the
//! character and a soft band behind the row), and switching configuration changes the rules the
//! text is drawn under — never the text, so unsaved words survive the switch.

use super::gui_caret_tests::{app_with, frame};

/// Every filled rectangle the frame painted, with the colour it used.
fn bands(out: &egui::FullOutput) -> Vec<(egui::Rect, egui::Color32)> {
    let mut found = Vec::new();
    for clipped in &out.shapes {
        walk(&clipped.shape, &mut found);
    }
    found
}

fn walk(shape: &egui::Shape, found: &mut Vec<(egui::Rect, egui::Color32)>) {
    match shape {
        egui::Shape::Rect(rect) => found.push((rect.rect, rect.fill)),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, found)),
        _ => {}
    }
}

#[test]
fn a_read_only_page_still_shows_where_the_caret_is() {
    let mut app = app_with("alpha beta\nsecond line\n");
    // The Helix painter draws its own block, so the case has to sit in the classic key mode to
    // prove that the plain page paints the caret on a page that refuses edits.
    app.settings.key_mode = crate::settings::KeyMode::Normal;
    app.set_parameter("readonly", 1.0);
    assert_eq!(app.mode, crate::Mode::Edit, "readonly is an editable configuration");
    assert!(app.is_read_only() && !app.editable(), "the tab refuses edits through its parameter");

    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    let painted = bands(&frame(&ctx, &mut app, Vec::new()));

    // Helix paints a block over the character, the plain page a thin line: both are one narrow
    // rectangle in the caret's colour, and both must appear on a page that refuses edits.
    let palette = crate::theme::active();
    let caret = painted.iter().any(|(rect, fill)| {
        (*fill == palette.cursor() || *fill == palette.text)
            && rect.width() >= 1.0
            && rect.width() <= 14.0
            && rect.height() > 12.0
    });
    assert!(caret, "the caret is drawn on a read-only page too: {painted:?}");
}

#[test]
fn switching_configuration_keeps_what_is_not_saved_yet() {
    let mut app = app_with("alpha beta\n");
    if let Some(doc) = app.state[0].edit.editor.as_mut() {
        let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(0, 0, "typed ")]);
    }
    let markdown = crate::configure::by_name("Markdown").expect("a markdown configuration");

    app.switch_config(markdown);

    let kept =
        app.state[0].edit.editor.as_ref().map(|doc| doc.text().into_owned()).unwrap_or_default();
    assert_eq!(kept, "typed alpha beta\n", "a switch changes the rules, not the text");
}

#[test]
fn the_helix_parameter_follows_the_window_key_mode() {
    let mut app = app_with("alpha beta\n");
    app.settings.key_mode = crate::settings::KeyMode::Normal;
    assert_eq!(app.active_value("helix"), Some(0.0));

    app.set_parameter("helix", 1.0);
    assert_eq!(app.settings.key_mode, crate::settings::KeyMode::Helix);
    assert_eq!(app.active_key_mode(), crate::settings::KeyMode::Helix);
    assert_eq!(app.active_value("helix"), Some(1.0));

    app.set_parameter("helix", 0.0);
    assert_eq!(app.settings.key_mode, crate::settings::KeyMode::Normal);
    assert_eq!(app.active_value("helix"), Some(0.0));
}
