//! Cues are checked against the glyphs they annotate: where the text actually landed after
//! wrapping, folding, and a mixture of character widths.

use egui::{Color32, Context, FontId, Pos2, RawInput, Rect, Vec2, pos2, vec2};

use super::super::folds::Folds;
use crate::app::doc::Doc;
use crate::app::viewer::{self, ViewSettings};
use crate::app::viewer_cache::RowCache;
use crate::app::wrap_map::WrapMap;
use crate::view::mapping::Mapping;

#[derive(Default)]
struct Shot {
    texts: Vec<(Pos2, String, Vec2)>,
    /// The IME underline, as `(x1, x2, y)`.
    underlines: Vec<(f32, f32, f32)>,
    /// Indent guides, as `(x, top, bottom)`.
    guides: Vec<(f32, f32, f32)>,
    hits: Vec<Rect>,
    row_h: f32,
    cjk_width: f32,
    prefix_width: f32,
    four_spaces: f32,
}

fn draw(ctx: &Context, doc: &mut Doc, picture: &mut Picture, options: Options<'_>) -> Shot {
    let accent = crate::theme::active().accent;
    let guide = crate::theme::guide();
    let hit = crate::theme::active().find_hit();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 360.0))),
        ..RawInput::default()
    };
    let mut shot = Shot::default();
    let Options { wrap, folds, matches, current_match } = options;
    let mut folds = folds;
    let output = crate::test_frame::run(ctx, input, |ui| {
        let font = FontId::monospace(13.0);
        let mut settings = ViewSettings {
            session: None,
            font_size: 13.0,
            font: font.clone(),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            look: &mut picture.look,
            editable: true,
            caret: true,
            gutter: true,
            highlight: None,
            matches,
            current_match,
            rows: &mut picture.rows,
            block_enter: false,
            indent: None,
            woken: None,
            followed: &mut picture.followed,
            row_width: None,
            brackets: None,
            complete: None,
            symbols: &[],
            keywords: "",
            diagnostics: &[],
            inlays: &[],
            wrap_enabled: wrap,
            wrap_cache: &mut picture.wrap_cache,
            wrap_width: &mut picture.wrap_width,
            wrap_pin: None,
            folds: folds.as_deref_mut(),
            syntax: None,
            wrap_measured_elsewhere: false,
        };
        shot.row_h = super::viewer_metrics::row_metrics(ui, &font).height;
        shot.cjk_width = super::viewer_metrics::width(ui, "中文词", &font);
        shot.prefix_width = super::viewer_metrics::width(ui, "前缀 ", &font);
        shot.four_spaces = super::viewer_metrics::width(ui, "    ", &font);
        viewer::view(ui, doc, 0, &mut settings);
    });
    for clipped in output.shapes {
        collect(clipped.shape, &mut shot, accent, guide, hit);
    }
    shot
}

#[derive(Default)]
struct Picture {
    rows: RowCache,
    look: crate::configure::scroll_look::Look,
    followed: usize,
    wrap_cache: Option<WrapMap>,
    wrap_width: f32,
}

struct Options<'a> {
    wrap: bool,
    folds: Option<&'a mut Folds>,
    matches: &'a [(usize, usize)],
    current_match: usize,
}

fn collect(shape: egui::Shape, shot: &mut Shot, accent: Color32, guide: Color32, hit: Color32) {
    match shape {
        egui::Shape::Text(text) => {
            shot.texts.push((text.pos, text.galley.text().to_owned(), text.galley.size()));
        }
        egui::Shape::LineSegment { points, stroke } => {
            let [a, b] = points;
            if (a.y - b.y).abs() < 0.01 && stroke.color == accent {
                shot.underlines.push((a.x.min(b.x), a.x.max(b.x), a.y));
            }
            if (a.x - b.x).abs() < 0.01 && stroke.color == guide {
                shot.guides.push((a.x, a.y.min(b.y), a.y.max(b.y)));
            }
        }
        egui::Shape::Rect(rect) if rect.fill == hit => shot.hits.push(rect.rect),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, shot, accent, guide, hit);
            }
        }
        _ => {}
    }
}

fn empty() -> Options<'static> {
    Options { wrap: false, folds: None, matches: &[], current_match: 0 }
}

