//! Number rows commit valid input, refuse the rest inline, and leave the old value in place.

use super::{
    Drafts, Editing, NumberRow, editing_id, number_control, parameter_control, parse, range_error,
    step_target,
};
use crate::settings::settings::fields::{self, Field, FieldId};

fn field(id: FieldId) -> &'static Field {
    fields::ALL.iter().find(|field| field.id == id).expect("declared field")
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
    ctx: &egui::Context, drafts: &mut Drafts, field: &'static Field, value: &mut f64,
    events: Vec<egui::Event>,
) -> bool {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 160.0))),
        focused: true,
        events,
        ..Default::default()
    };
    let mut changed = false;
    crate::test_frame::run(ctx, input, |ui| {
        changed = number_control(ui, drafts, field, "Font size", value, (6.0, 96.0, 1.0), false);
    });
    changed
}

fn parameter_id() -> egui::Id {
    egui::Id::unique(("settings-parameter-number", 0usize, "zoom"))
}

fn parameter_frame(
    ctx: &egui::Context, drafts: &mut Drafts, value: &mut f64, events: Vec<egui::Event>,
) -> bool {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 160.0))),
        focused: true,
        events,
        ..Default::default()
    };
    let mut changed = false;
    crate::test_frame::run(ctx, input, |ui| {
        changed = parameter_control(
            ui,
            drafts,
            0,
            "zoom",
            value,
            NumberRow { label: "Zoom", bounds: (10.0, 400.0, 1.0), unit: None, focus: false },
        );
    });
    changed
}

fn focus(ctx: &egui::Context, field: &Field) {
    ctx.memory_mut(|memory| memory.request_focus(editing_id(field).with("input")));
}

fn edit(drafts: &Drafts, field: &Field) -> Editing {
    drafts.0.get(&editing_id(field)).cloned().unwrap_or_default()
}

fn at(drafts: &Drafts, id: egui::Id) -> Editing {
    drafts.0.get(&id).cloned().unwrap_or_default()
}

#[test]
fn a_whole_number_in_range_is_accepted_and_the_rest_are_refused() {
    assert_eq!(parse(" 27 ", 6.0, 96.0, true), Some(27.0));
    assert_eq!(parse("27.5", 6.0, 96.0, true), None);
    assert_eq!(parse("27.5", 6.0, 96.0, false), Some(27.5));
    for bad in ["", "abc", "5", "97", "NaN", "inf", "1e999"] {
        assert_eq!(parse(bad, 6.0, 96.0, true), None, "{bad:?}");
    }
}

#[test]
fn stepping_stops_at_the_declared_bounds_and_clear_enter_replaces_the_value() {
    assert_eq!(step_target(13.0, 1, 6.0, 96.0, 1.0), Some(14.0));
    assert_eq!(step_target(13.0, -1, 6.0, 96.0, 1.0), Some(12.0));
    assert_eq!(step_target(6.0, -1, 6.0, 96.0, 1.0), None);
    assert_eq!(step_target(96.0, 1, 6.0, 96.0, 1.0), None);
    assert!(range_error(6.0, 96.0, true).contains("6"));

    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let field = field(FieldId::FontSize);
        let mut drafts = Drafts::default();
        let mut value = 13.0;
        focus(&ctx, field);
        frame(&ctx, &mut drafts, field, &mut value, Vec::new());
        assert!(edit(&drafts, field).focused, "the box takes focus before typing");

        let mut events = vec![key(egui::Key::Backspace), key(egui::Key::Backspace)];
        events.push(egui::Event::Text("27".to_owned()));
        assert!(!frame(&ctx, &mut drafts, field, &mut value, events));
        assert_eq!(value, 13.0, "typing alone changes no setting");
        assert_eq!(edit(&drafts, field).text, "27");
        assert!(frame(&ctx, &mut drafts, field, &mut value, vec![key(egui::Key::Enter)]));
        assert_eq!(value, 27.0);
        assert_eq!(edit(&drafts, field).text, "27");
        assert_eq!(edit(&drafts, field).error, None);

        let mut events = vec![key(egui::Key::Backspace), key(egui::Key::Backspace)];
        events.push(egui::Event::Text("5".to_owned()));
        focus(&ctx, field);
        frame(&ctx, &mut drafts, field, &mut value, events);
        assert_eq!(edit(&drafts, field).text, "5");
        assert!(!frame(&ctx, &mut drafts, field, &mut value, vec![key(egui::Key::Enter)]));
        assert_eq!(value, 27.0, "a refused entry keeps the effective value");
        assert_eq!(edit(&drafts, field).text, "27", "the box shows the restored value");
        let message = edit(&drafts, field).error.expect("an inline error is kept");
        assert!(message.contains("6") && message.contains("96"), "{message}");

        focus(&ctx, field);
        let mut events = vec![key(egui::Key::Backspace), key(egui::Key::Backspace)];
        events.push(egui::Event::Text("30".to_owned()));
        assert!(!frame(&ctx, &mut drafts, field, &mut value, events));
        assert_eq!(
            edit(&drafts, field).text,
            "30",
            "editing restarts at the end of the restored value"
        );
        assert!(frame(&ctx, &mut drafts, field, &mut value, vec![key(egui::Key::Enter)]));
        assert_eq!(value, 30.0);
        assert_eq!(edit(&drafts, field).error, None);
    });
}

