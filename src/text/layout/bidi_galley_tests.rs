//! `Galley::mirror_rows` (vendored epaint): moving glyphs must not re-shape them.
//!
//! The distinction matters: reversing the *text* and shaping it again produces Arabic's isolated
//! forms. Mirroring the positions of glyphs shaped once, in logical order, keeps the joining forms
//! and only changes where each one sits.

use egui::{Color32, Context, FontId};
use std::sync::Arc;

/// A context with its fonts built: `layout` needs one `run_ui` first.
fn context() -> Context {
    let ctx = Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |_ui| {});
    // Dropping a `FullOutput` with textures left in it panics; nothing here draws them.
    output.textures_delta.clear();
    ctx
}

fn shape(ctx: &Context, text: &str) -> Arc<egui::Galley> {
    ctx.fonts_mut(|fonts| {
        fonts.layout_no_wrap(text.to_owned(), FontId::monospace(14.0), Color32::WHITE)
    })
}

fn glyph_rects(galley: &egui::Galley) -> Vec<(u16, u16)> {
    let mut out: Vec<(u16, u16)> = galley
        .rows
        .iter()
        .flat_map(|row| row.glyphs.iter().map(|g| (g.uv_rect.min[0], g.uv_rect.min[1])))
        .collect();
    out.sort_unstable();
    out
}

#[test]
fn mirroring_moves_each_glyph_to_the_mirrored_slot() {
    let ctx = context();
    let before = shape(&ctx, "abc");
    let mut after = (*before).clone();
    after.mirror_rows();

    let width = before.rows[0].size.x;
    let original = &before.rows[0].glyphs;
    let mirrored = &after.rows[0].glyphs;
    assert_eq!(original.len(), mirrored.len());

    // Each glyph lands in the slot mirrored about the row's width, and the order reverses: the
    // first character is now the rightmost.
    // The glyph stays itself and only its position moves: the vector order is untouched, so the
    // mirrored slot is the one each glyph's own left edge flips to.
    for (i, glyph) in original.iter().enumerate() {
        let want = width - (glyph.pos.x + glyph.advance_width);
        let got = mirrored[i].pos.x;
        assert!((want - got).abs() < 0.01, "glyph {i}: {want} vs {got}");
    }
    assert!(mirrored[0].pos.x > mirrored[original.len() - 1].pos.x);
}

#[test]
fn mirroring_arabic_keeps_the_shaped_glyphs() {
    // The same atlas rects, in the same multiset: if the text had been reversed and re-shaped, the
    // joining forms would differ and these would not match.
    let ctx = context();
    let before = shape(&ctx, "مرحبا");
    let mut after = (*before).clone();
    after.mirror_rows();
    assert_eq!(glyph_rects(&before), glyph_rects(&after));
}

/// The characters a row is drawn as, read off the glyphs left to right.
fn drawn(galley: &egui::Galley) -> String {
    let mut glyphs: Vec<(f32, char)> = galley
        .rows
        .iter()
        .flat_map(|row| row.glyphs.iter().map(|glyph| (glyph.pos.x, glyph.chr)))
        .collect();
    glyphs.sort_by(|a, b| a.0.total_cmp(&b.0));
    glyphs.into_iter().map(|(_, chr)| chr).collect()
}

#[test]
fn levels_reverse_only_the_stretch_that_asks_for_it() {
    // UAX #9 L2 on a row of six glyphs: the middle two carry level 1, the rest level 0, so only
    // those two swap. Shaping is untouched — this is the geometry the painter will use when a
    // row mixes directions.
    let ctx = context();
    let before = shape(&ctx, "abcdef");
    let mut after = (*before).clone();
    after.apply_visual_levels(&[vec![0, 0, 1, 1, 0, 0]]);

    let order: Vec<char> = drawn(&after).chars().collect();
    assert_eq!(order, vec!['a', 'b', 'd', 'c', 'e', 'f']);
    // The row still fills the same width, and no glyph changed its shape.
    assert!((before.rows[0].size.x - after.rows[0].size.x).abs() < 0.01);
    assert_eq!(glyph_rects(&before), glyph_rects(&after));
}

#[test]
fn drawn_runs_shape_each_run_from_its_own_logical_text() {
    // The invariant that protects Arabic: every run handed to the shaper is a contiguous slice of
    // the input, in logical order — never a reversed string. Only the position changes.
    let ctx = context();
    let text = "אבג abc דהו";
    let mut parts = Vec::new();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        parts = crate::app::view::viewer_mixed::drawn_runs(
            ui,
            text,
            &FontId::monospace(14.0),
            Color32::WHITE,
            20.0,
            100.0,
        );
    });
    output.textures_delta.clear();
    assert_eq!(parts.len(), crate::text::bidi::visual_runs(text).len());
    for (at, galley) in &parts {
        assert!(text.contains(galley.text()), "not a slice of the input: {:?}", galley.text());
        assert!(*at >= 100.0);
    }
    // Placed in order, each starting where the previous one ended.
    for pair in parts.windows(2) {
        let (at, galley) = &pair[0];
        assert!((at + galley.size().x - pair[1].0).abs() < 0.01);
    }
}
