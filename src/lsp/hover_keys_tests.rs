//! Keys close a hover card only when the pointer has not entered it.

use super::*;
use crate::app::ui::lsp as ui;

fn popup(kind: PopupKind) -> Option<Popup> {
    Some(Popup {
        kind,
        items: Vec::new(),
        candidates: Vec::new(),
        query: String::new(),
        text: String::new(),
        selected: 0,
        title: String::new(),
        automatic: false,
        origin: None,
    })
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

fn drive_with_card(
    popup: &mut Option<Popup>, card: Option<egui::Rect>, events: Vec<egui::Event>,
) -> (ui::PopupOutcome, Vec<egui::Event>) {
    let ctx = egui::Context::default();
    let mut outcome = None;
    let mut left = Vec::new();
    let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |_ui| {
        let input = crate::configure::input_facts::InputFacts::capture(&ctx);
        outcome = Some(ui::popup_action(popup, &input, card));
        left = ctx.input(|i| i.events.clone());
    });
    output.textures_delta.clear();
    (outcome.expect("the frame ran"), left)
}

#[test]
fn a_hover_card_without_the_pointer_closes_on_any_key() {
    for modifier in [
        egui::Key::ControlLeft,
        egui::Key::ControlRight,
        egui::Key::ShiftLeft,
        egui::Key::ShiftRight,
        egui::Key::AltLeft,
        egui::Key::AltRight,
        egui::Key::SuperLeft,
        egui::Key::SuperRight,
    ] {
        let mut hover = popup(PopupKind::Hover);
        assert_eq!(
            drive_with_card(&mut hover, None, vec![key(modifier)]).0,
            ui::PopupOutcome::PassThrough,
            "{modifier:?}"
        );
        assert!(hover.is_none(), "{modifier:?} closes a card the pointer has not entered");
    }

    let mut hover = popup(PopupKind::Hover);
    assert_eq!(
        drive_with_card(&mut hover, None, vec![key(egui::Key::Escape)]).0,
        ui::PopupOutcome::Swallow
    );
    assert!(hover.is_none(), "Escape closes a card the pointer has not entered");
}

#[test]
fn keys_never_close_a_hover_card_the_pointer_has_entered() {
    let card = egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(300.0, 160.0));
    let inside = egui::pos2(150.0, 120.0);
    let outside = egui::pos2(500.0, 400.0);
    for event in [
        key(egui::Key::ControlLeft),
        key(egui::Key::ShiftLeft),
        key(egui::Key::Escape),
        egui::Event::Text("a".to_owned()),
        key(egui::Key::Enter),
    ] {
        let mut hover = popup(PopupKind::Hover);
        let (outcome, left) = drive_with_card(
            &mut hover,
            Some(card),
            vec![egui::Event::PointerMoved(inside), event.clone()],
        );
        assert_eq!(outcome, ui::PopupOutcome::Swallow, "{event:?}");
        assert!(
            hover.is_some(),
            "{event:?} must not close the card while the pointer is inside it"
        );
        assert!(
            !left.iter().any(|event| matches!(
                event,
                egui::Event::Key { pressed: true, .. }
                    | egui::Event::Text(_)
                    | egui::Event::Paste(_)
                    | egui::Event::Cut
            )),
            "{event:?} must not reach the document behind the card: {left:?}"
        );
    }

    let mut hover = popup(PopupKind::Hover);
    let (outcome, left) = drive_with_card(
        &mut hover,
        Some(card),
        vec![egui::Event::PointerMoved(inside), key(egui::Key::ControlLeft), egui::Event::Copy],
    );
    assert_eq!(outcome, ui::PopupOutcome::Swallow);
    assert!(hover.is_some(), "copying the card's selection must not close it");
    assert!(
        left.iter().any(|event| matches!(event, egui::Event::Copy)),
        "the card's own selection can still copy"
    );

    // A drag that started on the card keeps the card's keyboard focus even past its edge.
    let press = egui::Event::PointerButton {
        pos: inside,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    };
    let mut hover = popup(PopupKind::Hover);
    let (outcome, _) = drive_with_card(
        &mut hover,
        Some(card),
        vec![press, egui::Event::PointerMoved(outside), key(egui::Key::Escape)],
    );
    assert_eq!(outcome, ui::PopupOutcome::Swallow);
    assert!(hover.is_some(), "dragging a selection out of the card must not lose it");

    // Once the pointer is back outside, any key closes the card again.
    let mut hover = popup(PopupKind::Hover);
    let (outcome, _) = drive_with_card(
        &mut hover,
        Some(card),
        vec![egui::Event::PointerMoved(outside), key(egui::Key::ShiftLeft)],
    );
    assert_eq!(outcome, ui::PopupOutcome::PassThrough);
    assert!(hover.is_none());
}
