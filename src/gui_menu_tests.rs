//! One label column for every row of a menu.
//!
//! The bug this pins down was visible as a single row out of line: `主题` (and `最近打开`) were
//! drawn by egui's own `menu_button`, whose label sits at the popup's content edge, while every
//! other row is painted here starting at `TEXT_INSET`. At 1.5× that was 18 px — measured in the
//! screenshot, 376 against 394 — and it was reported four times before anyone measured it.
//!
//! So the test asks the frame where each label was actually painted, rather than trusting that
//! the source "looks the same".

use egui::{Pos2, Rect, vec2};

/// Where every row label of the 视图 menu was painted, left edge only.
///
/// Rows are the text painted at the row font size; a variant label ("关闭自动换行" instead of
/// "自动换行") therefore does not have to be listed here, and a row that forgot to say which
/// widget it is cannot slip in at a different x.
fn label_lefts(app: &mut crate::App) -> Vec<(String, f32)> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        ..Default::default()
    };
    let mut action = None;
    let output = ctx.run_ui(input, |ui| app.view_menu(ui, &mut action));
    let mut lefts: Vec<(String, f32)> = Vec::new();
    for clipped in &output.shapes {
        let egui::epaint::Shape::Text(text) = &clipped.shape else {
            continue;
        };
        if (text.galley.job.sections[0].format.font_id.size - 12.5).abs() < 0.01 {
            lefts.push((text.galley.text().to_owned(), text.pos.x));
        }
    }
    lefts
}

#[test]
fn every_row_of_the_view_menu_starts_on_the_same_line() {
    let mut app = crate::App::new();
    let lefts = label_lefts(&mut app);
    assert!(lefts.len() >= 10, "the menu's rows should have been painted: {lefts:?}");
    assert!(lefts.iter().any(|(text, _)| text == "主题"), "主题 should be one of them: {lefts:?}");
    let first = lefts[0].1;
    let off: Vec<_> = lefts.iter().filter(|(_, x)| (x - first).abs() > 0.01).collect();
    assert!(off.is_empty(), "rows out of line, first label at {first}: {off:?}");
}

#[test]
fn a_submenu_label_is_painted_by_the_same_code_as_a_row() {
    // The regression was a widget swap, not a number: `menu_button` inside a popup. Counting it
    // in the menu sources is the cheapest way to keep it from coming back.
    let view = include_str!("app/menu_view.rs");
    assert!(
        !view.contains("menu_button("),
        "the 视图 menu must draw its submenus with menu_submenu"
    );
    let menu = include_str!("app/menu.rs");
    assert_eq!(
        menu.matches("ui.menu_button(").count(),
        4,
        "only the menu bar's four top-level entries may be egui menu buttons"
    );
}
