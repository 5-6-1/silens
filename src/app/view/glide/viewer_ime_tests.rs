//! The input path, driven by the exact events the platform sends.
//!
//! This is the test the previous rounds were missing. It does not poke the model directly: it
//! feeds `view` a real `RawInput` and lets the whole chain run — `viewer_apply` → `ime` →
//! `keyboard` → `doc` — so it catches the class of bug that produced "测试测试" (one composition
//! applied twice) and the ghost row (a composition that was never cancelled).
//!
//! Synthetic events are honest here: `egui-winit` turns the OS IME into precisely these values,
//! which is why the duplication happened in the first place.

use egui::{Context, Event, ImeEvent, Key, Modifiers, RawInput};

use crate::app::doc::Doc;
use crate::app::viewer::{self, ViewSettings};
use crate::app::viewer_cache::RowCache;

/// Run one frame with `events` and return the document text and every painted string.
fn frame(doc: &mut Doc, rows: &mut RowCache, events: Vec<Event>, editable: bool) -> Vec<String> {
    let ctx = Context::default();
    let input = RawInput { events, ..RawInput::default() };
    let mut followed = usize::MAX;
    let mut wrap_cache: Option<crate::app::wrap_map::WrapMap> = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = Vec::new();
    let output = crate::test_frame::run(&ctx, input, |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            look: &mut look,
            editable,
            caret: editable,
            gutter: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows,
            block_enter: false,
            indent: None,
            woken: None,
            followed: &mut followed,
            row_width: None,
            brackets: None,
            complete: None,
            symbols: &[],
            keywords: "",
            diagnostics: &[],
            inlays: &[],
            wrap_enabled: false,
            wrap_cache: &mut wrap_cache,
            wrap_width: &mut wrap_width,
            wrap_pin: None,
            folds: None,
            syntax: None,
            wrap_measured_elsewhere: false,
        };
        viewer::view(ui, doc, 0, settings);
    });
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
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    frame(&mut doc, &mut rows, vec![preedit("ce"), preedit("ceshi"), commit("测试")], true);
    assert_eq!(doc.text().into_owned(), "测试", "not 测试测试");
}

#[test]
fn the_platforms_duplicate_text_event_is_dropped() {
    // Windows delivers the committed characters twice: once as `ImeEvent::Commit`, once as a
    // plain text event. Applying both is what doubled the word.
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    frame(
        &mut doc,
        &mut rows,
        vec![preedit("ceshi"), commit("测试"), Event::Text("测试".to_owned())],
        true,
    );
    assert_eq!(doc.text().into_owned(), "测试");
}

#[test]
fn plain_typing_still_works() {
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    frame(&mut doc, &mut rows, vec![Event::Text("a".to_owned())], true);
    frame(&mut doc, &mut rows, vec![Event::Text("b".to_owned())], true);
    assert_eq!(doc.text().into_owned(), "ab");
}

/// The pairing rules have their own tests; this one proves the typing path asks them, and that
/// the caret lands between the two halves rather than after both.
#[test]
fn an_opening_bracket_brings_its_partner_through_the_real_input_path() {
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    frame(&mut doc, &mut rows, vec![Event::Text("(".to_owned())], true);
    assert_eq!(doc.text().into_owned(), "()");
    assert_eq!(doc.caret(), 1, "the caret sits between the halves");

    // The closer that is already there is stepped over, not doubled.
    frame(&mut doc, &mut rows, vec![Event::Text(")".to_owned())], true);
    assert_eq!(doc.text().into_owned(), "()");
    assert_eq!(doc.caret(), 2, "typing the closer walks past it");

    // Backspace inside an empty pair takes both halves.
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    frame(&mut doc, &mut rows, vec![Event::Text("[".to_owned())], true);
    assert_eq!(doc.text().into_owned(), "[]");
    assert!(crate::doc_model::auto_pair::deletes_pair(&doc), "the caret sits inside an empty pair");
    frame(
        &mut doc,
        &mut rows,
        vec![Event::Key {
            key: Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        true,
    );
    assert_eq!(doc.text().into_owned(), "", "one Backspace removes the pair");
}

#[test]
fn escape_cancels_a_composition_and_leaves_nothing() {
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    frame(&mut doc, &mut rows, vec![preedit("ceshi")], true);
    assert_eq!(doc.text().into_owned(), "ceshi", "the composition is text while it is open");
    frame(&mut doc, &mut rows, vec![escape()], true);
    assert_eq!(doc.text().into_owned(), "", "cancelling removes it");
}

#[test]
fn the_composition_is_painted_by_the_normal_row_path() {
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    let painted = frame(&mut doc, &mut rows, vec![preedit("ceshi")], true);
    // The composing text appears as row text, not as a string drawn beside the caret at an
    // estimated offset — that estimate is what put the pinyin to the left of the caret.
    assert!(painted.iter().any(|text| text == "ceshi"), "painted: {painted:?}");
}

#[test]
fn a_read_only_side_ignores_input() {
    let mut doc = Doc::new("keep".to_owned());
    let mut rows = RowCache::default();
    frame(&mut doc, &mut rows, vec![Event::Text("x".to_owned()), commit("字")], false);
    assert_eq!(doc.text().into_owned(), "keep", "the render side must not change the document");
}

#[test]
fn a_paste_inserts_its_text_once() {
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    let _ = frame(&mut doc, &mut rows, vec![Event::Paste("XY".to_owned())], true);
    assert_eq!(doc.text(), "XY");
}

#[test]
fn a_paste_with_a_matching_text_event_inserts_once() {
    // Windows reports Ctrl+V as a paste *and* as the characters it carries. Both used to be
    // applied, which is the doubled text a reader saw after pasting.
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    let _ = frame(
        &mut doc,
        &mut rows,
        vec![Event::Paste("XY".to_owned()), Event::Text("XY".to_owned())],
        true,
    );
    assert_eq!(doc.text(), "XY", "pasting once must insert once");
}

#[test]
fn a_read_only_side_ignores_a_paste() {
    let mut doc = Doc::new(String::new());
    let mut rows = RowCache::default();
    let _ = frame(&mut doc, &mut rows, vec![Event::Paste("XY".to_owned())], false);
    assert_eq!(doc.text(), "", "the render side must not change the document");
}
