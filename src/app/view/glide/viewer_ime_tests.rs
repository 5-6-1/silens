//! The input path, driven by the exact events the platform sends.
//!
//! This is the test the previous rounds were missing. It does not poke the model directly: it
//! feeds the plain body's real frame a real `RawInput` and lets the whole chain run — the input
//! gate → `ime` → `keyboard` → `doc` — so it catches the class of bug that produced "测试测试"
//! (one composition applied twice) and the ghost row (a composition that was never cancelled).
//!
//! Synthetic events are honest here: `egui-winit` turns the OS IME into precisely these values,
//! which is why the duplication happened in the first place.

use egui::{Context, Event, ImeEvent, Key, Modifiers, RawInput};

use crate::app::doc::Doc;
use crate::gui::harness::app_with;

/// One ordinary (non-Helix) tab whose text is `text`.
fn normal_app(text: &str) -> crate::App {
    let mut app = app_with(text);
    app.settings.key_mode = crate::settings::KeyMode::Normal;
    app
}

fn doc(app: &crate::App) -> &Doc {
    app.state[0].edit.editor.as_ref().expect("an editor")
}

/// Run one frame through the plain body with `events` and return every painted string.
fn frame(app: &mut crate::App, events: Vec<Event>, editable: bool) -> Vec<String> {
    let ctx = Context::default();
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..RawInput::default()
    };
    let output = crate::test_frame::run(&ctx, input, |ui| {
        app.viewer_body(ui, editable);
    });
    let mut painted = Vec::new();
    for clipped in output.shapes {
        collect(clipped.shape, &mut painted);
    }
    painted
}

fn collect(shape: egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, out);
            }
        }
        _ => {}
    }
}

fn preedit(text: &str) -> Event {
    Event::Ime(ImeEvent::Preedit { text: text.to_owned(), active_range_chars: None })
}

fn commit(text: &str) -> Event {
    Event::Ime(ImeEvent::Commit(text.to_owned()))
}

fn escape() -> Event {
    Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

#[test]
fn one_composition_produces_exactly_one_word() {
    let mut app = normal_app("");
    frame(&mut app, vec![preedit("ce"), preedit("ceshi"), commit("测试")], true);
    assert_eq!(doc(&app).text().into_owned(), "测试", "not 测试测试");
}

#[test]
fn the_platforms_duplicate_text_event_is_dropped() {
    // Windows delivers the committed characters twice: once as `ImeEvent::Commit`, once as a
    // plain text event. Applying both is what doubled the word.
    let mut app = normal_app("");
    frame(&mut app, vec![preedit("ceshi"), commit("测试"), Event::Text("测试".to_owned())], true);
    assert_eq!(doc(&app).text().into_owned(), "测试");
}

#[test]
fn plain_typing_still_works() {
    let mut app = normal_app("");
    frame(&mut app, vec![Event::Text("a".to_owned())], true);
    frame(&mut app, vec![Event::Text("b".to_owned())], true);
    assert_eq!(doc(&app).text().into_owned(), "ab");
}

/// The pairing rules have their own tests; this one proves that the typing path asks them, and that
/// the caret lands between the two halves rather than after both.
#[test]
fn an_opening_bracket_brings_its_partner_through_the_real_input_path() {
    let mut app = normal_app("");
    frame(&mut app, vec![Event::Text("(".to_owned())], true);
    assert_eq!(doc(&app).text().into_owned(), "()");
    assert_eq!(doc(&app).caret(), 1, "the caret sits between the halves");

    // The closer that is already there is stepped over, not doubled.
    frame(&mut app, vec![Event::Text(")".to_owned())], true);
    assert_eq!(doc(&app).text().into_owned(), "()");
    assert_eq!(doc(&app).caret(), 2, "typing the closer walks past it");

    // Backspace inside an empty pair takes both halves.
    let mut pair_app = normal_app("");
    frame(&mut pair_app, vec![Event::Text("[".to_owned())], true);
    assert_eq!(doc(&pair_app).text().into_owned(), "[]");
    assert!(
        crate::doc_model::auto_pair::deletes_pair(doc(&pair_app)),
        "the caret sits inside an empty pair"
    );
    frame(
        &mut pair_app,
        vec![Event::Key {
            key: Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        true,
    );
    assert_eq!(doc(&pair_app).text().into_owned(), "", "one Backspace removes the pair");
}

#[test]
fn escape_cancels_a_composition_and_leaves_nothing() {
    let mut app = normal_app("");
    frame(&mut app, vec![preedit("ceshi")], true);
    assert_eq!(doc(&app).text().into_owned(), "ceshi", "the composition is text while it is open");
    frame(&mut app, vec![escape()], true);
    assert_eq!(doc(&app).text().into_owned(), "", "cancelling removes it");
}

#[test]
fn the_composition_is_painted_by_the_normal_row_path() {
    let mut app = normal_app("");
    let painted = frame(&mut app, vec![preedit("ceshi")], true);
    // The composing text appears as row text, not as a string drawn beside the caret at an
    // estimated offset — that estimate is what put the pinyin to the left of the caret.
    assert!(painted.iter().any(|text| text == "ceshi"), "painted: {painted:?}");
}

#[test]
fn a_read_only_side_ignores_input() {
    let mut app = normal_app("keep");
    frame(&mut app, vec![Event::Text("x".to_owned()), commit("字")], false);
    assert_eq!(
        doc(&app).text().into_owned(),
        "keep",
        "the render side must not change the document"
    );
}

#[test]
fn a_paste_inserts_its_text_once() {
    let mut app = normal_app("");
    let _ = frame(&mut app, vec![Event::Paste("XY".to_owned())], true);
    assert_eq!(doc(&app).text(), "XY");
}

#[test]
fn a_paste_with_a_matching_text_event_inserts_once() {
    // Windows reports Ctrl+V as a paste *and* as the characters it carries. Both used to be
    // applied, which is the doubled text a reader saw after pasting.
    let mut app = normal_app("");
    let _ =
        frame(&mut app, vec![Event::Paste("XY".to_owned()), Event::Text("XY".to_owned())], true);
    assert_eq!(doc(&app).text(), "XY", "pasting once must insert once");
}

#[test]
fn a_read_only_side_ignores_a_paste() {
    let mut app = normal_app("");
    let _ = frame(&mut app, vec![Event::Paste("XY".to_owned())], false);
    assert_eq!(doc(&app).text(), "", "the render side must not change the document");
}