#[test]
fn a_wrapped_composition_is_underlined_on_both_chunks_that_show_it() {
    let ctx = Context::default();
    let mut picture = Picture::default();
    let mut doc = Doc::new("a".repeat(160));
    let before = draw(&ctx, &mut doc, &mut picture, Options { wrap: true, ..empty() });
    let mut chunks: Vec<_> = before
        .texts
        .iter()
        .filter(|(_, text, _)| !text.is_empty() && text.chars().all(|c| c == 'a'))
        .collect();
    chunks.sort_by(|a, b| (a.0.y, a.0.x).partial_cmp(&(b.0.y, b.0.x)).unwrap());
    assert!(chunks.len() >= 2, "the row must wrap: {:?}", before.texts);
    let boundary = chunks[0].1.chars().count();
    let (x0, y0, w0) = (chunks[0].0.x, chunks[0].0.y, chunks[0].2.x);
    let (x1, y1, w1) = (chunks[1].0.x, chunks[1].0.y, chunks[1].2.x);
    assert!(y1 > y0, "the second chunk is a lower visual line");
    doc.move_caret(boundary - 2, false);
    doc.ime_preedit("xyz");
    let after = draw(&ctx, &mut doc, &mut picture, Options { wrap: true, ..empty() });
    let mut lines = after.underlines;
    lines.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    assert_eq!(lines.len(), 2, "one underline per chunk: {lines:?}");
    assert!((lines[0].2 - (y0 + after.row_h - 1.5)).abs() < 0.01);
    assert!((lines[1].2 - (y1 + after.row_h - 1.5)).abs() < 0.01);
    assert!(lines[0].0 >= x0 - 1.5 && lines[0].1 <= x0 + w0 + 1.5, "{lines:?}");
    assert!(
        (lines[0].1 - (x0 + w0)).abs() < 1.5,
        "the first piece ends at the chunk edge: {lines:?}"
    );
    assert!((lines[1].0 - x1).abs() < 1.5, "the next piece starts at the next chunk: {lines:?}");
    assert!(lines[1].1 <= x1 + w1 + 1.5 && lines[1].1 > lines[1].0 + 1.0);
}

#[test]
fn a_composition_on_a_row_below_a_fold_sits_on_its_visible_line() {
    let ctx = Context::default();
    let mut picture = Picture::default();
    let mut doc = Doc::new("top line\nhidden a\nhidden b\n    middle text\ntail\n".to_owned());
    let middle = doc.index_of(3, 0);
    doc.move_caret(middle + 4, false);
    doc.ime_preedit("zhong");
    let mut folds = Folds::default();
    folds.fold(0, 3);
    let shot = draw(&ctx, &mut doc, &mut picture, Options { folds: Some(&mut folds), ..empty() });
    let line = shot.texts.iter().find(|(_, text, _)| text.contains("zhong")).expect("visible row");
    assert_eq!(shot.underlines.len(), 1, "{:?}", shot.underlines);
    let (x1, x2, y) = shot.underlines[0];
    assert!((y - (line.0.y + shot.row_h - 1.5)).abs() < 0.01);
    assert!(x1 >= line.0.x - 1.5 && x2 <= line.0.x + line.2.x + 1.5);
}

#[test]
fn indent_guides_follow_the_visible_row_not_a_hidden_one() {
    let ctx = Context::default();
    let mut picture = Picture::default();
    let mut doc = Doc::new("fn main() {\n            hidden\n      shown\n}\n".to_owned());
    let mut folds = Folds::default();
    folds.fold(0, 2);
    let shot = draw(&ctx, &mut doc, &mut picture, Options { folds: Some(&mut folds), ..empty() });
    assert_eq!(shot.guides.len(), 1, "only the shown row's one guide: {:?}", shot.guides);
    let line = shot.texts.iter().find(|(_, text, _)| text.contains("shown")).expect("shown row");
    let (x, top, bottom) = shot.guides[0];
    assert!((x - (line.0.x + shot.four_spaces)).abs() < 1.5, "x {x}, line {:?}", line.0);
    assert!((top - line.0.y).abs() < 0.01);
    assert!((bottom - top - shot.row_h).abs() < 0.01);
}

#[test]
fn a_cjk_search_hit_is_as_wide_as_its_characters_not_its_bytes() {
    let ctx = Context::default();
    let mut picture = Picture::default();
    let mut doc = Doc::new("前缀 中文词 后缀\n".to_owned());
    let start = "前缀 ".len();
    let end = start + "中文词".len();
    let shot = draw(
        &ctx,
        &mut doc,
        &mut picture,
        Options { matches: &[(start, end)], current_match: 99, ..empty() },
    );
    assert_eq!(shot.hits.len(), 1, "{:?}", shot.hits);
    let line = shot.texts.iter().find(|(_, text, _)| text.contains("中文词")).expect("row");
    let hit = shot.hits[0];
    assert!((hit.left() - (line.0.x + shot.prefix_width)).abs() < 1.5, "{hit:?} at {:?}", line.0);
    assert!((hit.width() - shot.cjk_width).abs() < 1.5, "{hit:?}, glyphs {}", shot.cjk_width);
}

fn click_canvas(lines: usize) -> crate::app::viewer_hit::Canvas {
    crate::app::viewer_hit::Canvas {
        clip: Rect::from_min_max(pos2(0.0, 100.0), pos2(500.0, 600.0)),
        gutter: 30.0,
        row_h: 20.0,
        font_size: 13.0,
        font: FontId::monospace(13.0),
        offset: 0.0,
        x_offset: 0.0,
        screen_top: 100.0,
        first: crate::geometry::coords::Visual::ZERO,
        last: crate::geometry::coords::Visual::ZERO,
        top_pad: 0.0,
        lines,
        long: None,
    }
}

