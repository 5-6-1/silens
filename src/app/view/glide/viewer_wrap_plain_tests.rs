//! Complete paint of a wrapped row, and the unwrapped paint it is compared against.

use egui::{Context, RawInput};

use super::{collect, painted_wrapped};
use crate::app::doc::Doc;
use crate::app::viewer::{self, ViewSettings};
use crate::app::viewer_cache::RowCache;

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
fn a_wrapped_row_paints_all_of_itself() {
    // The bug: the painter fetched one viewport's worth of a row, so the visual lines past
    // that cut were painted empty — a long row showed a blank tail with wrap on.
    let ctx = Context::default();
    let mut doc = Doc::new(format!("{}\n", "0123456789".repeat(40)));
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut painted = String::new();
    let output = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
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

/// The same short document painted without wrapping, for comparisons against wrapped paint.
fn painted_plain() -> Vec<(i32, i32, String)> {
    let ctx = Context::default();
    let mut doc = Doc::new("alpha\nbeta\n".to_owned());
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
