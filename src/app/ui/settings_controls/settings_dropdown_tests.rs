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

fn wheel(ctx: &egui::Context, app: &mut crate::App, delta: f32) -> egui::FullOutput {
    let _ = frame(
        ctx,
        app,
        vec![
            Event::PointerMoved(Pos2::new(700.0, 700.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, delta),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(ctx, app, Vec::new())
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
fn the_list_hugs_its_widest_option_instead_of_the_page() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let _ = frame(&ctx, &mut app, Vec::new());
        let _ = frame(&ctx, &mut app, Vec::new());
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "auto  ▾").unwrap();
        click(&ctx, &mut app, at);
        let opened = frame(&ctx, &mut app, Vec::new());
        let mut texts = Vec::new();
        let mut rects = Vec::new();
        fn walk(
            shape: &egui::epaint::Shape, texts: &mut Vec<(String, egui::Rect)>,
            rects: &mut Vec<egui::Rect>,
        ) {
            match shape {
                egui::epaint::Shape::Text(t) => texts
                    .push((t.galley.text().to_owned(), t.galley.rect.translate(t.pos.to_vec2()))),
                egui::epaint::Shape::Rect(r) => rects.push(r.rect),
                egui::epaint::Shape::Vec(v) => {
                    for shape in v {
                        walk(shape, texts, rects);
                    }
                }
                _ => {}
            }
        }
        for clipped in &opened.shapes {
            walk(&clipped.shape, &mut texts, &mut rects);
        }
        let options: Vec<_> = texts
            .iter()
            .filter(|(text, _)| {
                ["▸ auto", "   glow", "   wgpu", "   software"].contains(&text.as_str())
            })
            .map(|(_, rect)| *rect)
            .collect();
        assert_eq!(options.len(), 4, "all four renderer options are drawn");
        let text_box = options.iter().fold(Rect::NOTHING, |all, rect| all.union(*rect));
        let popup = rects
            .iter()
            .filter(|rect| rect.width() < 200.0 && rect.contains_rect(text_box))
            .min_by(|a, b| a.min.x.total_cmp(&b.min.x))
            .expect("the painted popup around the options");
        let left = text_box.min.x - popup.min.x;
        let right = popup.max.x - text_box.max.x;
        assert!(left <= 12.0, "only a little room before the longest option: {left}");
        assert!(right <= 12.0, "only a little room after the longest option: {right}");
        assert!(
            popup.width() <= text_box.width() + 24.0,
            "the list is sized to its content: {} vs {}",
            popup.width(),
            text_box.width()
        );
        assert!(popup.max.x <= 901.0, "the list stays inside the right screen edge");
    });
}

#[test]
fn a_choice_opens_a_list_and_arrow_enter_picks_it() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "auto  ▾").expect("the renderer button");
        click(&ctx, &mut app, at);
        let opened = frame(&ctx, &mut app, Vec::new());
        assert!(
            text_position(&opened, "▸ auto").is_some(),
            "the open list marks the current choice"
        );
        assert!(text_position(&opened, "   glow").is_some(), "the open list shows every choice");
        assert!(text_position(&opened, "   wgpu").is_some());

        let _ = frame(&ctx, &mut app, key(Key::ArrowDown));
        let _ = frame(&ctx, &mut app, key(Key::Enter));
        assert_eq!(chosen(&app, "Renderer"), "glow", "Down and Enter picked the next option");
        assert_eq!(app.settings.renderer, "auto", "the pick stays in the draft until Save");
        assert_eq!(
            app.settings_page.draft.as_ref().expect("the draft").validate().unwrap().renderer,
            "glow"
        );
        let after = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&after, "glow  ▾").is_some(), "the button shows the picked value");
        assert!(text_position(&after, "   wgpu").is_none(), "Enter closed the floating list");
    });
}

#[test]
fn escape_and_outside_clicks_close_without_changing_the_value() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        set_choice(&mut app, "Renderer", "glow");
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "glow  ▾").expect("the renderer button");
        click(&ctx, &mut app, at);
        let opened = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&opened, "   wgpu").is_some());
        let _ = frame(&ctx, &mut app, key(Key::Escape));
        assert_eq!(chosen(&app, "Renderer"), "glow");
        assert!(app.settings_page.open, "closing the list must not close the settings page");
        let closed = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&closed, "   wgpu").is_none(), "Escape closed the list");

        click(&ctx, &mut app, at);
        let _ = frame(&ctx, &mut app, Vec::new());
        click(&ctx, &mut app, Pos2::new(880.0, 1480.0));
        let after = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&after, "   wgpu").is_none(), "a click outside closed the list");
        assert_eq!(chosen(&app, "Renderer"), "glow", "closing never picks an option by itself");
    });
}

#[test]
fn a_clicked_option_is_applied_once() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        set_choice(&mut app, "Renderer", "glow");
        let output = frame(&ctx, &mut app, Vec::new());
        let at = text_position(&output, "glow  ▾").expect("the renderer button");
        click(&ctx, &mut app, at);
        let opened = frame(&ctx, &mut app, Vec::new());
        let wgpu = text_position(&opened, "   wgpu").expect("the wgpu option");
        click(&ctx, &mut app, wgpu);
        assert_eq!(chosen(&app, "Renderer"), "wgpu");
        assert_eq!(app.settings.renderer, "auto", "the live renderer is unchanged until Save");
        let after = frame(&ctx, &mut app, Vec::new());
        assert!(text_position(&after, "wgpu  ▾").is_some());
        assert!(text_position(&after, "   software").is_none(), "a pick closes the list");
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
            Some(crate::settings::settings::draft::Draft::new(app.settings.render_settings()));
        set_choice(&mut app, "key.mode", "normal");
        let mut output = frame(&ctx, &mut app, Vec::new());
        for _ in 0..6 {
            if text_position(&output, "normal  ▾").is_some() {
                break;
            }
            output = wheel(&ctx, &mut app, -1000.0);
        }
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
