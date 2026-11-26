//!
//! A table is the one block the page cannot stack line by line: its cells share a row, so their
//! rectangles depend on each other. This computes those rectangles from the source alone, the same
//! way the rest of the flow does, so a click can name the cell it lands in.

/// Where every cell of a table sits, in the table's own coordinates.
pub(crate) struct Plan {
    /// One entry per block: the cell's rectangle when that block is a table cell.
    pub(crate) cells: Vec<Option<egui::Rect>>,
    /// How tall the whole table is, so the flow can move past it.
    pub(crate) height: f32,
}

const PAD: f32 = 8.0;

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
        let height = measure(ctx, block, family, size).1;
        grow(&mut widest, block.column + 1, |slot| slot.max(measure(ctx, block, family, size).0));
        grow(&mut tallest, block.row + 1, |slot| slot.max(height));
    }
    let mut cells = vec![None; blocks.len()];
    for (index, block) in blocks.iter().enumerate() {
        if !matches!(block.kind, super::map::Kind::TableCell) {
            continue;
        }
        let left = widest.iter().take(block.column).sum::<f32>() + block.column as f32 * PAD;
        let top = tallest.iter().take(block.row).sum::<f32>() + block.row as f32 * PAD;
        let width = widest.get(block.column).copied().unwrap_or(0.0).max(size);
        let height = tallest.get(block.row).copied().unwrap_or(size).max(size);
        cells[index] =
            Some(egui::Rect::from_min_size(egui::pos2(left, top), egui::vec2(width, height)));
    }
    let height = tallest.iter().sum::<f32>() + tallest.len().saturating_sub(1) as f32 * PAD;
    Plan { cells, height: height.max(size) }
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
        let table =
            area(drawn.iter().filter(|run| (start..end).contains(&run.block)).map(|run| run.rect));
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
                    .map(|run| run.rect),
            );
            if let Some(bounds) = bounds {
                if number == header {
                    furniture.push((
                        egui::Rect::from_min_max(
                            egui::pos2(table.left(), bounds.top()),
                            egui::pos2(table.right(), bounds.bottom()),
                        ),
                        palette.code_surface(),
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
