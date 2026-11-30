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
    /// Which block of the source this run belongs to.
    pub(crate) block: usize,
    /// The laid-out text, when this rectangle came from a real layout, so a point can be turned
    /// back into the character it sits over.
    pub(crate) galley: Option<std::sync::Arc<egui::Galley>>,
    /// The cell a table run sits in, insets included, when the run is a cell's text.
    ///
    /// A cell's text is inset from the cell's own edge, so the rectangle of the text cannot say
    /// where the table starts: the band and the rules have to reach the cell, not the glyph.
    pub(crate) cell: Option<egui::Rect>,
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

/// Where the page is drawn, what it is drawn from, and in what face.
///
/// The layout needs all of these at nearly every clause, so they travel as one value instead of
/// as five arguments that only ever appear together.
pub(crate) struct Sheet<'a> {
    /// The bytes the blocks are ranges of: a picture carries its own Markdown construct from here.
    pub(crate) source: &'a str,
    /// The column the page is laid out in.
    pub(crate) width: f32,
    /// The face the body is drawn in; a heading takes a size of its own.
    pub(crate) family: egui::FontFamily,
    /// The size the body is drawn in; every other size is a multiple of it.
    pub(crate) body: f32,
    /// Where the page starts on screen.
    pub(crate) origin: egui::Pos2,
    pub(crate) palette: &'a crate::theme::Palette,
    /// The document's folder, which a relative picture resolves against.
    pub(crate) directory: Option<&'a std::path::Path>,
}

/// How a block's text is laid out: the font it is drawn in and the gap above it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    pub(crate) size: f32,
    pub(crate) gap: f32,
}

impl Shape {
    /// The shape a block is drawn in, by kind: a heading grows with its level.
    ///
    /// Everything is a multiple of `body`, the size the configuration asks for, so a reader who
    /// picks 13 sees the page the approved one showed and a reader who picks 20 sees it larger.
    /// The heading steps are the ones the page always used, measured off Zed's preview and Quick
    /// Look: a title 1.75 times the body, then 1.40, 1.20, and headings below that only slightly
    /// larger than the text they introduce.
    pub(crate) fn of(block: &map::Block, body: f32) -> Self {
        match block.kind {
            map::Kind::Heading(level) => {
                let step = match level {
                    1 => 1.75,
                    2 => 1.40,
                    3 => 1.20,
                    4 => 1.00,
                    5 => 0.875,
                    _ => 0.85,
                };
                let size = body * step;
                // The air the approved page showed: a section heading keeps half as much again on
                // both sides of itself, while the document's own title stays close to the
                // paragraph underneath it.
                let gap = if level == 1 { body * 1.85 } else { size * 1.45 };
                Self { size, gap }
            }
            map::Kind::Code => Self { size: body, gap: body * 0.92 },
            map::Kind::Item => Self { size: body, gap: body * 0.23 },
            _ => Self { size: body, gap: body * 0.92 },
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
    origin: egui::Pos2, body: f32,
) -> Vec<Drawn> {
    let mut placed = Vec::new();
    let mut y = origin.y;
    // A table's cells share their rows, so they are placed from one plan rather than stacked.
    let table = super::flow_table::laid(ctx, blocks, &family, body);
    let mut table_base: Option<f32> = None;
    for (index, block) in blocks.iter().enumerate() {
        if matches!(block.kind, map::Kind::TableCell) {
            let base = *table_base.get_or_insert(y + Shape::of(block, body).gap);
            let offset = egui::vec2(origin.x, base);
            placed.extend(super::flow_table::lay(ctx, &table, block, index, offset, &family, body));
            y = base + table.height;
            continue;
        }
        if table_base.take().is_some() {
            // A table ends with a rule; the block under it keeps the air every block keeps from
            // its neighbour, or that rule reads as an underline of the list below.
            y += body * 0.9;
        }
        let shape = Shape::of(block, body);
        // The gap about a block is added on both sides, so a heading is separated from the
        // paragraph above it as well as the one below.
        y += shape.gap;
        let top = y;
        let font = egui::FontId::new(shape.size, family.clone());
        // A list item leaves room for the marker drawn in that gap, so a click on the text lands
        // on the text and a click on the bullet does not.
        let indent = gutter(block, shape.size);
        let list_indent = block.list.as_ref().map_or(0.0, |list| list.indent as f32 * 8.0);
        let mut x = origin.x + list_indent + indent;
        if let Some(text) = marker(block) {
            // The marker sits in the gap left for it and claims no bytes: a click on the bullet
            // belongs to the item's first byte, which is where the text starts.
            let job = egui::text::LayoutJob::simple(
                text.to_owned(),
                font.clone(),
                egui::Color32::PLACEHOLDER,
                f32::INFINITY,
            );
            let galley = ctx.fonts_mut(|fonts| fonts.layout_job(job));
            // Every marker starts at the same x in its gutter — the bullet, the number and the task
            // box line up, and the marker's box starts where the gutter does so a click finds it.
            let boxed = egui::Rect::from_min_size(
                egui::pos2(origin.x + list_indent, y),
                egui::vec2(shape.size, shape.size.max(galley.size().y)),
            );
            let run = map::Run {
                text: text.to_owned(),
                source: block.source.start..block.source.start,
                style: map::Style::Plain,
                url: None,
                picture: None,
            };
            placed.push(Drawn { run, rect: boxed, block: index, galley: Some(galley), cell: None });
        }
        if block.runs.is_empty() {
            // A rule carries no text, but it still occupies a line: a zero-height run places it.
            let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, 0.0));
            let run = map::Run {
                text: String::new(),
                source: block.source.clone(),
                style: map::Style::Plain,
                url: None,
                picture: None,
            };
            placed.push(Drawn { run, rect, block: index, galley: None, cell: None });
        }
        for run in &block.runs {
            // A line break ends the line the source ended: the estimator measures the same break
            // the drawing pass takes, so a page's height does not depend on which one ran.
            if super::breaks::place(&mut placed, run, egui::pos2(x, y), shape.size, index) {
                // The next line starts below the tallest glyph of the one just closed, not a
                // nominal line below its top: a CJK run is taller than the body size.
                y = super::breaks::below(&placed, index, y + shape.size);
                x = origin.x + indent;
                continue;
            }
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
                x = origin.x + indent;
            }
            let rect = egui::Rect::from_min_size(egui::pos2(x, y), size);
            placed.push(Drawn {
                run: run.clone(),
                rect,
                block: index,
                galley: Some(galley),
                cell: None,
            });
            x += size.x;
        }
        let bottom = placed
            .iter()
            .filter(|run| run.block == index)
            .map(|run| run.rect.bottom())
            .fold(top + shape.size, f32::max);
        y = bottom + shape.gap * 0.6;
    }
    placed
}

