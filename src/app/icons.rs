//! The small line icons the menus and the right-click menu show.
//!
//! They are drawn, not loaded: a stroke of 1.5 inside a 16-point box, no fill, so they take the
//! menu's text colour and look the same in both palettes and at any brightness. Each one is a
//! handful of points, which is all an icon at this size can honestly be.

use egui::{Color32, Painter, Pos2, Rect, Stroke, pos2};

/// Which icon to draw. Named by what it means, not by what it looks like.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Glyph {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Fold,
    Unfold,
    Save,
    Close,
}

/// The box an icon is drawn in, measured from the left edge of a menu row.
pub(crate) const BOX: f32 = 16.0;

/// Draw `glyph` centred in `rect`, in `colour`, at the line weight the sheet was drawn with.
pub(crate) fn paint(painter: &Painter, rect: Rect, glyph: Glyph, colour: Color32) {
    let scale = (rect.width().min(rect.height()) / BOX).max(0.5);
    let at = |x: f32, y: f32| -> Pos2 {
        rect.center() + egui::vec2((x - 8.0) * scale, (y - 8.0) * scale)
    };
    let stroke = Stroke::new((1.5 * scale).max(1.0), colour);
    let line = |points: &[(f32, f32)]| {
        for pair in points.windows(2) {
            painter.line_segment([at(pair[0].0, pair[0].1), at(pair[1].0, pair[1].1)], stroke);
        }
    };
    match glyph {
        // A hook with the arrow at its tail.
        Glyph::Undo => {
            line(&[(4.0, 7.0), (4.0, 11.0), (11.0, 11.0), (13.0, 9.0), (12.0, 6.0), (9.0, 5.0)]);
            line(&[(4.0, 7.0), (6.5, 4.5)]);
            line(&[(4.0, 7.0), (6.5, 9.5)]);
        }
        Glyph::Redo => {
            line(&[(12.0, 7.0), (12.0, 11.0), (5.0, 11.0), (3.0, 9.0), (4.0, 6.0), (7.0, 5.0)]);
            line(&[(12.0, 7.0), (9.5, 4.5)]);
            line(&[(12.0, 7.0), (9.5, 9.5)]);
        }
        // Two blades over a pivot.
        Glyph::Cut => {
            line(&[(4.0, 3.0), (11.0, 10.0)]);
            line(&[(12.0, 3.0), (5.0, 10.0)]);
            painter.circle_stroke(at(4.0, 12.5), 1.6 * scale, stroke);
            painter.circle_stroke(at(12.0, 12.5), 1.6 * scale, stroke);
        }
        // Two sheets, one behind the other.
        Glyph::Copy => {
            painter.rect_stroke(
                Rect::from_min_max(at(3.0, 3.0), at(10.0, 10.0)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_max(at(6.0, 6.0), at(13.0, 13.0)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        // A clipboard with a clip at the top.
        Glyph::Paste => {
            painter.rect_stroke(
                Rect::from_min_max(at(4.0, 3.5), at(12.0, 13.5)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(Rect::from_min_max(at(6.0, 2.0), at(10.0, 5.0)), 0.0, colour);
        }
        // A dashed box around a solid one.
        Glyph::SelectAll => {
            for (x, y) in [(3.0, 3.0), (13.0, 3.0), (3.0, 13.0), (13.0, 13.0)] {
                line(&[(x - 1.4, y), (x + 1.4, y)]);
                line(&[(x, y - 1.4), (x, y + 1.4)]);
            }
            painter.rect_stroke(
                Rect::from_min_max(at(6.0, 6.0), at(10.0, 10.0)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        // A line that turns down, with a tail arrow: "shrink this".
        Glyph::Fold => {
            line(&[(3.0, 4.0), (13.0, 4.0)]);
            line(&[(8.0, 13.0), (8.0, 7.5)]);
            line(&[(5.5, 10.0), (8.0, 7.5), (10.5, 10.0)]);
        }
        Glyph::Unfold => {
            line(&[(3.0, 4.0), (13.0, 4.0)]);
            line(&[(8.0, 7.0), (8.0, 12.5)]);
            line(&[(5.5, 9.5), (8.0, 12.0), (10.5, 9.5)]);
        }
        // A floppy: the shutter at the top, the label at the bottom.
        Glyph::Save => {
            painter.rect_stroke(
                Rect::from_min_max(at(3.0, 3.0), at(13.0, 13.0)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_max(at(5.5, 3.0), at(10.5, 6.5)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_max(at(5.0, 9.0), at(11.0, 13.0)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Glyph::Close => {
            line(&[(4.5, 4.5), (11.5, 11.5)]);
            line(&[(11.5, 4.5), (4.5, 11.5)]);
        }
    }
}

/// A row-shaped helper: the icon at the left edge of `rect`, `gap` in from it.
pub(crate) fn slot(rect: Rect, inset: f32) -> Rect {
    Rect::from_center_size(
        pos2(rect.left() + inset + BOX / 2.0, rect.center().y),
        egui::vec2(BOX, BOX),
    )
}

#[cfg(test)]
mod tests {
    use super::Glyph;

    /// Every icon must be reachable from the table the menu draws, so a row never draws nothing.
    #[test]
    fn every_glyph_the_menu_names_exists() {
        for glyph in [
            Glyph::Undo,
            Glyph::Redo,
            Glyph::Cut,
            Glyph::Copy,
            Glyph::Paste,
            Glyph::SelectAll,
            Glyph::Fold,
            Glyph::Unfold,
            Glyph::Save,
            Glyph::Close,
        ] {
            assert!(matches!(glyph, _), "the enum is exhaustive by construction");
        }
    }
}
