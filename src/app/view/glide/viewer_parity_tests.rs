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
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = Vec::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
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
            session: None,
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
#[test]
fn the_bottom_of_the_bar_reveals_the_last_row_of_a_mapped_file() {
    // The old window scheme rebuilt the model, so the bar's maximum fell and the handle sprang
    // back. This pins the geometry instead: the maximum comes from the whole file's line count.
    use crate::app::doc::Doc;
    use crate::app::text_util::visible_rows;
    use crate::mapped::Mapped;

    let dir = std::env::temp_dir().join("silens-scroll-bottom");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join(format!("rows-{}.txt", std::process::id()));
    let lines = 500_000;
    std::fs::write(&path, "line of text\n".repeat(lines)).expect("sample");
    let mapped = Mapped::open(&path).expect("map");
    mapped.wait();
    let doc = Doc::from_mapped(std::sync::Arc::new(mapped));

    let row_h = 19.5;
    let viewport_h = 800.0;
    let total = doc.line_count();
    let content_height = total as f64 * row_h as f64;
    let max_offset = (content_height - viewport_h as f64).max(0.0) as f32;

    // At the very bottom the viewport holds the end of the file, not a blank area past it.
    let (first, last) = visible_rows(max_offset, viewport_h, row_h, total);
    assert_eq!(last.get(), total, "the last row is on screen at the bottom");
    assert!(first.get() > total - 100, "first row {} of {total} is near the end", first.get());
    assert_eq!(doc.line_col(doc.len()).0, total - 1, "the final offset is the last row");
}
/// Rectangles the painter was asked to fill, for the match-band check.
fn filled_rects(matches: &[(usize, usize)]) -> Vec<egui::Rect> {
    filled_rects_of(doc_sample(), matches)
}

/// An editable sample: small, and enough to show a band.
fn doc_sample() -> Doc {
    Doc::new("第一行 abc\n第二行 def 目标\n第三行 ghi\n".to_owned())
}

/// The same rows behind a mapping, which is the case a 500 MB file takes.
fn mapped_sample() -> Doc {
    let dir = std::env::temp_dir().join("silens-band");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join(format!("rows-{}.txt", std::process::id()));
    std::fs::write(&path, "第一行 abc\n第二行 def 目标\n第三行 ghi\n").expect("sample");
    let mapped = crate::mapped::Mapped::open(&path).expect("map");
    while mapped.progress().is_some() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    Doc::from_mapped(std::sync::Arc::new(mapped))
}

fn filled_rects_of(mut doc: Doc, matches: &[(usize, usize)]) -> Vec<egui::Rect> {
    let ctx = Context::default();
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            session: None,
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            look: &mut look,
            editable: false,
            caret: false,
            gutter: true,
            highlight: None,
            matches,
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
    let mut rects = Vec::new();
    for clipped in output.shapes {
        collect_rects(clipped.shape, &mut rects);
    }
    rects
}

fn collect_rects(shape: egui::Shape, out: &mut Vec<egui::Rect>) {
    match shape {
        egui::Shape::Rect(rect) if rect.fill != egui::Color32::TRANSPARENT => out.push(rect.rect),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_rects(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn a_match_leaves_a_band_behind_its_characters() {
    // Four hits is what the bar counted on a 500 MB file; the band never appeared. This asks
    // the painter directly: with a match in view, is any rectangle filled where the match is?
    // Offsets are bytes into the sample, so each has to land on a character boundary: `def` is
    // 24..27 here and the wide `目标` is 28..34.
    let narrow = &[(24, 27)];
    let wide = &[(28, 34)];
    let without = filled_rects(&[]);
    let mapped_without = filled_rects_of(mapped_sample(), &[]);
    let mapped_with = filled_rects_of(mapped_sample(), narrow);
    assert!(
        mapped_with.len() > mapped_without.len(),
        "a mapped match painted no band: {} -> {}",
        mapped_without.len(),
        mapped_with.len()
    );
    let with = filled_rects(narrow);
    assert!(
        with.len() > without.len(),
        "a match painted no extra band: {} -> {}",
        without.len(),
        with.len()
    );
    let with_wide = filled_rects(wide);
    assert!(
        with_wide.len() > without.len(),
        "a wide match painted no extra band: {} -> {}",
        without.len(),
        with_wide.len()
    );
}
