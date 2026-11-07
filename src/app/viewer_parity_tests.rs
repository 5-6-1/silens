//! The one-viewer claim, checked the only way that cannot lie: render the same document twice
//! in one process — once editable, once not — and compare the text that actually reaches the
//! painter.
//!
//! Screenshots are a poor witness here: window position, compositing and hover overlays all
//! change pixels between two launches. Painting the same `Doc` twice through `view` removes
//! every one of those variables, so a difference means the two sides really do draw differently.

use egui::{Context, RawInput};

use crate::app::doc::Doc;
use crate::app::viewer::{self, ViewSettings};
use crate::app::viewer_cache::RowCache;

/// Every string the painter was asked to draw, with where it was asked to draw it.
fn painted_text(editable: bool) -> Vec<(i32, i32, String)> {
    let ctx = Context::default();
    let mut doc = Doc::new("第一行 abc\n第二行 def\n第三行 ghi\n".to_owned());
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut painted = Vec::new();
    let output = ctx.run_ui(RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            editable,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
            block_enter: false,
            followed: &mut followed,
            wrap_enabled: false,
            wrap_cache: &mut wrap_cache,
            generation: 0,
        };
        viewer::view(ui, &mut doc, 0, settings);
    });
    for clipped in output.shapes {
        collect(clipped.shape, &mut painted);
    }
    painted.sort();
    painted
}

fn collect(shape: egui::Shape, out: &mut Vec<(i32, i32, String)>) {
    match shape {
        egui::Shape::Text(text) => {
            let pos = text.pos;
            out.push((pos.x as i32, pos.y as i32, text.galley.text().to_owned()));
        }
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn both_sides_paint_the_same_text_in_the_same_place() {
    let editable = painted_text(true);
    let readonly = painted_text(false);
    assert!(!editable.is_empty(), "something must have been painted");
    let differing: Vec<_> = editable.iter().filter(|item| !readonly.contains(item)).collect();
    assert!(
        differing.is_empty(),
        "the readonly side is missing text the editable side painted: {differing:?}"
    );
    let missing: Vec<_> = readonly.iter().filter(|item| !editable.contains(item)).collect();
    assert!(
        missing.is_empty(),
        "the readonly side painted text the editable side did not: {missing:?}"
    );
}

#[test]
fn the_text_rows_start_at_the_same_height() {
    let first_row = |painted: &[(i32, i32, String)]| {
        painted
            .iter()
            .find(|(_, _, text)| text.starts_with("第一行"))
            .map(|(_, y, _)| *y)
            .expect("the first row is painted")
    };
    assert_eq!(first_row(&painted_text(true)), first_row(&painted_text(false)));
}

/// Every painted string, for a text area that starts `left` points from the window edge.
fn painted_at(left: f32) -> Vec<(i32, String)> {
    let ctx = Context::default();
    let mut doc = Doc::new("alpha\nbeta\n".to_owned());
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut painted = Vec::new();
    let output = ctx.run_ui(RawInput::default(), |ui| {
        let rect = egui::Rect::from_min_max(
            egui::pos2(ui.max_rect().left() + left, ui.max_rect().top()),
            ui.max_rect().max,
        );
        let mut shifted = egui::Ui::new(
            ui.ctx().clone(),
            ui.make_persistent_id(("shifted", left as i32)),
            egui::UiBuilder::new().max_rect(rect),
        );
        shifted.set_clip_rect(rect);
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            editable: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
            block_enter: false,
            followed: &mut followed,
            wrap_enabled: false,
            wrap_cache: &mut wrap_cache,
            generation: 0,
        };
        viewer::view(&mut shifted, &mut doc, 0, settings);
    });
    for clipped in output.shapes {
        collect_at(clipped.shape, &mut painted);
    }
    painted
}

fn collect_at(shape: egui::Shape, out: &mut Vec<(i32, String)>) {
    match shape {
        egui::Shape::Text(text) => out.push((text.pos.x as i32, text.galley.text().to_owned())),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_at(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn a_sidebar_moves_the_rows_with_the_text_area() {
    let flush = painted_at(0.0);
    let indented = painted_at(240.0);
    let first = flush.iter().find(|(_, text)| text == "alpha").expect("alpha is painted");
    let shifted = indented.iter().find(|(_, text)| text == "alpha").expect("alpha is painted");
    assert_eq!(shifted.0 - first.0, 240, "the rows must follow the text area, not the window edge");
}

/// Paint one long row twice, wrapped, and compare: the render side must draw what the edit
/// side draws, chunk for chunk.
fn painted_wrapped(editable: bool) -> Vec<(i32, i32, String)> {
    let ctx = Context::default();
    // One row of 90 characters, wide enough to need several visual lines.
    let mut doc = Doc::new(format!("{}\n尾行\n", "abcdefghij".repeat(20)));
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut painted = Vec::new();
    let output = ctx.run_ui(RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            editable,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
            block_enter: false,
            followed: &mut followed,
            wrap_enabled: true,
            wrap_cache: &mut wrap_cache,
            generation: 0,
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
    let unwrapped = painted_text(true);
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
    let mut offset = 0.0;
    let _ = ctx.run_ui(RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset,
            x_offset: 0.0,
            editable: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
            block_enter: false,
            followed: &mut followed,
            wrap_enabled: true,
            wrap_cache: &mut wrap_cache,
            generation: 0,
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
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut painted = Vec::new();
    let output = ctx.run_ui(RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset,
            editable: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
            block_enter: false,
            followed: &mut followed,
            wrap_enabled: false,
            wrap_cache: &mut wrap_cache,
            generation: 0,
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
    let mut painted = String::new();
    let output = ctx.run_ui(RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            editable: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
            block_enter: false,
            followed: &mut followed,
            wrap_enabled: true,
            wrap_cache: &mut wrap_cache,
            generation: 0,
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
