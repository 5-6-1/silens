//! Configuration-owned numbers use the same validated entry row as built-in settings.

use crate::configure::CONFIGURES;

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 500.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| {
        let hit = |text: &str| text.eq_ignore_ascii_case("zoom");
        super::rows(app, ui, &hit, None);
    });
}

fn typed(ctx: &egui::Context, app: &mut crate::App, id: egui::Id, text: &str, before: f32) {
    ctx.memory_mut(|memory| memory.request_focus(id.with("input")));
    let mut events = vec![
        key(egui::Key::Backspace);
        crate::configure::conf::number_literal(before as f64).len()
    ];
    events.push(egui::Event::Text(text.to_owned()));
    frame(ctx, app, events);
    frame(ctx, app, vec![key(egui::Key::Enter)]);
}

#[test]
fn zoom_parameters_commit_valid_text_and_refuse_out_of_range_input() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let mut app = crate::App::new();
        let image = CONFIGURES.iter().position(|one| one.name() == "图片").unwrap();
        let before = app.config_values[image].get("zoom").copied().unwrap_or(100.0);
        let id = egui::Id::unique(("settings-parameter-number", image, "zoom"));
        typed(&ctx, &mut app, id, "999", before);
        let refused = app.config_values[image].get("zoom").copied().unwrap_or(before);
        assert_eq!(refused, before, "out-of-range zoom text is refused inline");

        typed(&ctx, &mut app, id, "150.5", refused);
        assert_eq!(app.config_values[image]["zoom"], 150.5);
        assert!(app.typography_changed);
        assert!(app.render.is_none());
    });
}
