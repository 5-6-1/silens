//!
//! A table is the one block the page cannot stack line by line: its cells share a row, so their
//! rectangles depend on each other. This computes those rectangles from the source alone, the same
//! way the rest of the flow does, so a click can name the cell it lands in.

use std::ops::Range;

/// Where every cell of a table sits, in the table's own coordinates.
pub(crate) struct Plan {
    /// One entry per block: the room a cell keeps for its text, insets taken off.
    pub(crate) cells: Vec<Option<egui::Rect>>,
    /// One entry per block: the cell itself, insets included, which is what a band and a rule have
    /// to reach when a column is wider than the word in it.
    pub(crate) boxes: Vec<Option<egui::Rect>>,
    /// One entry per block: how tall the table that block is a cell of is.
    ///
    /// Per block rather than one number for the file, because a page may hold several tables and
    /// each one moves the flow past *itself*: one shared height made the second table's rows count
    /// towards the first, and everything under a table was pushed down by the tables below it.
    pub(crate) heights: Vec<f32>,
}

impl Plan {
    /// How tall the table `index` is a cell of. Zero for a block outside every table.
    pub(crate) fn height_of(&self, index: usize) -> f32 {
        self.heights.get(index).copied().unwrap_or(0.0)
    }
}

/// One table, measured on its own: which blocks are its cells, and the rows and columns it got.
struct Grid {
    /// The blocks that are this table's cells, in source order.
    cells: Range<usize>,
    /// The row number of this table's first row, which a cell's row is counted against.
    first: usize,
    widest: Vec<f32>,
    tallest: Vec<f32>,
}

/// The room a cell keeps on either side of its text.
///
/// Columns are as wide as their widest word, so without this the words of two columns touch and a
/// table reads as a run of words rather than as a table. It is a share of the body size, so a reader
/// who picks a larger font gets a larger cell with it.
pub(crate) fn pad(size: f32) -> f32 {
    size * 0.75
}

/// The room a cell keeps above and below its text, and the air a row carries besides its line.
const INSET: f32 = 3.0;

/// The air between two columns, on top of the room each of them keeps: two columns that touch
/// read as one long column, which is what a narrow cell next to a wide one looked like.
fn gap(size: f32) -> f32 {
    size * 0.625
}

/// The shortest a row may be: a line and a half of the page's text, the way the page drew rows.
///
/// `1.5 × size` here is leading, not a measurement: a rendered page spaces its lines by a
/// typographic ratio, and the rhythm test pins what that looks like. The plain viewer, which
/// draws one file row per line, measures the face instead — that is where a wrong height clips.
fn row_height(size: f32) -> f32 {
    size * 1.5 + 12.0
}

/// Lay a table out: columns share the width of their widest cell, rows share their tallest.
pub(crate) fn laid(
    ctx: &egui::Context, blocks: &[super::map::Block], family: &egui::FontFamily, size: f32,
) -> Plan {
    let tables = tables(ctx, blocks, family, size);
    let mut cells = vec![None; blocks.len()];
    let mut boxes = vec![None; blocks.len()];
    let mut heights = vec![0.0; blocks.len()];
    for table in &tables {
        let height = table.tallest.iter().sum::<f32>().max(size);
        for index in table.cells.clone() {
            heights[index] = height;
        }
        for index in table.cells.clone() {
            let block = &blocks[index];
            // This table's own row, not the file's: every table starts at row zero again.
            let row = block.row - table.first;
            let left = table.widest.iter().take(block.column).sum::<f32>()
                + block.column as f32 * (pad(size) * 2.0 + gap(size))
                + pad(size);
            // Rows sit one on the next: a row's box starts where the one above it ends, and its text
            // starts an inset below that, so the table's height is the sum of the rows and nothing else.
            let top = table.tallest.iter().take(row).sum::<f32>() + INSET;
            let width = table.widest.get(block.column).copied().unwrap_or(0.0).max(size);
            let height = (table.tallest.get(row).copied().unwrap_or(size) - INSET * 2.0).max(size);
            let content =
                egui::Rect::from_min_size(egui::pos2(left, top), egui::vec2(width, height));
            cells[index] = Some(content);
            boxes[index] = Some(content.expand2(egui::vec2(pad(size), INSET)));
        }
    }
    Plan { cells, boxes, heights }
}

