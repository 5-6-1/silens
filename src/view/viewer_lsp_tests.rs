//! Inlay annotations are checked against the glyphs already on the row: they must come after
//! the code, never on top of it.

use egui::{Context, FontId, RawInput, Rect, Shape, Vec2, pos2, vec2};

use crate::doc_model::doc::Doc;
use crate::lsp::LspInlayHint;
use crate::view::viewer::{self, ViewSettings};
use crate::view::viewer_cache::RowCache;
use crate::view::wrap_map::WrapMap;

fn collect(shape: Shape, texts: &mut Vec<(egui::Pos2, Vec2, String)>) {
    match shape {
        Shape::Text(text) => {
            texts.push((text.pos, text.galley.size(), text.galley.text().to_owned()));
        }
        Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, texts);
            }
        }
        _ => {}
    }
}

#[test]
fn inlay_annotations_start_after_the_code_and_after_each_other() {
    let ctx = Context::default();
    let mut doc = Doc::new("IStream::new(stream, f);\n".to_owned());
    let hints = [
        LspInlayHint {
            byte: 13,
            text: "stream:".to_owned(),
            kind: 2,
            padding_left: false,
            padding_right: true,
            tooltip: None,
        },
        LspInlayHint {
            byte: 21,
            text: "f:".to_owned(),
            kind: 2,
            padding_left: false,
            padding_right: true,
            tooltip: None,
        },
    ];
    let mut rows = RowCache::default();
    let mut followed = 0usize;
    let mut wrap_cache: Option<WrapMap> = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(700.0, 360.0))),
        ..RawInput::default()
    };
    let output = crate::test_frame::run(&ctx, input, |ui| {
        let font = FontId::monospace(13.0);
        let mut settings = ViewSettings {
            session: None,
            font_size: 13.0,
            font,
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            look: &mut look,
            editable: true,
            caret: false,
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
            inlays: &hints,
            wrap_enabled: false,
            wrap_cache: &mut wrap_cache,
            wrap_width: &mut wrap_width,
            wrap_pin: None,
            folds: None,
            syntax: None,
            wrap_measured_elsewhere: false,
        };
        viewer::view(ui, &mut doc, 0, &mut settings);
    });
    let mut texts = Vec::new();
    for clipped in output.shapes {
        collect(clipped.shape, &mut texts);
    }
    let find = |needle: &str| {
        texts
            .iter()
            .find(|(_, _, text)| text == needle)
            .unwrap_or_else(|| panic!("missing painted text {needle:?}: {texts:?}"))
    };
    let (code_pos, code_size, _) = find("IStream::new(stream, f);");
    let code_right = code_pos.x + code_size.x;
    let (first_pos, first_size, _) = find("stream:");
    let (second_pos, second_size, _) = find("f:");
    assert!(
        first_pos.x >= code_right + 4.0,
        "first annotation starts at {} before code ends at {code_right}",
        first_pos.x
    );
    assert!(
        second_pos.x >= first_pos.x + first_size.x + 4.0,
        "annotations overlap: {first_pos:?} {first_size:?} {second_pos:?}"
    );
    assert!(second_pos.x + second_size.x <= 700.0, "annotation runs off the canvas");
}

#[test]
fn long_lines_do_not_put_annotations_over_the_code() {
    let ctx = Context::default();
    let mut doc = Doc::new(format!("let value = {};\n", "x + ".repeat(80)));
    let hints = [LspInlayHint {
        byte: 9,
        text: ": usize".to_owned(),
        kind: 1,
        padding_left: false,
        padding_right: false,
        tooltip: None,
    }];
    let mut rows = RowCache::default();
    let mut followed = 0usize;
    let mut wrap_cache: Option<WrapMap> = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 360.0))),
        ..RawInput::default()
    };
    let output = crate::test_frame::run(&ctx, input, |ui| {
        let mut settings = ViewSettings {
            session: None,
            font_size: 13.0,
            font: FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            look: &mut look,
            editable: true,
            caret: false,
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
            inlays: &hints,
            wrap_enabled: false,
            wrap_cache: &mut wrap_cache,
            wrap_width: &mut wrap_width,
            wrap_pin: None,
            folds: None,
            syntax: None,
            wrap_measured_elsewhere: false,
        };
        viewer::view(ui, &mut doc, 0, &mut settings);
    });
    let mut texts = Vec::new();
    for clipped in output.shapes {
        collect(clipped.shape, &mut texts);
    }
    assert!(
        texts.iter().all(|(_, _, text)| text != ": usize"),
        "an annotation on a clipped long row should be omitted, not drawn over code"
    );
}
