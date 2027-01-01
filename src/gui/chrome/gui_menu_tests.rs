//! The View menu owns the quick view choices; long-lived preferences stay on the settings page.
//!
//! The rows are still measured where they were painted. The bug this keeps out: a row drawn by
//! egui's own `menu_button` sat at the popup's content edge while every hand-painted row started
//! at `TEXT_INSET`; at 1.5x that was an 18-point misalignment.

use egui::{Pos2, Rect, vec2};

fn view_words(app: &mut crate::App) -> (Vec<(String, f32)>, Vec<String>) {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        ..Default::default()
    };
    let mut action = None;
    let output = crate::test_frame::run(&ctx, input, |ui| {
        // Lay it out in the same justified column a popup menu gives its rows; the bare test
        // frame would otherwise offer the whole window as the popup's width.
        let _menu = ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_size(Pos2::new(40.0, 40.0), vec2(152.0, 600.0)))
                .layout(egui::Layout::top_down_justified(egui::Align::Min)),
            |ui| {
                app.view_menu(ui, &mut action);
            },
        );
    });
    let mut rows = Vec::new();
    let mut words = Vec::new();
    for clipped in &output.shapes {
        let egui::epaint::Shape::Text(text) = &clipped.shape else {
            continue;
        };
        let word = text.galley.text().to_owned();
        if (text.galley.job.sections[0].format.font_id.size - 12.5).abs() < 0.01 {
            rows.push((word.clone(), text.pos.x));
        }
        words.push(word);
    }
    (rows, words)
}

#[test]
fn every_row_of_the_view_menu_starts_on_the_same_line() {
    let mut app = crate::App::new();
    let (lefts, _) = view_words(&mut app);
    assert!(lefts.len() >= 5, "the menu's rows should have been painted: {lefts:?}");
    assert!(
        lefts.iter().any(|(text, _)| text == "符号大纲"),
        "符号大纲 should be one of them: {lefts:?}"
    );
    assert!(
        lefts.iter().any(|(text, _)| text == "消息历史"),
        "消息历史 should be one of them: {lefts:?}"
    );
    let first = lefts[0].1;
    let off: Vec<_> = lefts.iter().filter(|(_, x)| (x - first).abs() > 0.01).collect();
    assert!(off.is_empty(), "rows out of line, first label at {first}: {off:?}");
}

/// With no file open, 视图 must still draw: `body_wrap` indexed the empty tab table whenever
/// wrapping was on, so opening the menu panicked before a row could be chosen.
#[test]
fn the_view_menu_opens_with_no_file_even_when_wrapping_is_on() {
    let mut app = crate::App::new();
    assert!(app.tabs.is_empty(), "the test starts with no file");
    app.settings.wrap = true;
    let (_, labels) = view_words(&mut app);
    assert!(
        labels.iter().any(|label| label == "符号大纲"),
        "the View menu should be drawn: {labels:?}"
    );
    let ctx = egui::Context::default();
    app.apply(crate::Action::Wrap, &ctx);
    assert!(!app.settings.wrap, "the wrap switch should still toggle with no file");
    app.show_font_sheet = true;
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        ..Default::default()
    };
    let mut action = None;
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        app.view_menu(ui, &mut action);
        app.config_menu(ui);
        app.font_sheet(ui);
    });
}

