//! Moving a whole palette by one number: 亮度, in the only place that touches every token.
//!
//! The shift lands on each channel of each colour, so one slider tilts the entire look without
//! any control having its own colour. Because it is applied after the pack, a reader can keep
//! their pack and still make the page a little darker.

use cpui::Color;

use crate::theme::Palette;

/// How far a palette may shift, in channel steps.
pub const MIN: i32 = -20;
pub const MAX: i32 = 20;

/// Shift every channel of every colour in `palette` by `offset`, clamped to the range.
pub(crate) fn brightened(palette: Palette, offset: i32) -> Palette {
    let shift = offset.clamp(MIN, MAX) as f32 / 255.0;
    if shift == 0.0 {
        return palette;
    }
    let adjust = |colour: Color| Color {
        r: (colour.r + shift).clamp(0.0, 1.0),
        g: (colour.g + shift).clamp(0.0, 1.0),
        b: (colour.b + shift).clamp(0.0, 1.0),
        a: colour.a,
    };
    let syntax = palette.syntax;
    Palette {
        chrome: adjust(palette.chrome),
        card: adjust(palette.card),
        border: adjust(palette.border),
        border_soft: adjust(palette.border_soft),
        text: adjust(palette.text),
        text2: adjust(palette.text2),
        text3: adjust(palette.text3),
        accent: adjust(palette.accent),
        accent_soft: adjust(palette.accent_soft),
        link: adjust(palette.link),
        selection: adjust(palette.selection),
        hover: adjust(palette.hover),
        pressed: adjust(palette.pressed),
        close_hover: adjust(palette.close_hover),
        line_band: adjust(palette.line_band),
        guide: adjust(palette.guide),
        gutter: adjust(palette.gutter),
        syntax: crate::theme::Syntax {
            keyword: adjust(syntax.keyword),
            string: adjust(syntax.string),
            number: adjust(syntax.number),
            comment: adjust(syntax.comment),
            function: adjust(syntax.function),
            kind: adjust(syntax.kind),
        },
        error: adjust(palette.error),
    }
}

#[cfg(test)]
mod tests {
    use super::brightened;
    use crate::theme::{Palette, byte};

    #[test]
    fn zero_leaves_every_colour_alone() {
        let before = Palette::dark();
        let after = brightened(before, 0);
        assert_eq!(after.card, before.card);
        assert_eq!(after.text, before.text);
    }

    #[test]
    fn a_shift_moves_each_channel_by_the_same_amount() {
        let before = Palette::dark();
        let after = brightened(before, 4);
        assert_eq!(i16::from(byte(after.card.r)) - i16::from(byte(before.card.r)), 4);
        assert_eq!(i16::from(byte(after.text.g)) - i16::from(byte(before.text.g)), 4);
    }

    #[test]
    fn a_white_page_cannot_go_past_white() {
        let white = Palette::light();
        let after = brightened(white, 20);
        assert_eq!(byte(after.card.r), 255);
        assert_eq!(byte(after.card.g), 255);
    }
}
