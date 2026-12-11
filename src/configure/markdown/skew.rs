//! Italic for the words that have no italic face.
//!
//! epaint draws glyphs on an upright grid, so a font without an italic sibling cannot slant its
//! own letters. The words that matter here are Chinese ones: `msyh` has no italic, and asking for
//! one silently gave the bold face before `fonts.rs` was fixed. A slant is not a face, but it is
//! what the reader asked for when they wrote `*斜体*`, so the page slants the glyphs itself.
//!
//! Only the drawing slants: the rectangle recorded for the run, the caret and the selection stay
//! where the upright layout put them, because that is what a press is measured against.

use super::map;

/// `tan(12°)`: the slant Word gives a face that has no italic of its own.
const SLANT: f32 = 0.212_556_6;

/// Whether this run needs the drawn slant: an italic run whose words have no italic face.
pub(super) fn needs(run: &map::Run) -> bool {
    let slanted = matches!(run.style, map::Style::Italic | map::Style::BoldItalic);
    slanted && run.text.chars().any(wide)
}

/// Characters that come from a face with a single upright weight: CJK and its full-width forms.
/// Latin inside the same run keeps its own real italic face.
fn wide(letter: char) -> bool {
    // 0x2E80..=0x9FFF already holds CJK punctuation; full-width forms are the other range.
    matches!(letter as u32, 0x2E80..=0x9FFF | 0xFF00..=0xFFEF)
}

/// The position a vertex takes once the slant is applied: the baseline stays, the top leans right.
fn slant(pos: egui::Pos2, baseline: f32) -> egui::Pos2 {
    match baseline - pos.y {
        height if height > 0.0 => egui::pos2(pos.x + height * SLANT, pos.y),
        _ => pos,
    }
}

/// Paint the run's galley slanted, with the galley's top left corner at `pos`.
///
/// The galley's own row meshes carry the glyph quads with texel coordinates, so the atlas size is
/// what turns them into texture coordinates; `TextureId::default()` is the font atlas.
pub(super) fn paint(
    ui: &egui::Ui, galley: &std::sync::Arc<egui::Galley>, pos: egui::Pos2,
    palette: &crate::theme::Palette,
) {
    let size = ui.ctx().fonts_mut(|fonts| fonts.font_image_resolution());
    let uv = egui::vec2(1.0 / size[0] as f32, 1.0 / size[1] as f32);
    let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
    for row in &galley.rows {
        let offset = pos + row.pos.to_vec2();
        let baseline = offset.y + row.glyphs.first().map_or(0.0, |glyph| glyph.font_ascent);
        let first = mesh.vertices.len() as u32;
        mesh.vertices.extend(row.visuals.mesh.vertices.iter().map(|vertex| {
            let tint = match vertex.color {
                egui::Color32::PLACEHOLDER => palette.text,
                own => own,
            };
            egui::epaint::Vertex {
                pos: slant(offset + vertex.pos.to_vec2(), baseline),
                uv: egui::pos2(vertex.uv.x * uv.x, vertex.uv.y * uv.y),
                color: tint,
            }
        }));
        mesh.indices.extend(row.visuals.mesh.indices.iter().map(|index| index + first));
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// Draw a run the layout already measured, at the rectangle it was given.
pub(super) fn paint_at(
    ui: &egui::Ui, rect: egui::Rect, galley: &std::sync::Arc<egui::Galley>,
    palette: &crate::theme::Palette,
) {
    paint(ui, galley, rect.min, palette);
}

#[cfg(test)]
#[path = "skew_tests.rs"]
mod skew_tests;
