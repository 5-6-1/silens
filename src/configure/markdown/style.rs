//! The page's own text styles and colours, set once per frame before it lays anything out.
//!
//! Everything here is a *multiple of the body size*: the reader picks one number in 排版, and the
//! page keeps that proportion between words, code and links. Sizes that came from somewhere else
//! would drift the moment the parameter changed.

use crate::theme::Palette;

/// Point the ambient egui style at the page's body size, family and surfaces.
pub(crate) fn apply(ui: &mut egui::Ui, size: f32, family: &egui::FontFamily, palette: &Palette) {
    let style = ui.style_mut();
    style.text_styles.insert(egui::TextStyle::Body, egui::FontId::new(size, family.clone()));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::new(size * 0.85, family.clone()));
    // Code keeps the body's family: the reader chose one face for this configuration.
    style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::new(size, family.clone()));
    // A link has to look like something you can touch.
    style.visuals.hyperlink_color = palette.accent;
    // A fence is a surface of its own, so it takes the code colour; `text_edit_bg_color` too,
    // because a fence is painted by a `TextEdit` and a theme pack may set that one instead.
    style.visuals.extreme_bg_color = palette.code_surface();
    style.visuals.text_edit_bg_color = Some(palette.code_surface());
    // 1.5 line height, measured off Zed and Quick Look; block margins carry the gap, so the flow
    // adds no vertical spacing of its own. Grid rows (tables) take their minimum from interact_size.
    style.spacing.item_spacing = egui::vec2(size * 0.35, 0.0);
    style.spacing.interact_size.y = size * 0.82;
    // A fence's painter reads its surface from the context, not from the style it was given.
    ui.ctx().data_mut(|data| {
        data.insert_temp(egui::Id::unique("just-open/code-surface"), palette.code_surface());
    });
}