/// Pressing these changes the window at once and remembers it in view.conf; the settings page
/// owns only the long-lived choices, so it keeps no second copy of these.
#[test]
fn quick_view_choices_live_in_the_view_menu() {
    let mut app = crate::App::new();
    let (_, labels) = view_words(&mut app);
    for kept in ["字体", "字号", "页面亮度", "界面语言", "自动换行", "主题", "总在最前"]
    {
        assert!(labels.iter().any(|label| label == kept), "{kept} is not in the menu: {labels:?}");
    }
    // The size and brightness steppers must actually show their numbers, not leave blank space.
    assert!(labels.iter().any(|label| label == "13"), "the font size is not painted: {labels:?}");
    assert!(labels.iter().any(|label| label == "0"), "the brightness is not painted: {labels:?}");
    let ids =
        crate::settings::settings::fields::ALL.iter().map(|field| field.id).collect::<Vec<_>>();
    for id in [
        crate::settings::settings::fields::FieldId::Theme,
        crate::settings::settings::fields::FieldId::Brightness,
        crate::settings::settings::fields::FieldId::FontSize,
        crate::settings::settings::fields::FieldId::Wrap,
        crate::settings::settings::fields::FieldId::Lang,
    ] {
        assert!(ids.contains(&id), "{id:?} has no field at all");
        assert!(
            crate::settings::settings::fields::immediate(id),
            "{id:?} is not owned by view.conf"
        );
    }
    // Loading a large file whole is a long-lived editing habit, so it stays on the settings page.
    assert!(ids.contains(&crate::settings::settings::fields::FieldId::AutoLoadLarge));
    // The old toggle wording is gone for good; the remaining switches tick one way.
    for gone in ["关闭自动换行", "开", "关"] {
        assert!(!labels.iter().any(|label| label == gone), "{gone} is gone: {labels:?}");
    }
    // Language services moved into the configuration popup; 视图 must not draw a second switch.
    assert!(
        !labels.iter().any(|label| label == "语言服务"),
        "language services belong to the configuration popup now: {labels:?}"
    );
}

#[test]
fn the_help_sheet_lists_the_keys_the_code_answers() {
    use crate::app::shortcuts;
    let normal = shortcuts::sections(false);
    let titles: Vec<_> = normal.iter().map(|section| section.title).collect();
    assert_eq!(titles, ["shortcut-sec-file", "shortcut-sec-edit", "shortcut-sec-view"]);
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
        app.ensure_instance();
        let helix = app.settings.key_mode == crate::settings::KeyMode::Helix;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
            ..Default::default()
        };
        crate::app::helix_run::publish(app.session_mut().expect("a mode session"), helix);
        let output = crate::test_frame::run(&ctx, input, |ui| {
            let rect = ui.max_rect();
            app.status_strip(ui.ctx(), rect);
        });
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::epaint::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    let mut app = crate::gui::harness::app_with("");
    app.settings.key_mode = crate::settings::KeyMode::Normal;
    assert!(!strip_words(&mut app).iter().any(|word| word == "NOR"));
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let words = strip_words(&mut app);
    assert!(words.iter().any(|word| word == "NOR"), "the mode is not named: {words:?}");
    assert!(words.iter().any(|word| word == "1 sel"), "no selection count: {words:?}");
}

#[test]
fn a_submenu_label_is_painted_by_the_same_code_as_a_row() {
    // The regression was a widget swap, not a number: `menu_button` inside a popup. Counting it
    // in the menu sources is the cheapest way to keep it from coming back.
    let view = include_str!("../../app/ui/menus/menu_view.rs");
    assert!(
        !view.contains("menu_button("),
        "the 视图 menu must not borrow egui's menu button rows"
    );
    assert!(
        !view.contains("ComboBox") && !view.contains("Checkbox"),
        "no preference control returned to the menu"
    );
    let menu = include_str!("../../app/ui/menus/menu.rs");
    assert_eq!(
        menu.matches("ui.menu_button(").count(),
        2,
        "two top-level entries are plain menu buttons"
    );
    assert_eq!(menu.matches("MenuButton::new(").count(), 1, "视图 is the one custom MenuButton");
    assert!(
        menu.contains("CloseOnClickOutside"),
        "视图 stays built to survive a press inside itself"
    );
}

/// The row a menu draws must be the popup's width, not the screen's.
#[test]
fn a_menu_row_is_the_popups_width_and_not_the_screens() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        ..Default::default()
    };
    let mut app = crate::App::new();
    let mut action = None;
    let output = crate::test_frame::run(&ctx, input, |ui| app.view_menu(ui, &mut action));
    let mut rights: Vec<f32> = Vec::new();
    for clipped in &output.shapes {
        let egui::epaint::Shape::Text(text) = &clipped.shape else {
            continue;
        };
        if (text.galley.job.sections[0].format.font_id.size - 11.5).abs() < 0.01 {
            rights.push(text.pos.x + text.galley.size().x);
        }
    }
    assert!(!rights.is_empty(), "the menu paints a grey column: {:?}", rights);
    let widest = rights.iter().cloned().fold(f32::MIN, f32::max);
    assert!(
        widest <= crate::App::MENU_W,
        "the grey column ends at {widest}, past the {}-point popup",
        crate::App::MENU_W
    );
}
