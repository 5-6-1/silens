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

/// With no file open, 视图 must still draw: `body_wrap` indexed the empty tab table whenever
/// wrapping was on, so opening the menu panicked before a row could be chosen.
#[test]
fn the_view_menu_opens_with_no_file_even_when_wrapping_is_on() {
    let mut app = crate::App::new();
    assert!(app.tabs.is_empty(), "the test starts with no file");
    app.settings.wrap = true;
    let labels: Vec<String> = label_lefts(&mut app).into_iter().map(|(text, _)| text).collect();
    assert!(
        labels.iter().any(|label| label == "自动换行"),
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

/// Every word a frame of the 视图 menu painted, whatever size it was drawn at.
fn all_words(app: &mut crate::App) -> Vec<String> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        ..Default::default()
    };
    let mut action = None;
    let output = crate::test_frame::run(&ctx, input, |ui| app.view_menu(ui, &mut action));
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::epaint::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// 视图 states its three appearance answers in place: the family by name in the grey column,
/// and each stepper's number between its two ends.
#[test]
fn the_view_menu_states_the_family_and_the_two_numbers() {
    let mut app = crate::App::new();
    let words = all_words(&mut app);
    for wanted in ["字体", "字号", "页面亮度"] {
        assert!(words.iter().any(|word| word == wanted), "{wanted} is missing: {words:?}");
    }
    // The family's answer sits in the row's grey column, not in the label.
    assert!(words.iter().any(|word| word == "等宽"), "the family should name itself: {words:?}");
    assert!(
        words.iter().any(|word| word == &format!("{}", app.settings.font_size.round() as i32)),
        "the size should be stated: {words:?}"
    );
    assert!(
        words.iter().any(|word| word == &app.settings.brightness.to_string()),
        "the brightness should be stated: {words:?}"
    );
}

#[test]
fn the_help_sheet_lists_the_keys_the_code_answers() {
    use crate::app::shortcuts;
    let normal = shortcuts::sections(false);
    // The titles are catalogue keys now: the sheet is translated, the table is not.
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
        2,
        "two top-level entries are plain menu buttons"
    );
    // 视图 is the exception, and for a reason a number can hold: it carries steppers, so it is
    // built with `MenuButton` and `CloseOnClickOutside` — a popup that closes on the first of
    // two presses turns one nudge of 字号 into two openings.
    assert_eq!(
        menu.matches("MenuButton::new(").count(),
        1,
        "视图 must stay open while a stepper in it is used"
    );
    assert!(menu.contains("menu-view"), "the one MenuButton is 视图");
    assert!(menu.contains("CloseOnClickOutside"), "视图 is built to survive a press inside itself");
}

/// The row a menu draws must be the popup's width, not the screen's.
///
/// The bug: a row filled `ui.available_width()`, and egui hands a brand-new popup the whole
/// screen — so the first frame pinned every menu at `MAX_ROW`, 420 pt of card for rows of 200,
/// and the grey column floated a hand's width short of the card's edge. The reader reported it
/// as "又变太宽了". A row's right edge is where its shortcut is painted, so that is what is
/// measured here: in a 900-point window the answer column must sit at the popup's edge.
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
        // 11.5 is the grey column's size, whatever it says.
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

#[test]
fn a_language_row_ticks_only_the_answer() {
    // One character of meaning: the off state passed `Glyph::Check` as its own glyph, so all
    // eleven rows drew a tick and the tick said nothing at all. A tick means "this one", so the
    // slot is empty when it is not.
    let view = include_str!("../app/ui/menu_view.rs");
    assert!(
        !view.contains("tick(Glyph::Check"),
        "a language row passes the tick as its off state again"
    );
    assert_eq!(
        view.matches("then_some(Glyph::Check)").count(),
        2,
        "the follow-the-system row and the language rows"
    );
}

/// The arrow of a row that opens a list sits at the row's right edge, after the answer — and the
/// whole row is the target, not just its label.
///
/// The bug the reader reported: `界面语言 ‹arrow› ……… 简体中文`, with only the label pressable.
/// egui's `menu_button` draws the arrow as `right_text` of the *button*, and the button stopped
/// where the grey answer column began. So the arrow is measured here, not the source: it must be
/// past the answer's right edge and inside the popup's edge.
#[test]
fn a_submenu_row_puts_the_arrow_after_the_answer_and_answers_anywhere() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        ..Default::default()
    };
    let mut app = crate::App::new();
    let mut action = None;
    let output = crate::test_frame::run(&ctx, input, |ui| app.view_menu(ui, &mut action));
    let mut answers: Vec<Rect> = Vec::new();
    let mut arrows: Vec<Rect> = Vec::new();
    for clipped in &output.shapes {
        match &clipped.shape {
            egui::epaint::Shape::Text(text)
                if (text.galley.job.sections[0].format.font_id.size - 11.5).abs() < 0.01 =>
            {
                answers.push(text.galley.rect.translate(text.pos.to_vec2()));
            }
            // The arrow is the small rotated triangle egui's own submenu button paints.
            egui::epaint::Shape::Path(path) if path.points.len() <= 4 && path.closed => {
                arrows.push(path.visual_bounding_rect());
            }
            _ => {}
        }
    }
    assert!(!arrows.is_empty(), "a row with a list behind it draws its arrow");
    for arrow in &arrows {
        assert!(
            arrow.right() <= crate::App::MENU_W - 3.0,
            "the arrow at {arrow:?} overflows the {}-point popup",
            crate::App::MENU_W
        );
        // Every arrow ends the row it belongs to, so it must sit right of some answer column.
        let answered = answers.iter().any(|text| text.right() <= arrow.left() + 0.5);
        assert!(answered, "the arrow at {arrow:?} is left of every answer: {answers:?}");
    }
    let row = include_str!("../app/ui/menu_row.rs");
    assert!(!row.contains("ui.menu_button("), "a submenu row borrows egui's button again");
    assert!(row.contains("Sense::click()"), "a submenu row must answer a press");
    assert!(row.contains("SubMenu::new().show("), "a submenu row must use egui's submenu state");
}