/// Split the page into the tables it draws, one per run of touching cells, and measure each.
fn tables(
    ctx: &egui::Context, blocks: &[super::map::Block], family: &egui::FontFamily, size: f32,
) -> Vec<Grid> {
    let mut tables = Vec::new();
    let mut start = 0;
    while start < blocks.len() {
        if !matches!(blocks[start].kind, super::map::Kind::TableCell) {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < blocks.len() && matches!(blocks[end].kind, super::map::Kind::TableCell) {
            end += 1;
        }
        tables.push(grid(ctx, blocks, start..end, family, size));
        start = end;
    }
    tables
}

/// Measure one table: how wide each column has to be and how tall each of its rows.
fn grid(
    ctx: &egui::Context, blocks: &[super::map::Block], cells: Range<usize>,
    family: &egui::FontFamily, size: f32,
) -> Grid {
    let first = blocks[cells.start].row;
    let mut widest: Vec<f32> = Vec::new();
    let mut tallest: Vec<f32> = Vec::new();
    for block in &blocks[cells.clone()] {
        let (width, height) = measure(ctx, block, family, size);
        grow(&mut widest, block.column + 1, |slot| slot.max(width));
        grow(&mut tallest, block.row - first + 1, |slot| slot.max(height));
    }
    // A row is the text it holds or the floor, and a column is its widest word plus the air on
    // both sides of it: the box the band and the rules measure has to hold all of that.
    let floor = row_height(size);
    for height in &mut tallest {
        *height = height.max(floor);
    }
    Grid { cells, first, widest, tallest }
}

/// A table's tinted header and one rule per row, using the rectangles the drawing pass allocated.
pub(crate) fn chrome(
    blocks: &[super::map::Block], runs: &super::flow_runs::Runs<'_>,
    palette: &crate::theme::Palette,
) -> Vec<(egui::Rect, egui::Color32)> {
    let mut furniture = Vec::new();
    let mut start = 0;
    while start < blocks.len() {
        if !matches!(blocks[start].kind, super::map::Kind::TableCell) {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < blocks.len() && matches!(blocks[end].kind, super::map::Kind::TableCell) {
            end += 1;
        }
        // The furniture measures the cells, not the words in them: a band that stops at the last
        // glyph of a wide column leaves the table looking cut in half.
        let table = area((start..end).filter_map(|block| runs.cell(block)));
        let Some(table) = table else {
            start = end;
            continue;
        };
        let header = blocks[start].row;
        let mut row = start;
        while row < end {
            let number = blocks[row].row;
            // A row's cells are consecutive blocks, so its bounds are the blocks until the row
            // changes — no scan of the page for each of the table's rows.
            let mut last = row + 1;
            while last < end && blocks[last].row == number {
                last += 1;
            }
            let bounds = area((row..last).filter_map(|block| runs.cell(block)));
            if let Some(bounds) = bounds {
                if number == header {
                    furniture.push((
                        egui::Rect::from_min_max(
                            egui::pos2(table.left(), bounds.top()),
                            egui::pos2(table.right(), bounds.bottom()),
                        ),
                        palette.faint_surface(),
                    ));
                }
                let strength = if number == header { 0.35 } else { 0.22 };
                furniture.push((
                    egui::Rect::from_min_size(
                        egui::pos2(table.left(), bounds.bottom() - 1.0),
                        egui::vec2(table.width(), 1.0),
                    ),
                    palette.text.gamma_multiply(strength),
                ));
            }
            row = last;
        }
        start = end;
    }
    furniture
}

fn area(rects: impl Iterator<Item = egui::Rect>) -> Option<egui::Rect> {
    rects.reduce(|left, right| left.union(right))
}

/// Lay one cell's runs out in the room its plan gave it, and record where each one landed.
///
/// A cell's runs sit side by side inside it, and its row keeps the column it was planned for, so a
/// cell that overflows cannot push the next row's columns aside.
pub(crate) fn lay(
    ctx: &egui::Context, plan: &Plan, block: &super::map::Block, index: usize, offset: egui::Vec2,
    family: &egui::FontFamily, size: f32,
) -> Vec<super::flow::Drawn> {
    let mut placed = Vec::new();
    let Some(content) = plan.cells.get(index).and_then(|cell| *cell) else {
        return placed;
    };
    let content = content.translate(offset);
    let cell = plan.boxes.get(index).and_then(|cell| *cell).map(|cell| cell.translate(offset));
    let font = egui::FontId::new(size, family.clone());
    let mut laid = Vec::new();
    for run in &block.runs {
        let job = egui::text::LayoutJob::simple(
            run.text.clone(),
            font.clone(),
            egui::Color32::PLACEHOLDER,
            f32::INFINITY,
        );
        laid.push((run, ctx.fonts_mut(|fonts| fonts.layout_job(job))));
    }
    let total = laid.iter().map(|(_, galley)| galley.size().x).sum::<f32>();
    let mut at = place(content, total, block.align);
    for (run, galley) in laid {
        let room = egui::vec2(galley.size().x, galley.size().y.max(size));
        let placed_run = egui::Rect::from_min_size(at, room);
        at.x = placed_run.max.x;
        placed.push(super::flow::Drawn {
            run: run.clone(),
            rect: placed_run,
            block: index,
            galley: Some(galley),
            cell,
        });
    }
    placed
}

/// Where a cell's text starts: the column aligns it across, the row starts it at its top.
///
/// A markdown cell can ask for its own side, and the page is what a reader compares a table
/// against, so the alignment has to survive the trip through the flow. A row is not centred: its
/// floor is air below the line, the way the page drew a row of a table.
pub(crate) fn place(content: egui::Rect, width: f32, align: crate::configure::Align) -> egui::Pos2 {
    let x = match align {
        crate::configure::Align::Center => content.center().x - width / 2.0,
        crate::configure::Align::Right => content.right() - width,
        _ => content.left(),
    };
    egui::pos2(x, content.top())
}

/// The widest run of a cell and the tallest one, which is what the cell has to hold.
fn measure(
    ctx: &egui::Context, block: &super::map::Block, family: &egui::FontFamily, size: f32,
) -> (f32, f32) {
    let font = egui::FontId::new(size, family.clone());
    let mut width: f32 = 0.0;
    let mut height: f32 = size;
    for run in &block.runs {
        let job = egui::text::LayoutJob::simple(
            run.text.clone(),
            font.clone(),
            egui::Color32::PLACEHOLDER,
            f32::INFINITY,
        );
        let galley = ctx.fonts_mut(|fonts| fonts.layout_job(job));
        width = width.max(galley.size().x);
        height = height.max(galley.size().y);
    }
    (width, height)
}

/// Make room for `index + 1` entries, then let `slot` raise the value at that index.
fn grow(into: &mut Vec<f32>, len: usize, slot: impl FnOnce(f32) -> f32) {
    if into.len() < len {
        into.resize(len, 0.0);
    }
    if let Some(value) = into.get_mut(len - 1) {
        *value = slot(*value);
    }
}
