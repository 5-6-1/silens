//! The colours a palette derives from its own paper.
//!
//! A pack supplies the paper and the ink; the surfaces between them cannot be left to a pack,
//! because a pack that forgets one draws a panel the colour of the page. They are computed here
//! instead, from the paper the pack did supply.

use egui::Color32;

use super::{Palette, blend};

impl Palette {
    /// A search hit: the selection's colour, softened, so the two read as one family.
    pub fn find_hit(&self) -> Color32 {
        blend(self.selection, self.card, 0.45)
    }

    /// The hit the reader is on: the selection itself, which is what the caret selects with.
    pub fn find_current(&self) -> Color32 {
        self.selection
    }

    /// The paper a code fence sits on.
    ///
    /// `extreme_bg_color` inherited from egui is a darker *card*, which on a dark palette lands
    /// five points away from the page — a fence drawn in it reads as no fence at all. A surface
    /// is derived from the paper instead: on a dark paper it lifts, on a light one it settles,
    /// so both read as "a panel on the page" and a theme pack cannot forget to bring one.
    pub fn code_surface(&self) -> Color32 {
        if luma(self.card) < 128.0 {
            blend(self.card, Color32::from_rgb(255, 255, 255), 0.07)
        } else {
            blend(self.card, self.text, 0.04)
        }
    }

    /// The neutral band behind a table's header.
    ///
    /// Not `code_surface`: a band that borrows the page's own hue reads as a quote. A table header
    /// is a step of grey on either paper, which is what the page drew before the flow was ours.
    pub fn faint_surface(&self) -> Color32 {
        if luma(self.card) < 128.0 {
            Color32::from_rgb(34, 34, 34)
        } else {
            Color32::from_rgb(250, 250, 250)
        }
    }
}

/// How bright a colour reads, which is how a surface is derived from the paper it sits on.
fn luma(colour: Color32) -> f32 {
    0.299 * colour.r() as f32 + 0.587 * colour.g() as f32 + 0.114 * colour.b() as f32
}
