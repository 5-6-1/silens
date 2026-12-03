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
    let output = crate::test_frame::run(&ctx, input, |ui| app.view_menu(ui, &mut action));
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
    // The key map used to be reachable only by editing `settings.conf`, so it is checked here
    // like any other row: if it ever loses its place in the menu, the reader has no door again.
    assert!(lefts.iter().any(|(text, _)| text == "键位"), "键位 should be one of them: {lefts:?}");
    let first = lefts[0].1;
    let off: Vec<_> = lefts.iter().filter(|(_, x)| (x - first).abs() > 0.01).collect();
    assert!(off.is_empty(), "rows out of line, first label at {first}: {off:?}");
}

/// The help sheet prints one line per key; both halves of a line must be painted, and the sheet
/// must name the keys the mode actually uses.
#[test]
fn the_view_menu_states_a_toggle_one_way() {
    // Three conventions lived in one popup: 自动换行 renamed itself to "关闭自动换行",
    // 大文件自动载入 / 全屏 / 永远置顶 wrote 开/关 in the shortcut column, and 侧边栏 said
    // nothing. Now every toggle ticks its icon slot, so no row may carry the old wording.
    let mut app = crate::App::new();
    let labels: Vec<String> = label_lefts(&mut app).into_iter().map(|(text, _)| text).collect();
    for gone in ["关闭自动换行", "开", "关"] {
        assert!(!labels.iter().any(|label| label == gone), "{gone} is gone: {labels:?}");
    }
    assert!(labels.iter().any(|label| label == "自动换行"), "{labels:?}");
}

#[test]
fn the_help_sheet_lists_the_keys_the_code_answers() {
    use crate::app::shortcuts;
    let normal = shortcuts::sections(false);
    let titles: Vec<_> = normal.iter().map(|section| section.title).collect();
    assert_eq!(titles, ["文件", "编辑", "视图"]);
    let helix = shortcuts::sections(true);
    assert_eq!(helix.len(), normal.len() + 1);

    let keys = |sections: &[&shortcuts::Section]| -> Vec<String> {
        sections
            .iter()
            .flat_map(|section| section.lines.iter())
            .map(|line| line.keys.to_owned())
            .collect()
    };
    let sheet = keys(&normal);
    for chord in ["Ctrl+S", "Ctrl+F", "Ctrl+H", "Ctrl+B", "Ctrl+E", "F1"] {
        assert!(sheet.iter().any(|line| line.contains(chord)), "{chord} is missing");
    }
    let mode = keys(&helix);
    // Helix's own verbs, not vim's: a normal-mode cursor is one character, `x` takes the line
    // and `d` deletes what is selected.
    for chord in ["Esc", "x", "d / c / y", "p / P", "u / U", "gh / gl / gs"] {
        assert!(mode.iter().any(|line| line.contains(chord)), "{chord} is missing");
    }
}

/// The strip has to say which mode the keys are in. In Helix, typing does not type until `i`,
/// and a mode the reader cannot see is a trap.
#[test]
fn the_strip_says_which_mode_the_keys_are_in() {
    fn strip_words(app: &mut crate::App) -> Vec<String> {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
            ..Default::default()
        };
        // The body publishes whether the mode owns the keyboard; the strip reads that, so the
        // test has to publish the same way a frame does.
        crate::app::helix_run::publish(
            &ctx,
            app.settings.key_mode == crate::settings::KeyMode::Helix,
        );
        let output = crate::test_frame::run(&ctx, input, |ui| {
            let rect = ui.max_rect();
            app.status_strip(ui.ctx(), rect);
        });
        let mut words = Vec::new();
        for clipped in &output.shapes {
            if let egui::epaint::Shape::Text(text) = &clipped.shape {
                words.push(text.galley.text().to_owned());
            }
        }
        words
    }

    let mut app = crate::App::new();
    app.settings.key_mode = crate::settings::KeyMode::Normal;
    assert!(!strip_words(&mut app).iter().any(|word| word == "NOR"));

    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let words = strip_words(&mut app);
    // hx's three-character codes, not the Chinese names: the strip is a copy of its status
    // line, and `1 sel` is the other half of what that line says.
    assert!(words.iter().any(|word| word == "NOR"), "the mode is not named: {words:?}");
    assert!(words.iter().any(|word| word == "1 sel"), "no selection count: {words:?}");
}

#[test]
fn a_submenu_label_is_painted_by_the_same_code_as_a_row() {
    // The regression was a widget swap, not a number: `menu_button` inside a popup. Counting it
    // in the menu sources is the cheapest way to keep it from coming back.
    let view = include_str!("../app/ui/menu_view.rs");
    assert!(
        !view.contains("menu_button("),
        "the 视图 menu must draw its submenus with menu_submenu"
    );
    let menu = include_str!("../app/ui/menu.rs");
    assert_eq!(
        menu.matches("ui.menu_button(").count(),
        3,
        "only the menu bar's top-level entries may be egui menu buttons"
    );
}