#[test]
fn units_belong_to_the_written_declaration_not_to_its_stored_value() {
    let text = crate::i18n::with_locale(crate::i18n::Locale::En, || {
        crate::settings::Settings::default().render()
    });
    let document = crate::configure::conf::ConfigDocument::parse(&text);
    assert!(document.errors.is_empty(), "{:?}", document.errors);
    let size_label =
        crate::i18n::with_locale(crate::i18n::Locale::En, || crate::i18n::t("view-size"));
    let appearance = crate::i18n::with_locale(crate::i18n::Locale::En, || {
        crate::i18n::t("settings-group-appearance")
    });
    let section = document.section(&appearance).expect("appearance section");
    let size = section
        .items
        .iter()
        .find_map(|item| match item {
            crate::configure::conf::Item::Setting(setting) if setting.key == size_label => {
                Some(setting)
            }
            _ => None,
        })
        .expect("Size is declared");
    assert_eq!(size.unit.as_deref(), Some("px"));
    assert_eq!(field(FieldId::Font).unit(), None);
    assert!(!text.contains("Tab width.unit"), "unitless numbers do not write a unit hint");
}

#[test]
fn configuration_parameters_share_the_same_validated_number_row() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let id = parameter_id();
        let mut drafts = Drafts::default();
        let mut value = 100.0_f64;
        ctx.memory_mut(|memory| memory.request_focus(id.with("input")));
        parameter_frame(&ctx, &mut drafts, &mut value, Vec::new());
        let focused = at(&drafts, id);
        assert!(focused.focused, "the configuration parameter's box takes focus");

        let mut events = vec![key(egui::Key::Backspace); 3];
        events.push(egui::Event::Text("999".to_owned()));
        assert!(!parameter_frame(&ctx, &mut drafts, &mut value, events));
        assert!(!parameter_frame(&ctx, &mut drafts, &mut value, vec![key(egui::Key::Enter)]));
        assert_eq!(value, 100.0, "a refused parameter entry keeps the effective value");
        let refused = at(&drafts, id);
        assert_eq!(refused.text, "100");
        let message = refused.error.expect("the parameter row shows its bounds inline");
        assert!(message.contains("10") && message.contains("400"), "{message}");

        ctx.memory_mut(|memory| memory.request_focus(id.with("input")));
        let mut events = vec![key(egui::Key::Backspace); 3];
        events.push(egui::Event::Text("125.5".to_owned()));
        assert!(!parameter_frame(&ctx, &mut drafts, &mut value, events));
        assert!(parameter_frame(&ctx, &mut drafts, &mut value, vec![key(egui::Key::Enter)]));
        assert_eq!(value, 125.5, "configuration numbers keep fractional zoom values");
        let accepted = at(&drafts, id);
        assert_eq!(accepted.error, None);
    });
}
