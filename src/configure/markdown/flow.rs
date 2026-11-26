//! Where each run of the page landed, so the page can be pointed at.
//!
//! The day the page is drawn by our own flow this is what the flow records; until then it answers
//! the same question from the source alone: given a width and a font, lay the runs out and say
//! where each one sits. Nothing here paints, which is what lets a test ask "what is under this
//! point" without a window.
//!
//! The page's own flow consumes this next; until then nothing here has a caller, which is why the
//! module is allowed to sit unused instead of being wired to a temporary one.

#![allow(dead_code)]

use std::ops::Range;

use super::map;

/// A run as the page drew it: its own text, the file range behind it, and where it landed.
#[derive(Clone, Debug)]
pub(crate) struct Drawn {
    pub(crate) run: map::Run,
    pub(crate) rect: egui::Rect,
    /// The laid-out text, when this rectangle came from a real layout, so a point can be turned
    /// back into the character it sits over.
    pub(crate) galley: Option<std::sync::Arc<egui::Galley>>,
}

impl Drawn {
    /// The character of this run under a page point.
    pub(crate) fn char_at(&self, point: egui::Pos2) -> usize {
        let local = egui::vec2(point.x - self.rect.min.x, point.y - self.rect.min.y);
        match self.galley.as_ref() {
            Some(galley) => galley.cursor_from_pos(local).index.0,
            None => 0,
        }
    }
}

/// How a block's text is laid out: the font it is drawn in and the gap above it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    pub(crate) size: f32,
    pub(crate) gap: f32,
}

impl Shape {
    /// The shape a block is drawn in, by kind: a heading grows with its level.
    pub(crate) fn of(block: &map::Block) -> Self {
        match block.kind {
            map::Kind::Heading(level) => {
                let size = match level {
                    1 => 30.0,
                    2 => 24.0,
                    3 => 20.0,
                    _ => 17.0,
                };
                Self { size, gap: size * 0.5 }
            }
            map::Kind::Code => Self { size: 13.0, gap: 8.0 },
            _ => Self { size: 16.0, gap: 6.0 },
        }
    }
}

/// Lay every run of every block out at `width`, starting at `origin`.
///
/// A run is measured on its own and wrapped when the line is full, which is enough to point at it:
/// the page's own flow will hand over exact rectangles later, and this keeps the caret work ahead
/// of the drawing work.
pub(crate) fn drawn(
    ctx: &egui::Context, blocks: &[map::Block], width: f32, family: egui::FontFamily,
    origin: egui::Pos2,
) -> Vec<Drawn> {
    let mut placed = Vec::new();
    let mut y = origin.y;
    for block in blocks {
        let shape = Shape::of(block);
        y += shape.gap;
        let font = egui::FontId::new(shape.size, family.clone());
        let mut x = origin.x;
        for run in &block.runs {
            let job = egui::text::LayoutJob::simple(
                run.text.clone(),
                font.clone(),
                egui::Color32::PLACEHOLDER,
                width.max(40.0),
            );
            let galley = ctx.fonts_mut(|fonts| fonts.layout_job(job));
            let size = egui::vec2(galley.size().x.min(width), galley.size().y.max(shape.size));
            if x > origin.x && x + size.x > origin.x + width {
                y += size.y;
                x = origin.x;
            }
            let rect = egui::Rect::from_min_size(egui::pos2(x, y), size);
            placed.push(Drawn { run: run.clone(), rect, galley: Some(galley) });
            x += size.x;
        }
        y += shape.size;
    }
    placed
}

/// The runs whose rectangles fall inside a band, which is what a selection paints.
pub(crate) fn in_band(drawn: &[Drawn], top: f32, bottom: f32) -> Vec<&Drawn> {
    drawn.iter().filter(|run| run.rect.max.y > top && run.rect.min.y < bottom).collect()
}

/// The blocks a range of the file touches, as indices into `blocks`.
pub(crate) fn blocks_touching(blocks: &[map::Block], range: Range<usize>) -> Vec<usize> {
    blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| block.source.start < range.end && range.start < block.source.end)
        .map(|(index, _)| index)
        .collect()
}

/// Draw the page from the source: the flow this module lays out is what paints it.
///
/// The look follows the same rules the rest of the app uses — the configuration's font family and
/// size, the palette's text and code surface — so a block drawn here is the same shape and the same
/// colour as the one the page showed before, and only the code that draws it has changed.
pub(crate) fn paint(
    ui: &egui::Ui, source: &str, width: f32, family: egui::FontFamily, origin: egui::Pos2,
    palette: &crate::theme::Palette,
) -> Vec<Drawn> {
    let blocks = map::blocks(source);
    let drawn = drawn(ui.ctx(), &blocks, width, family, origin);
    let painter = ui.painter().clone();
    for run in &drawn {
        let Some(galley) = run.galley.as_ref() else { continue };
        let colour = match run.run.style {
            map::Style::Code => palette.text,
            map::Style::Strike => palette.text3,
            _ => palette.text,
        };
        painter.galley(run.rect.min, galley.clone(), colour);
        if run.run.style == map::Style::Strike {
            let line = run.rect.center().y;
            painter.line_segment(
                [egui::pos2(run.rect.left(), line), egui::pos2(run.rect.right(), line)],
                (1.0, palette.text3),
            );
        }
    }
    drawn
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
