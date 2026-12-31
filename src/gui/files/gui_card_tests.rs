//! The four floating cards answer the same keys the same way.
//!
//! `Space`, `:` , the file picker and the register card were written at four different times, so
//! each one grew its own habits: one drew its chosen row with `hover` and one with `selection`,
//! one took the arrows and one did not. This file holds the contract they all owe:
//!
//! * `Esc` closes the card and never touches the document;
//! * the arrows move the chosen row wherever there is a chosen row;
//! * the chosen row is painted with the one shared chip (`theme::hover()` at `radius_sm`).
//!
//! A card that has no rows to choose (`:` takes text, the register card takes one letter) is
//! pinned only for `Esc`.

use egui::{Pos2, Rect, vec2};

use crate::app::{helix_command, helix_menu, helix_picker};

/// An app on one buffer with helix mode on, the way the tutor harness builds one.
fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..Default::default()
        },
        ..Default::default()
    });
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

/// One frame with the viewer body (which is what paints the cards).
fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true))
}

fn escape() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn arrow(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Every card closes on `Esc`, and nothing typed in a card reaches the file.
#[test]
fn every_card_closes_on_escape_without_touching_the_document() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());

    // The menu card.
    crate::app::helix_state::set_menu(
        app.session_mut().expect("session"),
        helix_menu::Menu::space(),
    );
    assert!(
        crate::app::helix_state::menu(app.session().expect("session")).is_some(),
        "the menu card should be up"
    );
    frame(&ctx, &mut app, vec![escape()]);
    assert!(
        crate::app::helix_state::menu(app.session().expect("session")).is_none(),
        "Esc must close the menu card"
    );

    // The command card.
    crate::app::helix_command::keys(
        app.session_mut().expect("session"),
        &[':'],
        false,
        false,
        false,
    );
    assert!(
        helix_command::is_open(app.session().expect("session")),
        "the command card should be up"
    );
    crate::app::helix_command::keys(app.session_mut().expect("session"), &[], false, false, true);
    assert!(
        !helix_command::is_open(app.session().expect("session")),
        "Esc must close the command card"
    );

    // The picker, on a directory that exists.
    helix_picker::open(app.session_mut().expect("session"), std::env::temp_dir());
    assert!(helix_picker::is_open(app.session().expect("session")), "the picker should be up");
    crate::app::helix_picker::keys(app.session_mut().expect("session"), &[], false, false, true);
    assert!(!helix_picker::is_open(app.session().expect("session")), "Esc must close the picker");

    // The register card takes one letter; Esc gives up. It is only up after `"` opened it.
    let mut registers = crate::app::helix_register::Registers::default();
    assert_eq!(
        crate::app::helix_register::keys(&mut registers, &['"'], false),
        Some(false),
        "`\"` must open the register card"
    );
    assert_eq!(
        crate::app::helix_register::keys(&mut registers, &[], true),
        Some(false),
        "Esc must be taken by the register card"
    );
    assert_eq!(registers.selected, None, "and must leave no register chosen");

    let text = app.state[0].edit.editor.as_ref().expect("a buffer").text().into_owned();
    assert_eq!(text, "alpha beta\n", "no card may edit the document");
}

/// The cards that have a chosen row move it with the arrows — and put it back.
#[test]
fn the_arrows_move_the_chosen_row_and_the_opposite_arrow_undoes_it() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());

    crate::app::helix_state::set_menu(
        app.session_mut().expect("session"),
        helix_menu::Menu::space(),
    );
    let before =
        crate::app::helix_state::menu(app.session().expect("session")).expect("a menu").chosen;
    frame(&ctx, &mut app, vec![arrow(egui::Key::ArrowDown)]);
    let down =
        crate::app::helix_state::menu(app.session().expect("session")).expect("a menu").chosen;
    assert_eq!(down, before + 1, "Down must move the chosen row");
    frame(&ctx, &mut app, vec![arrow(egui::Key::ArrowUp)]);
    let up = crate::app::helix_state::menu(app.session().expect("session")).expect("a menu").chosen;
    assert_eq!(up, before, "Up must put it back");
}

/// The chosen row of a card is the same chip in every card — one radius, one colour.
///
/// Comparing the two cards with each other rather than against `theme::hover()` keeps the test
/// honest about what it pins: the drift between them, not the palette (which the harness installs
/// later than the app does, and which the frame fades in while the card appears).
#[test]
fn every_card_draws_its_chosen_row_with_the_same_chip() {
    /// The widest short rectangle a card drew: its chosen row's band.
    fn band(output: &egui::FullOutput) -> (egui::CornerRadius, [u8; 4]) {
        // A rounded, row-shaped, card-wide rectangle: the chip. The document's current-line band
        // is square and the card itself is far taller, so neither can be mistaken for it.
        let rect = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::epaint::Shape::Rect(rect)
                    if rect.corner_radius.nw > 0
                        && rect.rect.width() > 100.0
                        && (15.0..=26.0).contains(&rect.rect.height()) =>
                {
                    Some(rect)
                }
                _ => None,
            })
            .max_by(|a, b| a.rect.width().total_cmp(&b.rect.width()))
            .expect("a card drew a chosen row");
        (rect.corner_radius, rect.fill.to_array())
    }

    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());

    crate::app::helix_state::set_menu(
        app.session_mut().expect("session"),
        helix_menu::Menu::space(),
    );
    // An `Area` reaches `FullOutput.shapes` on the frame after it is laid out.
    frame(&ctx, &mut app, Vec::new());
    let menu_band = band(&frame(&ctx, &mut app, Vec::new()));

    crate::app::helix_state::close_menu(app.session_mut().expect("session"));
    helix_picker::open(app.session_mut().expect("session"), std::env::temp_dir());
    frame(&ctx, &mut app, Vec::new());
    let picker_band = band(&frame(&ctx, &mut app, Vec::new()));

    assert_eq!(menu_band.0, picker_band.0, "the two cards must share one corner radius");
    assert_eq!(menu_band.1, picker_band.1, "the two cards must share one chip colour");
    assert!(menu_band.1[3] > 0, "and the band must be painted, not transparent");
}
