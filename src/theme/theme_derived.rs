//! The colours a palette derives from its other active tokens.
//!
//! A pack supplies paper, ink and core surfaces; secondary colours and surfaces omitted by a pack
//! are derived here from the active paper, ink, card and selection colours. A pack that leaves one
//! out therefore still gets a usable panel, cursor or switch instead of inheriting the page colour.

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

    /// The block cursor: the selection's own hue, stepped away from the paper until it is ink.
    ///
    /// hx's cursor *is* the one-character selection, so the block and the band a range paints
    /// have to read as one colour at two strengths. Taking it from `accent` broke that pair —
    /// Sky Blue's accent is `#272727` and Oceanic's `#FFCC00`, so the block came out a colour
    /// belonging to no selection anywhere (and on Sky Blue, a black block on near-white paper).
    ///
    /// What still tells the two apart is how they are used, not how far apart they are: a band is
    /// a wash with the text left on top of it, a block is ink with the text knocked out. So the
    /// block keeps the selection's hue and only moves *away from the paper* — towards black on a
    /// light page, towards white on a dark one — far enough that it reads as ink. The distance is
    /// measured on the paper, because that is what every pack changes: Sky Blue's paper is
    /// `#F1FFFE`, Volcano's is `#200000`, and one fixed shade cannot be right on both.
    pub fn cursor(&self) -> Color32 {
        const APART: f32 = 130.0;
        let paper = luma(self.card);
        let away = if paper >= 128.0 { Color32::BLACK } else { Color32::WHITE };
        let mut colour = self.selection;
        for step in 1..=8 {
            colour = blend(self.selection, away, step as f32 * 0.12);
            if (luma(colour) - paper).abs() >= APART {
                break;
            }
        }
        // A selection already sitting far from the paper needs no step at all, and one that
        // cannot be moved far enough falls back to the colour the palette defines against its
        // own paper.
        if (luma(colour) - paper).abs() < APART { self.text } else { colour }
    }

    /// The filled track of an on switch.
    ///
    /// A pack's `accent` is often ink-black (Material Sky Blue, Sandy Beach) or a warning
    /// yellow; painted as a solid switch it either loses the theme's colour or disappears
    /// into the card. The selection already carries each pack's hue, so step it away from
    /// the paper until the track has the same readable weight as the cursor.
    pub fn switch_on(&self) -> Color32 {
        let chroma = self.accent.r().max(self.accent.g()).max(self.accent.b())
            - self.accent.r().min(self.accent.g()).min(self.accent.b());
        if chroma >= 28 && (luma(self.accent) - luma(self.card)).abs() >= 70.0 {
            return self.accent;
        }
        let selection = self.cursor();
        let colour = selection.r().max(selection.g()).max(selection.b())
            - selection.r().min(selection.g()).min(selection.b());
        if colour >= 12 { selection } else { self.accent }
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
