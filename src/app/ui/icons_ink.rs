//! The point tables behind [super::icons].
//!
//! Kept apart from the painter so each file stays inside the line budget: the table is
//! data and changes whenever an icon is added, the painter does not.

use super::icons::Glyph;

/// The drawing of one icon: polylines, circles and rectangles in the 16-point box.
pub(super) struct Ink {
    pub(super) lines: &'static [&'static [(f32, f32)]],
    pub(super) circles: &'static [(f32, f32, f32)],
    pub(super) boxes: &'static [(f32, f32, f32, f32)],
}

const NO_CIRCLES: &[(f32, f32, f32)] = &[];
const NO_BOXES: &[(f32, f32, f32, f32)] = &[];

pub(super) fn ink(glyph: Glyph) -> Ink {
    match glyph {
        // A hook with the arrow at its tail.
        Glyph::Undo => Ink {
            lines: &[
                &[(4.0, 7.0), (4.0, 11.0), (11.0, 11.0), (13.0, 9.0), (12.0, 6.0), (9.0, 5.0)],
                &[(4.0, 7.0), (6.5, 4.5)],
                &[(4.0, 7.0), (6.5, 9.5)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        Glyph::Redo => Ink {
            lines: &[
                &[(12.0, 7.0), (12.0, 11.0), (5.0, 11.0), (3.0, 9.0), (4.0, 6.0), (7.0, 5.0)],
                &[(12.0, 7.0), (9.5, 4.5)],
                &[(12.0, 7.0), (9.5, 9.5)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // Two blades over a pivot.
        Glyph::Cut => Ink {
            lines: &[&[(4.0, 3.0), (11.0, 10.0)], &[(12.0, 3.0), (5.0, 10.0)]],
            circles: &[(4.0, 12.0, 1.7), (12.0, 12.0, 1.7)],
            boxes: NO_BOXES,
        },
        // Two sheets, one behind the other.
        Glyph::Copy => Ink {
            lines: &[],
            circles: NO_CIRCLES,
            boxes: &[(2.5, 2.5, 8.0, 8.0), (5.5, 5.5, 8.0, 8.0)],
        },
        // A clipboard with a clip at the top.
        Glyph::Paste => Ink {
            lines: &[],
            circles: NO_CIRCLES,
            boxes: &[(3.5, 3.0, 9.0, 10.5), (6.0, 1.5, 4.0, 3.0)],
        },
        // A dashed box around a solid one.
        Glyph::SelectAll => Ink {
            lines: &[
                &[(2.0, 3.0), (3.6, 3.0)],
                &[(12.4, 3.0), (14.0, 3.0)],
                &[(2.0, 13.0), (3.6, 13.0)],
                &[(12.4, 13.0), (14.0, 13.0)],
                &[(3.0, 2.0), (3.0, 3.6)],
                &[(3.0, 12.4), (3.0, 14.0)],
                &[(13.0, 2.0), (13.0, 3.6)],
                &[(13.0, 12.4), (13.0, 14.0)],
            ],
            circles: NO_CIRCLES,
            boxes: &[(6.0, 6.0, 4.0, 4.0)],
        },
        // A line that turns down, arrow at the end: "shrink this".
        Glyph::Fold => Ink {
            lines: &[
                &[(2.5, 4.0), (13.5, 4.0)],
                &[(8.0, 13.0), (8.0, 7.5)],
                &[(5.5, 10.0), (8.0, 7.5), (10.5, 10.0)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        Glyph::Unfold => Ink {
            lines: &[
                &[(2.5, 4.0), (13.5, 4.0)],
                &[(8.0, 7.0), (8.0, 12.5)],
                &[(5.5, 9.5), (8.0, 12.0), (10.5, 9.5)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A floppy: the shutter at the top, the label at the bottom.
        Glyph::Save => Ink {
            lines: &[],
            circles: NO_CIRCLES,
            boxes: &[(2.5, 2.5, 11.0, 11.0), (5.5, 2.5, 5.0, 3.5), (5.0, 9.0, 6.0, 4.0)],
        },
        // A floppy with an arrow leaving it: save somewhere else.
        Glyph::SaveAs => Ink {
            lines: &[&[(10.5, 9.0), (13.5, 12.0)], &[(10.8, 12.0), (13.5, 12.0), (13.5, 9.3)]],
            circles: NO_CIRCLES,
            boxes: &[(2.0, 2.5, 8.5, 11.0)],
        },
        Glyph::Close => Ink {
            lines: &[&[(4.5, 4.5), (11.5, 11.5)], &[(11.5, 4.5), (4.5, 11.5)]],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A page with a corner folded and a plus: a new one.
        Glyph::New => Ink {
            lines: &[&[(6.0, 8.5), (10.0, 8.5)], &[(8.0, 6.5), (8.0, 10.5)]],
            circles: NO_CIRCLES,
            boxes: &[(3.0, 2.0, 9.0, 12.0)],
        },
        // A pencil over a line: rename this.
        Glyph::Rename => Ink {
            lines: &[
                &[(3.0, 12.0), (4.5, 9.0), (11.0, 2.5), (13.5, 5.0), (7.0, 11.5), (3.0, 12.0)],
                &[(3.0, 14.0), (13.0, 14.0)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A folder with an arrow: open one.
        Glyph::Open => Ink {
            lines: &[&[
                (2.5, 5.5),
                (6.5, 5.5),
                (7.5, 3.5),
                (13.5, 3.5),
                (13.5, 12.5),
                (2.5, 12.5),
                (2.5, 5.5),
            ]],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        Glyph::OpenFolder => Ink {
            lines: &[
                &[(2.5, 5.5), (6.0, 5.5), (7.0, 3.5), (12.5, 3.5), (12.5, 6.0)],
                &[(2.5, 12.5), (2.5, 5.5)],
                &[(2.5, 12.5), (13.5, 12.5)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A clock: the list of what was open before.
        Glyph::Recent => Ink {
            lines: &[&[(8.0, 4.5), (8.0, 8.5), (10.5, 10.0)]],
            circles: &[(8.0, 8.0, 5.5)],
            boxes: NO_BOXES,
        },
        Glyph::History => Ink {
            lines: &[&[(8.0, 4.5), (8.0, 8.5), (10.5, 9.5)]],
            circles: &[(8.0, 8.0, 5.5)],
            boxes: NO_BOXES,
        },
        // A door with an arrow pointing out.
        Glyph::Quit => Ink {
            lines: &[
                &[(3.0, 3.0), (3.0, 13.0)],
                &[(7.0, 8.0), (13.0, 8.0)],
                &[(10.5, 5.5), (13.0, 8.0), (10.5, 10.5)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A magnifier: circle plus handle.
        Glyph::Find => Ink {
            lines: &[&[(10.0, 10.0), (13.5, 13.5)]],
            circles: &[(7.0, 7.0, 3.7)],
            boxes: NO_BOXES,
        },
        // An arrow into a margin: jump to a line.
        Glyph::Goto => Ink {
            lines: &[
                &[(2.5, 4.0), (2.5, 12.0)],
                &[(6.0, 8.0), (13.0, 8.0)],
                &[(10.5, 5.5), (13.0, 8.0), (10.5, 10.5)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // Two letters: the type controls.
        Glyph::Typography => Ink {
            lines: &[
                &[(3.0, 12.0), (6.0, 4.0), (9.0, 12.0)],
                &[(4.2, 9.0), (7.8, 9.0)],
                &[(10.5, 12.0), (10.5, 7.0)],
                &[(10.5, 9.5), (12.0, 8.0), (13.5, 9.5), (13.5, 12.0)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // Indented list: the outline.
        Glyph::Outline => Ink {
            lines: &[
                &[(3.0, 4.0), (13.0, 4.0)],
                &[(6.0, 8.0), (13.0, 8.0)],
                &[(6.0, 12.0), (13.0, 12.0)],
                &[(3.0, 8.0), (4.0, 8.0)],
                &[(3.0, 12.0), (4.0, 12.0)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A line that bends and comes back: wrapping.
        Glyph::Wrap => Ink {
            lines: &[
                &[(2.5, 4.5), (13.5, 4.5)],
                &[(2.5, 11.5), (10.0, 11.5), (12.0, 9.5), (12.0, 8.0), (10.0, 6.0), (2.5, 6.0)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A page with an arrow going into it: load the whole thing.
        Glyph::LargeFile => Ink {
            lines: &[&[(8.0, 2.5), (8.0, 8.5)], &[(5.5, 6.0), (8.0, 8.5), (10.5, 6.0)]],
            circles: NO_CIRCLES,
            boxes: &[(3.5, 9.5, 9.0, 4.5)],
        },
        // A palette with one blob of colour: the theme.
        Glyph::Theme => Ink {
            lines: &[&[
                (13.5, 8.0),
                (13.5, 11.0),
                (10.5, 13.5),
                (5.5, 13.5),
                (2.5, 10.5),
                (2.5, 6.0),
                (5.5, 2.5),
                (10.0, 2.5),
                (13.0, 4.5),
            ]],
            circles: &[(6.0, 6.0, 1.4), (10.0, 6.0, 1.4), (6.0, 10.5, 1.4)],
            boxes: NO_BOXES,
        },
        // A pin standing on its point.
        Glyph::Pin => Ink {
            lines: &[
                &[
                    (5.5, 2.5),
                    (10.5, 2.5),
                    (10.5, 7.0),
                    (12.0, 9.5),
                    (4.0, 9.5),
                    (5.5, 7.0),
                    (5.5, 2.5),
                ],
                &[(8.0, 9.5), (8.0, 13.5)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A keyboard: a shell, a row of key marks, and the space bar.
        Glyph::Keyboard => Ink {
            lines: &[
                &[(4.5, 8.0), (4.5, 9.2)],
                &[(6.8, 8.0), (6.8, 9.2)],
                &[(9.2, 8.0), (9.2, 9.2)],
                &[(11.5, 8.0), (11.5, 9.2)],
                &[(5.6, 11.4), (10.4, 11.4)],
            ],
            circles: NO_CIRCLES,
            boxes: &[(2.4, 5.6, 11.2, 7.6)],
        },
        // A tick: two strokes, no box, so it reads as a mark rather than a button.
        Glyph::Check => Ink {
            lines: &[&[(2.8, 8.4), (6.6, 12.0), (13.2, 4.0)]],
            circles: NO_CIRCLES,
            boxes: &[],
        },
        // An arrow that goes round: the page, laid out again.
        Glyph::Refresh => Ink {
            lines: &[
                &[
                    (12.0, 10.3),
                    (10.6, 11.8),
                    (8.8, 12.5),
                    (6.8, 12.4),
                    (5.0, 11.5),
                    (3.8, 9.9),
                    (3.4, 8.0),
                    (3.8, 6.1),
                    (5.0, 4.5),
                    (6.8, 3.6),
                    (8.8, 3.5),
                    (10.6, 4.2),
                    (12.0, 5.7),
                ],
                &[(12.0, 5.7), (12.9, 2.3)],
                &[(12.0, 5.7), (8.6, 4.6)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // An A with a two-headed arrow beside it: the size of the type.
        Glyph::Size => Ink {
            lines: &[
                &[(2.5, 12.5), (5.0, 5.0), (7.5, 12.5)],
                &[(3.6, 9.9), (6.4, 9.9)],
                &[(11.0, 4.0), (11.0, 12.5)],
                &[(9.6, 5.4), (11.0, 4.0), (12.4, 5.4)],
                &[(9.6, 11.1), (11.0, 12.5), (12.4, 11.1)],
            ],
            circles: NO_CIRCLES,
            boxes: NO_BOXES,
        },
        // A sun: the disc and eight rays.
        Glyph::Brightness => Ink {
            lines: &[
                &[(8.0, 1.2), (8.0, 2.9)],
                &[(8.0, 13.1), (8.0, 14.8)],
                &[(1.2, 8.0), (2.9, 8.0)],
                &[(13.1, 8.0), (14.8, 8.0)],
                &[(3.2, 3.2), (4.4, 4.4)],
                &[(11.6, 11.6), (12.8, 12.8)],
                &[(3.2, 12.8), (4.4, 11.6)],
                &[(11.6, 4.4), (12.8, 3.2)],
            ],
            circles: &[(8.0, 8.0, 3.2)],
            boxes: NO_BOXES,
        },
        // A globe: the rim, the equator and two meridians.
        Glyph::Language => Ink {
            lines: &[
                &[(2.5, 8.0), (13.5, 8.0)],
                &[(5.0, 4.4), (5.0, 11.6)],
                &[(11.0, 4.4), (11.0, 11.6)],
            ],
            circles: &[(8.0, 8.0, 5.5)],
            boxes: NO_BOXES,
        },
        // Two sliders, each with its knob: the settings sheet.
        Glyph::Settings => Ink {
            lines: &[&[(2.5, 5.0), (13.5, 5.0)], &[(2.5, 11.0), (13.5, 11.0)]],
            circles: &[(5.6, 5.0, 1.7), (10.4, 11.0, 1.7)],
            boxes: NO_BOXES,
        },
    }
}
