//! Text rows commit only on Enter or blur, and Escape withdraws the draft.

use super::{Draft, draft_id, text_control};
use crate::settings::settings::fields::{self, Field, FieldId};

fn field() -> &'static Field {
    fields::ALL.iter().find(|field| field.id == FieldId::ThemeName).expect("declared text field")
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn frame(
    ctx: &egui::Context, field: &'static Field, value: &mut String, events: Vec<egui::Event>,
) -> bool {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 160.0))),
        focused: true,
        events,
        ..Default::default()
    };
    let mut changed = false;
    crate::test_frame::run(ctx, input, |ui| {
        changed = text_control(ui, field, "Theme name", value, false);
    });
    changed
}

fn focus(ctx: &egui::Context, field: &Field) {
    ctx.memory_mut(|memory| memory.request_focus(draft_id(field).with("input")));
}

fn draft(ctx: &egui::Context, field: &Field) -> Draft {
    ctx.data(|data| data.get_temp::<Draft>(draft_id(field))).unwrap_or_default()
}

#[test]
fn typing_alone_changes_nothing_and_enter_commits_the_draft() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let field = field();
        let mut value = "dark".to_owned();
        focus(&ctx, field);
        assert!(!frame(&ctx, field, &mut value, Vec::new()));
        assert!(draft(&ctx, field).focused, "the box takes focus before typing");

        let mut events: Vec<egui::Event> = (0..4).map(|_| key(egui::Key::Backspace)).collect();
        events.push(egui::Event::Text("Midnight".to_owned()));
        assert!(!frame(&ctx, field, &mut value, events));
        assert_eq!(value, "dark", "typing alone writes nothing");
        assert_eq!(draft(&ctx, field).text, "Midnight");
        assert!(draft(&ctx, field).focused);

        assert!(frame(&ctx, field, &mut value, vec![key(egui::Key::Enter)]));
        assert_eq!(value, "Midnight");
        assert_eq!(draft(&ctx, field).text, "Midnight");
        assert!(!draft(&ctx, field).focused);
        assert!(!frame(&ctx, field, &mut value, vec![key(egui::Key::Enter)]));
    });
}

#[test]
fn escape_withdraws_the_draft_and_blur_commits_it() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let field = field();
        let mut value = "Midnight".to_owned();
        focus(&ctx, field);
        frame(&ctx, field, &mut value, Vec::new());
        let mut events: Vec<egui::Event> = (0..8).map(|_| key(egui::Key::Backspace)).collect();
        events.push(egui::Event::Text("Other".to_owned()));
        assert!(!frame(&ctx, field, &mut value, events));
        assert_eq!(draft(&ctx, field).text, "Other");
        assert!(!frame(&ctx, field, &mut value, vec![key(egui::Key::Escape)]));
        assert_eq!(value, "Midnight");
        assert_eq!(draft(&ctx, field).text, "Midnight", "Escape restores the shown value");
        assert!(!draft(&ctx, field).focused);

        focus(&ctx, field);
        frame(&ctx, field, &mut value, Vec::new());
        let mut events: Vec<egui::Event> = (0..8).map(|_| key(egui::Key::Backspace)).collect();
        events.push(egui::Event::Text("Blurred".to_owned()));
        assert!(!frame(&ctx, field, &mut value, events));
        assert_eq!(draft(&ctx, field).text, "Blurred");
        ctx.memory_mut(|memory| memory.surrender_focus(draft_id(field).with("input")));
        assert!(frame(&ctx, field, &mut value, Vec::new()));
        assert_eq!(value, "Blurred");
        assert!(!draft(&ctx, field).focused);
    });
}
