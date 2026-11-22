//! The prefix cards, driven through the real viewer: `Space` opens one, the next key closes it.
//!
//! These run a headless egui context around `App::viewer_body`, so the key path under test is the
//! same one a window uses: `viewer_input::keyboard` asks `helix_run` first, and `helix_run` opens
//! the card. A screenshot could show the card, but only this can say that a *key* put it there.

use egui::{Event, Key, Modifiers, Pos2, Rect, vec2};

use crate::app::helix_menu::Menu;

fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
}

fn typed(text: &str) -> Event {
    Event::Text(text.to_owned())
}

fn key(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

#[test]
fn space_opens_the_card_of_document_commands() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed(" ")]);
    let menu = crate::app::helix_run::menu(&ctx).expect("a card after Space");
    assert!(menu.title == "Space", "the card is titled by the key that opened it");
    // The space itself is not text: the document still reads as it did.
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "alpha beta\n");
}

#[test]
fn the_g_key_opens_the_jump_card_and_the_next_key_closes_it() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("g")]);
    let menu = crate::app::helix_run::menu(&ctx).expect("a card after g");
    assert!(menu.is_goto());
    frame(&ctx, &mut app, vec![typed("g")]);
    assert!(crate::app::helix_run::menu(&ctx).is_none(), "gg closes the card");
}

#[test]
fn the_m_key_opens_the_match_card_and_the_verb_closes_it() {
    let ctx = egui::Context::default();
    let mut app = app_with("(alpha)\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("m")]);
    assert!(crate::app::helix_run::menu_wants_a_key(&ctx), "the m card lists the match verbs");
    // The `m` is a prefix: match mode is waiting for a verb, which is what the prompt row shows.
    assert_eq!(crate::app::helix_match::pending(&ctx), Some("m"));
    frame(&ctx, &mut app, vec![typed("i")]);
    assert!(crate::app::helix_run::menu(&ctx).is_none(), "mi closes the card");
    assert_eq!(crate::app::helix_match::pending(&ctx), Some("mi"));
}

#[test]
fn escape_closes_the_card_without_touching_the_document() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed(" ")]);
    assert!(crate::app::helix_run::menu(&ctx).is_some());
    frame(&ctx, &mut app, vec![key(Key::Escape)]);
    assert!(crate::app::helix_run::menu(&ctx).is_none());
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "alpha beta\n");
}

#[test]
fn the_card_follows_the_arrow_keys() {
    let mut menu = Menu::space();
    assert_eq!(menu.chosen, 0);
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events: vec![key(Key::ArrowDown), key(Key::ArrowDown)],
        ..Default::default()
    };
    let _ = crate::test_frame::run(&ctx, input, |_ui| {
        let _ = crate::app::helix_menu::show(&ctx, &mut menu);
    });
    assert_eq!(menu.chosen, 2, "two downs from the first row");
}

/// The label straddles the top border, so a painter clipped to the card would cut its upper half —
/// which is what the reader saw as "space 没显示全". The shape carries the clip it was drawn
/// under, so this can check the geometry instead of trusting the eye.
#[test]
fn the_card_label_is_drawn_whole_across_the_border() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    crate::test_frame::run(
        &ctx,
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
            ..Default::default()
        },
        |ui| app.viewer_body(ui, true),
    );
    crate::test_frame::run(
        &ctx,
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
            events: vec![typed(" ")],
            ..Default::default()
        },
        |ui| app.viewer_body(ui, true),
    );
    let output = crate::test_frame::run(
        &ctx,
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
            ..Default::default()
        },
        |ui| app.viewer_body(ui, true),
    );
    let mut seen = 0;
    for clipped in &output.shapes {
        if let egui::Shape::Text(text) = &clipped.shape {
            // The card is titled by its key, and the label is the only text on the card that is
            // not a row key or a row's description.
            if !text.galley.text().eq_ignore_ascii_case("space") {
                continue;
            }
            seen += 1;
            let drawn = egui::Rect::from_min_size(text.pos, text.galley.size());
            // What the reader saw was the upper half of the word cut by the card's top border, so
            // the guard is the vertical extent: the label may hang a little past a side.
            assert!(
                drawn.top() >= clipped.clip_rect.top() - 1.0
                    && drawn.bottom() <= clipped.clip_rect.bottom() + 1.0,
                "the card label is cut: drawn {drawn:?} under clip {:?}",
                clipped.clip_rect
            );
        }
    }
    assert_eq!(seen, 1, "the Space card draws its title once");
}
