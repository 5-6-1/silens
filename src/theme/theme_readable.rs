//! Making a pack's own token colours readable on that pack's own paper.
//!
//! A scheme is written for the page it ships with: Material Forest's comment is `#005454` on
//! `#002020`, Material Lighter's type name is `#E2931D` on `#FAFAFA`. Both are faithful and both
//! are unreadable. Each token colour is checked against the paper it will sit on; when contrast
//! falls below the threshold, it is blended toward whichever of black or white clears the bar
//! while retaining as much of the original colour as possible. Links receive the same treatment,
//! and a colour that already clears the bar is left exactly as the scheme states it.

use cpui::Color;

use super::{Palette, blend, luma, rgb, turned};

/// The contrast a token needs against its paper, the same bar WCAG sets for ordinary text.
const TOKEN_CONTRAST: f32 = 4.5;

impl Palette {
    /// The same palette with token colours every reader can actually see.
    pub(crate) fn with_readable_syntax(mut self) -> Self {
        // A link is text a reader must read, so it gets the same bar as a token.
        self.link = readable_token(self.link, self.card);
        self.syntax.keyword = readable_token(self.syntax.keyword, self.card);
        self.syntax.string = readable_token(self.syntax.string, self.card);
        self.syntax.number = readable_token(self.syntax.number, self.card);
        self.syntax.comment = readable_token(self.syntax.comment, self.card);
        self.syntax.function = readable_token(self.syntax.function, self.card);
        self.syntax.kind = readable_token(self.syntax.kind, self.card);
        self
    }

    /// Colours for normalized server roles, derived from the current theme's own tokens.
    pub(crate) fn semantic_color(&self, role: crate::lsp::SemanticRole) -> Color {
        use crate::lsp::SemanticRole::{
            Attribute, Comment, Constant, Function, Keyword, Macro, Method, Number, Parameter,
            Property, String, Type, Variable,
        };
        let syntax = self.syntax;
        let derived = match role {
            Keyword => syntax.keyword,
            Type => syntax.kind,
            Function => syntax.function,
            // Neighbouring hues keep same-family roles distinguishable without leaving the pack.
            Method => turned(syntax.function, 24.0),
            Parameter => turned(syntax.string, -28.0),
            Property => turned(syntax.function, -60.0),
            Variable => self.text,
            Constant => turned(syntax.number, -35.0),
            Macro => turned(syntax.keyword, 28.0),
            Attribute => blend(syntax.kind, syntax.keyword, 0.5),
            Comment => syntax.comment,
            String => syntax.string,
            Number => syntax.number,
        };
        readable_token(derived, self.card)
    }
}

/// Keep a token's hue when it is readable; otherwise move it toward black or white just enough.
fn readable_token(colour: Color, paper: Color) -> Color {
    if contrast(colour, paper) >= TOKEN_CONTRAST {
        return colour;
    }
    let away = if luma(paper) >= 128.0 { rgb(0, 0, 0) } else { rgb(255, 255, 255) };
    for step in 1..=10 {
        let out = blend(colour, away, step as f32 / 10.0);
        if contrast(out, paper) >= TOKEN_CONTRAST {
            return out;
        }
    }
    away
}

