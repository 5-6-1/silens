//! Wrap and sideways-scroll behaviour, checked through the painter.
//!
//! They build the same harness as the parity tests — one document, one `view` call, the
//! shapes that reach the painter — because that is the only place where "what the reader
//! sees" can be compared without a screenshot.

use egui::{Context, RawInput};

use crate::app::doc::Doc;
use crate::app::viewer::{self, ViewSettings};
use crate::app::viewer_cache::RowCache;
fn painted_wrapped(editable: bool) -> Vec<(i32, i32, String)> {
    let ctx = Context::default();
    // One row of 90 characters, wide enough to need several visual lines.
    let mut doc = Doc::new(format!("{}\n尾行\n", "abcdefghij".repeat(20)));
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::app::view::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = Vec::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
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
fn turning_wrap_on_does_not_move_the_first_row() {
    // The multi-line layout itself is pinned by the wrap_map tests; what matters here is
    // that enabling wrap leaves the top of the document exactly where it was.
    let unwrapped = painted_plain();
    let wrapped = painted_wrapped(true);
    let top = |painted: &[(i32, i32, String)]| {
        painted.iter().map(|(_, y, _)| *y).min().expect("something is painted")
    };
    assert_eq!(top(&wrapped), top(&unwrapped));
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
    let mut look = crate::app::view::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut offset = 0.0;
    let _ = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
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
    let mut look = crate::app::view::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = Vec::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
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
#[test]
fn a_wrapped_row_paints_all_of_itself() {
    // The bug: the painter fetched one viewport's worth of a row, so the visual lines past
    // that cut were painted empty — a long row showed a blank tail with wrap on.
    let ctx = Context::default();
    let mut doc = Doc::new(format!("{}\n", "0123456789".repeat(40)));
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::app::view::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = String::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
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
    });
    let mut pieces: Vec<(i32, String)> = Vec::new();
    for clipped in output.shapes {
        collect_with_y(clipped.shape, &mut pieces);
    }
    pieces.sort_by_key(|(y, _)| *y);
    for (_, text) in &pieces {
        painted.push_str(text);
    }
    assert_eq!(
        painted.chars().filter(|character| *character == '9').count(),
        40,
        "every block of the row is painted, painted text was: {painted}"
    );
}

fn collect_with_y(shape: egui::Shape, out: &mut Vec<(i32, String)>) {
    match shape {
        egui::Shape::Text(text) => {
            out.push((text.pos.y as i32, text.galley.text().to_owned()));
        }
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_with_y(shape, out);
            }
        }
        _ => {}
    }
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

/// The same short document painted without wrapping, for comparisons against wrapped paint.
fn painted_plain() -> Vec<(i32, i32, String)> {
    let ctx = Context::default();
    let mut doc = Doc::new("alpha\nbeta\n".to_owned());
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::app::view::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = Vec::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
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
}
