//! The small line icons the menus and the right-click menu show.
//!
//! They are drawn, not loaded: strokes of 1.5 inside a 16-point box, no fill, so an icon takes
//! the colour of the text beside it and looks the same in both palettes and at any brightness.
//! Each one is a short table of points, which is all an icon at this size can honestly be.

use egui::{Color32, Painter, Rect, Stroke};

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
    New,
    Rename,
    Open,
    OpenFolder,
    Recent,
    SaveAs,
    Quit,
    Find,
    Goto,
    Typography,
    Outline,
    History,
    Wrap,
    LargeFile,
    Theme,
    Pin,
    Keyboard,
    /// Two letters, one smaller: the size of the type.
    Size,
    /// A sun: how bright the paper is.
    Brightness,
    /// A globe: the language the window speaks.
    Language,
    /// A toothed wheel: the settings sheet.
    Settings,
    /// A tick: a setting that is on, and a tool that sits in the bar.
    Check,
    /// A circular arrow: lay the page out again from the file.
    Refresh,
}
use super::icons_ink::ink;

/// The box an icon is drawn in.
pub(crate) const BOX: f32 = 16.0;

/// Draw `glyph` centred in `rect`, in `colour`, at the weight the sheet was drawn with.
pub(crate) fn paint(painter: &Painter, rect: Rect, glyph: Glyph, colour: Color32) {
    let scale = (rect.width().min(rect.height()) / BOX).max(0.5)
        * if glyph == Glyph::Settings { 0.82 } else { 1.0 };
    let at = |x: f32, y: f32| rect.center() + egui::vec2((x - 8.0) * scale, (y - 8.0) * scale);
    // The settings cog has many more turns than the other glyphs: its full outline and common
    // weight made it the darkest thing in the caption. Keep a slimmer, quieter version.
    let (weight, colour) = match glyph {
        Glyph::Settings => (0.95, colour.gamma_multiply(0.74)),
        _ => (1.5, colour),
    };
    let stroke = Stroke::new((weight * scale).max(1.0), colour);
    let ink = ink(glyph);
    for line in ink.lines {
        for pair in line.windows(2) {
            painter.line_segment([at(pair[0].0, pair[0].1), at(pair[1].0, pair[1].1)], stroke);
        }
    }
    for (x, y, radius) in ink.circles {
        painter.circle_stroke(at(*x, *y), radius * scale, stroke);
    }
    for (x, y, width, height) in ink.boxes {
        painter.rect_stroke(
            Rect::from_min_max(at(*x, *y), at(x + width, y + height)),
            0.0,
            stroke,
            egui::StrokeKind::Inside,
        );
    }
}

/// The slot an icon occupies at the left edge of a row, `inset` in from it.
pub(crate) fn slot(rect: Rect, inset: f32) -> Rect {
    Rect::from_center_size(
        egui::pos2(rect.left() + inset + BOX / 2.0, rect.center().y),
        egui::vec2(BOX, BOX),
    )
}

#[cfg(test)]
mod tests {
    use super::{Glyph, ink};

    /// Every icon is reachable; a row with a glyph never draws an empty box.
    #[test]
    fn every_glyph_draws_something() {
        for glyph in ALL {
            let ink = ink(*glyph);
            let drawn = !ink.lines.is_empty() || !ink.circles.is_empty() || !ink.boxes.is_empty();
            assert!(drawn, "{glyph:?} has no strokes");
        }
    }

    const ALL: &[Glyph] = &[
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
        Glyph::New,
        Glyph::Rename,
        Glyph::Open,
        Glyph::OpenFolder,
        Glyph::Recent,
        Glyph::SaveAs,
        Glyph::Quit,
        Glyph::Find,
        Glyph::Goto,
        Glyph::Typography,
        Glyph::Outline,
        Glyph::History,
        Glyph::Wrap,
        Glyph::LargeFile,
        Glyph::Theme,
        Glyph::Pin,
        Glyph::Keyboard,
        Glyph::Size,
        Glyph::Brightness,
        Glyph::Language,
        Glyph::Settings,
        Glyph::Check,
        Glyph::Refresh,
    ];
}
