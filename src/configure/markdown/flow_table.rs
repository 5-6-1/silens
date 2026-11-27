//!
//! A table is the one block the page cannot stack line by line: its cells share a row, so their
//! rectangles depend on each other. This computes those rectangles from the source alone, the same
//! way the rest of the flow does, so a click can name the cell it lands in.

/// Where every cell of a table sits, in the table's own coordinates.
pub(crate) struct Plan {
    /// One entry per block: the room a cell keeps for its text, insets taken off.
    pub(crate) cells: Vec<Option<egui::Rect>>,
    /// One entry per block: the cell itself, insets included, which is what a band and a rule have
    /// to reach when a column is wider than the word in it.
    pub(crate) boxes: Vec<Option<egui::Rect>>,
    /// How tall the whole table is, so the flow can move past it.
    pub(crate) height: f32,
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
fn row_height(size: f32) -> f32 {
    size * 1.5 + 12.0
}

/// Lay a table out: columns share the width of their widest cell, rows share their tallest.
pub(crate) fn laid(
    ctx: &egui::Context, blocks: &[super::map::Block], family: &egui::FontFamily, size: f32,
) -> Plan {
    let mut widest: Vec<f32> = Vec::new();
    let mut tallest: Vec<f32> = Vec::new();
    for block in blocks {
        if !matches!(block.kind, super::map::Kind::TableCell) {
            continue;
        }
        let (width, height) = measure(ctx, block, family, size);
        grow(&mut widest, block.column + 1, |slot| slot.max(width));
        grow(&mut tallest, block.row + 1, |slot| slot.max(height));
    }
    // A row is the text it holds or the floor, and a column is its widest word plus the air on
    // both sides of it: the box the band and the rules measure has to hold all of that.
    for height in &mut tallest {
        *height = height.max(row_height(size));
    }
    let mut cells = vec![None; blocks.len()];
    let mut boxes = vec![None; blocks.len()];
    for (index, block) in blocks.iter().enumerate() {
        if !matches!(block.kind, super::map::Kind::TableCell) {
            continue;
        }
        let left = widest.iter().take(block.column).sum::<f32>()
            + block.column as f32 * (pad(size) * 2.0 + gap(size))
            + pad(size);
        // Rows sit one on the next: a row's box starts where the one above it ends, and its text
        // starts an inset below that, so the table's height is the sum of the rows and nothing else.
        let top = tallest.iter().take(block.row).sum::<f32>() + INSET;
        let width = widest.get(block.column).copied().unwrap_or(0.0).max(size);
        let height = (tallest.get(block.row).copied().unwrap_or(size) - INSET * 2.0).max(size);
        let content = egui::Rect::from_min_size(egui::pos2(left, top), egui::vec2(width, height));
        cells[index] = Some(content);
        boxes[index] = Some(content.expand2(egui::vec2(pad(size), INSET)));
    }
    let height = tallest.iter().sum::<f32>();
    Plan { cells, boxes, height: height.max(size) }
}

/// A table's tinted header and one rule per row, using the rectangles the drawing pass allocated.
pub(crate) fn chrome(
    blocks: &[super::map::Block], drawn: &[super::flow::Drawn], palette: &crate::theme::Palette,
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
        let table = area(
            drawn.iter().filter(|run| (start..end).contains(&run.block)).filter_map(|run| run.cell),
        );
        let Some(table) = table else {
            start = end;
            continue;
        };
        let header = blocks[start].row;
        let mut row = start;
        while row < end {
            let number = blocks[row].row;
            let bounds = area(
                drawn
                    .iter()
                    .filter(|run| {
                        (start..end).contains(&run.block)
                            && blocks.get(run.block).is_some_and(|block| block.row == number)
                    })
                    .filter_map(|run| run.cell),
            );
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
            row += 1;
            while row < end && blocks[row].row == number {
                row += 1;
            }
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