/// The room a list item leaves before its text. One width for every marker, so the first
/// character of `1.` and of `•` sit in the same column.
pub(crate) fn gutter(block: &map::Block, size: f32) -> f32 {
    match marker(block) {
        Some(_) => (size * 1.9).max(15.0),
        None => 0.0,
    }
}

pub(crate) fn marker(block: &map::Block) -> Option<&str> {
    // A task item says what it is with its box, not with the bullet the parser also reports: the
    // box is what the page draws and what a click has to find.
    if let Some(checked) = block.task {
        return Some(if checked { "☑ " } else { "☐ " });
    }
    match &block.list {
        Some(list) => Some(list.marker.as_str()),
        // A task item separated from its neighbour by a blank line opens a list of its own, and
        // the parser reports no list around it while still reporting the box: it is still a task,
        // so it still gets the box it says it has.
        None => block.task.map(|checked| if checked { "☑ " } else { "☐ " }),
    }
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
/// Paint what stands behind the text of every block, so widgets can be drawn on top of it.
///
/// The page draws its text as real labels, which egui paints in the order they are added; the
/// fence surface, the quote bar and the rule therefore have to be laid down first.
pub(crate) fn furnish(
    ui: &egui::Ui, blocks: &[map::Block], drawn: &[Drawn], palette: &crate::theme::Palette,
) {
    let painter = ui.painter().clone();
    for (rect, colour) in chrome(blocks, drawn, palette) {
        painter.rect_filled(rect, 3.0, colour);
    }
}

/// The page painted straight onto a painter, for tests that only need the rectangles.
#[cfg(test)]
pub(crate) fn paint(
    ui: &egui::Ui, source: &str, width: f32, family: egui::FontFamily, origin: egui::Pos2,
    palette: &crate::theme::Palette, body: f32,
) -> Vec<Drawn> {
    let blocks = map::blocks(source);
    let drawn = drawn(ui.ctx(), &blocks, width, family, origin, body);
    let painter = ui.painter().clone();
    for (rect, colour) in chrome(&blocks, &drawn, palette) {
        painter.rect_filled(rect, 3.0, colour);
    }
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

/// The block furniture the page draws behind its text: a fence's paper, a quote's bar, a rule.
///
/// It is computed from the source and the laid-out runs, never from the screen, so the same call
/// answers "what does this block look like" in a test as in a pass.
pub(crate) fn chrome(
    blocks: &[map::Block], drawn: &[Drawn], palette: &crate::theme::Palette,
) -> Vec<(egui::Rect, egui::Color32)> {
    let mut furniture = super::flow_table::chrome(blocks, drawn, palette);
    for (index, block) in blocks.iter().enumerate() {
        let rects: Vec<egui::Rect> =
            drawn.iter().filter(|run| run.block == index).map(|run| run.rect).collect();
        let Some(first) = rects.first() else { continue };
        let mut area = *first;
        for rect in &rects {
            area = area.union(*rect);
        }
        match block.kind {
            map::Kind::Code => {
                let anchor = drawn.iter().find(|run| run.block == index && run.galley.is_none());
                furniture.extend(super::flow_code::chrome(anchor, area, palette));
            }
            map::Kind::Quote => {
                let anchor = drawn.iter().find(|run| run.block == index && run.galley.is_none());
                furniture.extend(super::flow_quote::chrome(anchor, area, palette));
            }
            map::Kind::Rule => furniture.push((
                egui::Rect::from_min_size(
                    egui::pos2(area.left(), area.center().y),
                    egui::vec2(area.width(), 1.0),
                ),
                palette.border,
            )),
            _ => {}
        }
    }
    furniture
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
