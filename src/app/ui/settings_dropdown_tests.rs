//! The settings dropdown owns its keys, closes on Escape or outside clicks, and writes only when
//! the reader really picks a different option.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 1500.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn text_position(output: &egui::FullOutput, wanted: &str) -> Option<Pos2> {
    fn search(shape: &egui::epaint::Shape, wanted: &str) -> Option<Pos2> {
        match shape {
            egui::epaint::Shape::Text(text) if text.galley.text() == wanted => {
                Some(text.pos + text.galley.size() * 0.5)
            }
            egui::epaint::Shape::Vec(shapes) => shapes.iter().find_map(|one| search(one, wanted)),
            _ => None,
        }
    }
    output.shapes.iter().find_map(|clipped| search(&clipped.shape, wanted))
}

fn click(ctx: &egui::Context, app: &mut crate::App, at: Pos2) {
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let _ = frame(ctx, app, vec![Event::PointerMoved(at), button(true), button(false)]);
}

fn key(key: Key) -> Vec<Event> {
    vec![Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]
}

fn draft_setting(app: &crate::App, key: &str) -> Box<crate::configure::conf::Setting> {
    app.settings_page
        .draft
        .as_ref()
        .expect("the editable document")
        .document()
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            crate::configure::conf::Item::Setting(setting) if setting.key == key => {
                Some(setting.clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing setting {key}"))
}

fn set_choice(app: &mut crate::App, key: &str, value: &str) {
    let line = draft_setting(app, key).line;
    let draft = app.settings_page.draft.as_mut().expect("the editable document");
    assert!(draft.set_now(line, Some(value)), "set {key} to {value}");
}

fn chosen(app: &crate::App, key: &str) -> String {
    draft_setting(app, key).now.unwrap_or_default()
}

#[test]
fn a_choice_opens_a_list_and_arrow_enter_picks_it() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "Follow the system  ▾").expect("the theme button");
        click(&ctx, &mut app, at);
        let opened = frame(&ctx, &mut app, Vec::new());
        assert!(
            text_position(&opened, "▸ Follow the system").is_some(),
            "the open list marks the current choice"
        );
        assert!(text_position(&opened, "   Light").is_some(), "the open list shows every choice");
        assert!(text_position(&opened, "   Dark").is_some());

        let _ = frame(&ctx, &mut app, key(Key::ArrowDown));
        let _ = frame(&ctx, &mut app, key(Key::Enter));
        assert_eq!(chosen(&app, "Theme"), "Light", "Down and Enter picked the next option");
        assert_eq!(app.settings.theme, "system", "the pick stays in the draft until Save");
        assert_eq!(
            app.settings_page.draft.as_ref().expect("the draft").validate().unwrap().theme,
            "light"
        );
        let after = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&after, "Light  ▾").is_some(), "the button shows the picked value");
        assert!(text_position(&after, "   Dark").is_none(), "Enter closed the floating list");
    });
}

#[test]
fn escape_and_outside_clicks_close_without_changing_the_value() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        set_choice(&mut app, "Theme", "Light");
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "Light  ▾").expect("the theme button");
        click(&ctx, &mut app, at);
        let opened = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&opened, "   Dark").is_some());
        let _ = frame(&ctx, &mut app, key(Key::Escape));
        assert_eq!(chosen(&app, "Theme"), "Light");
        assert!(app.settings_page.open, "closing the list must not close the settings page");
        let closed = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&closed, "   Dark").is_none(), "Escape closed the list");

        click(&ctx, &mut app, at);
        let _ = frame(&ctx, &mut app, Vec::new());
        click(&ctx, &mut app, Pos2::new(880.0, 1480.0));
        let after = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&after, "   Dark").is_none(), "a click outside closed the list");
        assert_eq!(chosen(&app, "Theme"), "Light", "closing never picks an option by itself");
    });
}

#[test]
fn a_clicked_option_is_applied_once() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        set_choice(&mut app, "Theme", "Light");
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "Light  ▾").expect("the theme button");
        click(&ctx, &mut app, at);
        let opened = frame(&ctx, &mut app, Vec::new());
        let dark = text_position(&opened, "   Dark").expect("the Dark option");
        click(&ctx, &mut app, dark);
        assert_eq!(chosen(&app, "Theme"), "Dark");
        assert_eq!(app.settings.theme, "system", "the live theme is unchanged until Save");
        let after = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&after, "Dark  ▾").is_some());
        assert!(text_position(&after, "   Light").is_none(), "a pick closes the list");
    });
}

#[test]
fn keymode_is_on_the_same_dropdown() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.settings.key_mode = crate::settings::KeyMode::Helix;
        app.open_settings();
        app.settings_page.draft =
            Some(crate::settings::settings::draft::Draft::new(app.settings.render()));
        set_choice(&mut app, "key.mode", "normal");
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "normal  ▾").expect("the keys button");
        click(&ctx, &mut app, at);
        let _ = frame(&ctx, &mut app, Vec::new());
        let _ = frame(&ctx, &mut app, key(Key::ArrowDown));
        let _ = frame(&ctx, &mut app, key(Key::Enter));
        assert_eq!(chosen(&app, "key.mode"), "helix");
        assert_eq!(
            app.settings_page.draft.as_ref().expect("the draft").validate().unwrap().key_mode,
            crate::settings::KeyMode::Helix
        );
    });
}