fn wrapped(doc: &Doc) -> WrapMap {
    let usable = 20.5 * 13.0 * 0.6;
    let rows = doc.line_count();
    let mut map = WrapMap::new(usable, crate::app::wrap::Metrics::estimate(13.0), rows);
    map.extend(doc, rows);
    map
}

#[test]
fn a_click_after_a_folded_block_resolves_its_wrapped_chunk() {
    let text = format!(
        "{}\n{}\n{}\ntarget{}",
        "a".repeat(40),
        "b".repeat(40),
        "c".repeat(40),
        "d".repeat(34)
    );
    let doc = Doc::new(text);
    let map = wrapped(&doc);
    let mut folds = Folds::default();
    folds.fold(0, 3);
    let mapping = Mapping::new(Some(&map), Some(&folds));
    assert_eq!(
        mapping.total(crate::geometry::coords::Row::of(doc.line_count())),
        4,
        "two chunks a row, two rows hidden"
    );
    let ctx = Context::default();
    let canvas = click_canvas(4);
    let _ = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        for (visual, row, column) in [(0, 0, 0), (1, 0, 20), (2, 3, 0), (3, 3, 20)] {
            let y = canvas.screen_top + visual as f32 * canvas.row_h + 2.0;
            let index = canvas.index_at(ui, &doc, mapping, y, canvas.gutter + 1.0);
            assert_eq!(doc.line_col(index), (row, column), "visual line {visual}");
        }
    });
}

#[test]
fn a_search_hit_crossing_a_wrap_boundary_is_banded_on_both_chunks() {
    let ctx = Context::default();
    let mut picture = Picture::default();
    let mut doc = Doc::new("a".repeat(160));
    let before = draw(&ctx, &mut doc, &mut picture, Options { wrap: true, ..empty() });
    let mut chunks: Vec<_> = before
        .texts
        .iter()
        .filter(|(_, text, _)| !text.is_empty() && text.chars().all(|c| c == 'a'))
        .collect();
    chunks.sort_by(|a, b| (a.0.y, a.0.x).partial_cmp(&(b.0.y, b.0.x)).unwrap());
    assert!(chunks.len() >= 2, "the row must wrap: {:?}", before.texts);
    let (x0, y0, w0) = (chunks[0].0.x, chunks[0].0.y, chunks[0].2.x);
    let (x1, y1, w1) = (chunks[1].0.x, chunks[1].0.y, chunks[1].2.x);
    let boundary = chunks[0].1.chars().count();
    let matches = [(boundary - 2, boundary + 2)];
    let after = draw(
        &ctx,
        &mut doc,
        &mut picture,
        Options { wrap: true, matches: &matches, current_match: 99, ..empty() },
    );
    let mut hits = after.hits;
    hits.sort_by(|a, b| (a.top(), a.left()).partial_cmp(&(b.top(), b.left())).unwrap());
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((hits[0].top() - y0).abs() < 0.01 && (hits[1].top() - y1).abs() < 0.01);
    assert!((hits[0].right() - (x0 + w0)).abs() < 1.5, "{hits:?}");
    assert!(hits[0].left() > x0 + w0 * 0.8 && hits[0].left() < hits[0].right());
    assert!((hits[1].left() - x1).abs() < 1.5, "{hits:?}");
    assert!(hits[1].width() > 1.5 && hits[1].width() < w1);
}

#[test]
fn a_click_on_a_late_wrapped_chunk_measures_that_chunk() {
    let doc = Doc::new("a".repeat(520));
    let map = wrapped(&doc);
    let starts = crate::app::wrap::chunk_starts(&doc.line_text(0), map.usable(), map.metrics());
    let visual = 12;
    let base = starts[visual];
    assert!(base > 140, "this chunk lies outside a screen-sized prefix: base {base}");
    let mapping = Mapping::new(Some(&map), None);
    let ctx = Context::default();
    let canvas = click_canvas(map.total());
    let _ = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let ten = "a".repeat(10);
        let x = canvas.gutter + super::viewer_metrics::width(ui, &ten, &canvas.font);
        let y = canvas.screen_top + visual as f32 * canvas.row_h + 2.0;
        let index = canvas.index_at(ui, &doc, mapping, y, x);
        assert_eq!(doc.line_col(index), (0, base + 10));
    });
}

#[test]
fn a_cue_window_is_the_same_cells_as_the_shared_row_layout() {
    let doc = Doc::new("a".repeat(160));
    let map = wrapped(&doc);
    let canvas = click_canvas(map.total());
    let chunk = 1;
    let line = crate::view::viewer_cue_span::row_text(&doc, &canvas, 0, chunk, Some(&map));
    let layout =
        crate::view::visual_row::VisualLayout::new(&doc, Some(&map), map.metrics(), usize::MAX);
    let cells = layout.cells(&line.text, chunk);
    assert_eq!(line.window, (cells.first.get(), cells.end.get()));
    assert!(line.window.0 > 0 && line.window.1 > line.window.0, "{:?}", line.window);
}
