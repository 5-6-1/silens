//! Where a selection band is *painted*, checked against the glyphs it covers.
//!
//! The caret tests next door pin the block to its glyph; this pins the band to the range it comes
//! from. The reader's report on `mi[` was that both brackets looked selected while only the inside
//! was, which is a question about pixels, not about the model.

use super::gui_caret_tests::{app_with, carets, frame, shapes};

/// The band and the block must come from the SAME range.
///
/// The reader's complaint about `mi[` was that the two brackets looked selected while only the
/// inside was. The band is painted from `helix_state::selection` (`viewer_selection`) and the block
/// from the same `Range::cursor` (`viewer_caret`), so this pins both to the painted glyphs: after
/// `mi[` the band covers exactly the inside characters, and the block sits on the last of them.
#[test]
fn the_band_covers_exactly_the_characters_the_range_names() {
    let ctx = egui::Context::default();
    let mut app = app_with("x [abc] y\n");
    let mut out = frame(&ctx, &mut app, Vec::new());
    for event in crate::app::control_keys::parse("l l l m i [").expect("a key spec") {
        out = frame(&ctx, &mut app, vec![event]);
    }
    let row_h = super::harness::row_h();
    let bands = bands(&out, row_h);
    assert_eq!(bands.len(), 1, "one band for the inside: {bands:?}");
    let band = bands[0];
    // Compare against the row's own glyph positions: index 3 is `a`, index 6 is `]`, so a band over
    // exactly `abc` must start where `a` starts and end where `]` starts.
    let (_, drawn) = shapes(&out);
    let row = drawn
        .iter()
        .find(|item| item.galley.text().starts_with("x [abc] y"))
        .expect("the row is painted");
    let left_of = |index: usize| {
        row.pos.x + row.galley.pos_from_cursor(egui::text::CCursor::new(index)).left()
    };
    assert!(
        (band.left() - left_of(3)).abs() < 0.8,
        "the band starts on `a` ({} vs {})",
        band.left(),
        left_of(3)
    );
    assert!(
        (band.right() - left_of(6)).abs() < 0.8,
        "the band ends before `]` ({} vs {})",
        band.right(),
        left_of(6)
    );
    // The block is the last covered cell, the `c`, not the bracket after it.
    let block = carets(&out, row_h).into_iter().next().expect("a caret is painted");
    assert!(
        (block.left() - left_of(5)).abs() < 0.8,
        "the block sits on `c` ({} vs {})",
        block.left(),
        left_of(5)
    );
}

/// The selection-coloured rectangles a frame painted.
fn bands(out: &egui::FullOutput, row_h: f32) -> Vec<egui::Rect> {
    let selection = crate::theme::active().selection;
    let extra = selection.gamma_multiply(0.6);
    let mut found = Vec::new();
    for clipped in &out.shapes {
        if let egui::Shape::Rect(rect) = &clipped.shape
            && (rect.rect.height() - row_h).abs() < 0.5
            && (rect.fill == selection || rect.fill == extra)
        {
            found.push(rect.rect);
        }
    }
    found
}
/// A pair decoration must never be painted in helix mode: the reader read its fill as "the
/// brackets are selected" (`mi[` left the range on `abc` while `[` and `]` looked covered).
#[test]
fn no_pair_underline_is_painted_while_helix_mode_is_on() {
    let ctx = egui::Context::default();
    let mut app = app_with("x [abc] y\n");
    let mut out = frame(&ctx, &mut app, Vec::new());
    for event in crate::app::control_keys::parse("l l l m i [").expect("a key spec") {
        out = frame(&ctx, &mut app, vec![event]);
    }
    // The old decoration was a full-row fill at alpha 44; the new one is a 2 px underline at 160.
    // Neither may appear while helix mode is on.
    let decorations = out
        .shapes
        .iter()
        .filter(|shape| {
            matches!(
                &shape.shape,
                egui::Shape::Rect(rect)
                    if rect.fill.a() == 44
                        || (rect.fill.a() == 160 && (rect.rect.height() - 2.0).abs() < 0.5)
            )
        })
        .count();
    assert_eq!(decorations, 0, "a pair decoration was painted in helix mode");
}
