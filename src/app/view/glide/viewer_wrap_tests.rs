//! Wrap and sideways-scroll behaviour, checked through the painter.
//!
//! They build the same harness as the parity tests — one document, one `view` call, the
//! shapes that reach the painter — because that is the only place where "what the reader
//! sees" can be compared without a screenshot.

use egui::{Context, RawInput};

use crate::app::doc::Doc;
use crate::app::viewer::{self, ViewSettings};
use crate::app::viewer_cache::RowCache;

#[path = "viewer_wrap_plain_tests.rs"]
mod viewer_wrap_plain_tests;

fn painted_wrapped(editable: bool) -> Vec<(i32, i32, String)> {
    let ctx = Context::default();
    // One row of 90 characters, wide enough to need several visual lines.
    let mut doc = Doc::new(format!("{}\n尾行\n", "abcdefghij".repeat(20)));
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = Vec::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            session: None,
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
            rows: &mut rows,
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
            wrap_enabled: true,
            wrap_cache: &mut wrap_cache,
            wrap_width: &mut wrap_width,
            wrap_pin: None,
            folds: None,
            syntax: None,
            wrap_measured_elsewhere: false,
        };
        viewer::view(ui, &mut doc, 0, settings);
    });
    for clipped in output.shapes {
        collect(clipped.shape, &mut painted);
    }
    painted.sort();
    painted
}

#[test]
fn both_sides_paint_the_same_text_when_rows_wrap() {
    let editable = painted_wrapped(true);
    let readonly = painted_wrapped(false);
    assert!(!editable.is_empty(), "something must have been painted");
    let differing: Vec<_> = editable.iter().filter(|item| !readonly.contains(item)).collect();
    assert!(differing.is_empty(), "the render side is missing {differing:?}");
    let missing: Vec<_> = readonly.iter().filter(|item| !editable.contains(item)).collect();
    assert!(missing.is_empty(), "the render side invented {missing:?}");
}

#[test]
fn revealing_the_caret_uses_its_visual_line() {
    // The caret sits on the first row, which is already visible, so revealing it must not
    // scroll: with wrap on, a row can occupy several visual lines and a naive row-based
    // calculation would scroll somewhere else.
    let ctx = Context::default();
    let mut doc = Doc::new(format!("{}\n尾行\n末行\n", "x".repeat(600)));
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut offset = 0.0;
    let _ = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            session: None,
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset,
            x_offset: 0.0,
            look: &mut look,
            editable: true,
            caret: true,
            gutter: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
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
            wrap_enabled: true,
            wrap_cache: &mut wrap_cache,
            wrap_width: &mut wrap_width,
            wrap_pin: None,
            folds: None,
            syntax: None,
            wrap_measured_elsewhere: false,
        };
        viewer::view(ui, &mut doc, 0, settings);
        offset = settings.offset;
    });
    let map = wrap_cache.as_ref().expect("wrap built a map");
    assert!(map.total() > 2, "the long row wraps into {} visual lines", map.total());
    assert_eq!(offset, 0.0, "the visible caret needs no scrolling");
}
/// The shaped width of the long row, with the view scrolled `x` points to the right.
fn shaped_columns(x_offset: f32) -> usize {
    let ctx = Context::default();
    let mut doc = Doc::new(format!("{}\n", "0123456789".repeat(200)));
    let mut rows = RowCache::default();
    // The caret has not moved, so this frame does not follow it: a frame that follows it would
    // scroll the page back to column 0 and measure the unscrolled window instead.
    let mut followed = 0;
    let mut wrap_cache = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = Vec::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            session: None,
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset,
            look: &mut look,
            editable: true,
            caret: true,
            gutter: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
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
        viewer::view(ui, &mut doc, 0, settings);
    });
    for clipped in output.shapes {
        collect(clipped.shape, &mut painted);
    }
    painted
        .iter()
        .filter(|(_, _, text)| text.starts_with("0123456789"))
        .map(|(_, _, text)| text.chars().count())
        .max()
        .expect("the long row is painted")
}

#[test]
fn a_scrolled_row_is_shaped_past_the_right_edge() {
    // The bug: only the viewport was shaped, so after scrolling right the tail of a long row
    // was blank paper even though the file has text there.
    let flush = shaped_columns(0.0);
    let scrolled = shaped_columns(600.0);
    assert!(scrolled > flush, "scrolling must shape more of the row: {scrolled} vs {flush}");
}
/// Every string the painter was asked to draw, with where it was asked to draw it.
fn collect(shape: egui::Shape, out: &mut Vec<(i32, i32, String)>) {
    match shape {
        egui::Shape::Text(text) => {
            out.push((text.pos.x as i32, text.pos.y as i32, text.galley.text().to_owned()));
        }
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, out);
            }
        }
        _ => {}
    }
}
