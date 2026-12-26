//! Making a pack's own token colours readable on that pack's own paper.
//!
//! A scheme is written for the page it ships with: Material Forest's comment is `#005454` on
//! `#002020`, Material Lighter's type name is `#E2931D` on `#FAFAFA`. Both are faithful and both
//! are unreadable. Each token colour is checked against the paper it will sit on; when contrast
//! falls below the threshold, it is blended toward whichever of black or white clears the bar
//! while retaining as much of the original colour as possible. Links receive the same treatment,
//! and a colour that already clears the bar is left exactly as the scheme states it.

use egui::Color32;

use super::Palette;

/// The contrast a token needs against its paper, the same bar WCAG sets for ordinary text.
const TOKEN_CONTRAST: f32 = 4.5;

impl Palette {
    /// The same palette with token colours every reader can actually see.
    pub(crate) fn with_readable_syntax(mut self) -> Self {
        let paper = self.card;
        let light =
            0.299 * paper.r() as f32 + 0.587 * paper.g() as f32 + 0.114 * paper.b() as f32 >= 128.0;
        let away = if light { Color32::BLACK } else { Color32::WHITE };
        let lift = |colour: Color32| -> Color32 {
            if contrast(colour, paper) >= TOKEN_CONTRAST {
                return colour;
            }
            let mut out = colour;
            for step in 1..=10 {
                out = super::blend(colour, away, step as f32 / 10.0);
                if contrast(out, paper) >= TOKEN_CONTRAST {
                    break;
                }
            }
            out
        };
        // A link is text a reader must read, so it gets the same bar as a token.
        self.link = lift(self.link);
        self.syntax.keyword = lift(self.syntax.keyword);
        self.syntax.string = lift(self.syntax.string);
        self.syntax.number = lift(self.syntax.number);
        self.syntax.comment = lift(self.syntax.comment);
        self.syntax.function = lift(self.syntax.function);
        self.syntax.kind = lift(self.syntax.kind);
        self
    }
}

/// Relative luminance the way WCAG defines it, used only to judge a token against the paper.
fn luminance(colour: Color32) -> f32 {
    let channel = |value: u8| {
        let scaled = f32::from(value) / 255.0;
        if scaled <= 0.039_28 { scaled / 12.92 } else { ((scaled + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(colour.r()) + 0.7152 * channel(colour.g()) + 0.0722 * channel(colour.b())
}

/// The contrast ratio between two colours, from 1.0 (identical) to 21.0 (black on white).
pub(crate) fn contrast(a: Color32, b: Color32) -> f32 {
    let (first, second) = (luminance(a), luminance(b));
    let (high, low) = if first > second { (first, second) } else { (second, first) };
    (high + 0.05) / (low + 0.05)
}