/// Relative luminance the way WCAG defines it, used only to judge a token against the paper.
fn luminance(colour: Color) -> f32 {
    let channel = |value: f32| {
        if value <= 0.039_28 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(colour.r) + 0.7152 * channel(colour.g) + 0.0722 * channel(colour.b)
}

/// The contrast ratio between two colours, from 1.0 (identical) to 21.0 (black on white).
pub(crate) fn contrast(a: Color, b: Color) -> f32 {
    let (first, second) = (luminance(a), luminance(b));
    let (high, low) = if first > second { (first, second) } else { (second, first) };
    (high + 0.05) / (low + 0.05)
}

#[cfg(test)]
mod tests {
    use super::contrast;
    use crate::lsp::SemanticRole;
    use crate::theme::{Choice, Palette, byte, rgb, rgba, turned};
    use cpui::Color;

    const ROLES: [SemanticRole; 13] = [
        SemanticRole::Keyword,
        SemanticRole::Type,
        SemanticRole::Function,
        SemanticRole::Method,
        SemanticRole::Parameter,
        SemanticRole::Property,
        SemanticRole::Variable,
        SemanticRole::Constant,
        SemanticRole::Macro,
        SemanticRole::Attribute,
        SemanticRole::Comment,
        SemanticRole::String,
        SemanticRole::Number,
    ];

    fn hue(colour: Color) -> f32 {
        let (r, g, b) = (colour.r, colour.g, colour.b);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        if delta < 1e-6 {
            return 0.0;
        }
        let base = if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        base.rem_euclid(360.0)
    }

    fn hue_gap(a: Color, b: Color) -> f32 {
        let gap = (hue(a) - hue(b)).abs();
        gap.min(360.0 - gap)
    }

    fn built_in_palettes() -> Vec<Palette> {
        let mut palettes =
            vec![Palette::light().with_readable_syntax(), Palette::dark().with_readable_syntax()];
        for (name, _) in crate::theme::theme_builtin::BUILT_IN {
            let theme = if name.contains("Lighter") { "light" } else { "dark" };
            let choice =
                Choice { theme: theme.to_owned(), pack: Some((*name).to_owned()), brightness: 0 };
            palettes.push(super::super::packs::resolve(&choice));
        }
        palettes
    }

    #[test]
    fn semantic_roles_keep_their_own_readable_colours_in_every_built_in_theme() {
        for palette in built_in_palettes() {
            let colours: Vec<Color> =
                ROLES.iter().map(|role| palette.semantic_color(*role)).collect();
            for (role, colour) in ROLES.iter().zip(&colours) {
                assert!(
                    contrast(*colour, palette.card) >= 4.49,
                    "{role:?} is unreadable in {:?}: {:?} on {:?}",
                    palette.card,
                    colour,
                    palette.card
                );
            }
            for (i, first) in colours.iter().enumerate() {
                for (j, second) in colours.iter().enumerate().skip(i + 1) {
                    let distance = ((i32::from(byte(first.r)) - i32::from(byte(second.r))).pow(2)
                        + (i32::from(byte(first.g)) - i32::from(byte(second.g))).pow(2)
                        + (i32::from(byte(first.b)) - i32::from(byte(second.b))).pow(2))
                        as f32;
                    assert!(
                        distance.sqrt() >= 18.0,
                        "{:?} and {:?} are too close: {:?} vs {:?}",
                        ROLES[i],
                        ROLES[j],
                        first,
                        second
                    );
                }
            }
            let role = |wanted: SemanticRole| palette.semantic_color(wanted);
            assert!(hue_gap(role(SemanticRole::Function), role(SemanticRole::Method)) >= 18.0);
            assert!(hue_gap(role(SemanticRole::Keyword), role(SemanticRole::Macro)) >= 18.0);
            assert!(hue_gap(role(SemanticRole::Number), role(SemanticRole::Constant)) >= 20.0);
            assert!(hue_gap(role(SemanticRole::Number), role(SemanticRole::Parameter)) >= 20.0);
            assert!(hue_gap(role(SemanticRole::Type), role(SemanticRole::Parameter)) >= 12.0);
            assert!(hue_gap(role(SemanticRole::Function), role(SemanticRole::Property)) >= 30.0);
            assert!(hue_gap(role(SemanticRole::String), role(SemanticRole::Property)) >= 30.0);
        }
    }

    #[test]
    fn turning_a_hue_keeps_alpha_and_changes_the_colour() {
        let original = rgba(0xC7, 0x92, 0xEA, 200);
        let shifted = turned(original, 28.0);
        assert_eq!(byte(shifted.a), 200);
        assert_ne!(shifted, original);
        assert!(hue_gap(shifted, original) >= 25.0);
    }

    #[test]
    fn rgb_helper_builds_opaque_colour() {
        assert_eq!(rgb(1, 2, 3).a, 1.0);
    }
}
