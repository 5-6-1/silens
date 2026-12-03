//! How wide a table asks to be drawn, and the one line that says what is in it.
//!
//! Kept beside the renderer because both need the same numbers: the header height, the minimum
//! width of a column, and the font the cells are drawn in.

use egui::Ui;

use super::{CsvRender, MAX_ROWS, ROW_NUMBER_WIDTH, column_min_width};

/// Room a cell needs around its text, and the handle that resizes the column beside it.
const CELL_AIR: f32 = 26.0;
const HANDLE_AIR: f32 = 6.0;

/// How many rows a column's width is judged by. A long table would otherwise be laid out cell by
/// cell just to measure it, and the rows below the fold are not the ones the reader sees first.
const MEASURE_ROWS: usize = 120;

/// Room the table keeps for itself past the cells: the last column ends up this much narrower
/// than it asked for, and a value that ends exactly where the column does gets cut in half.
const SLACK: f32 = 14.0;

impl CsvRender {
    /// The width the table asks for, kept until the text or the chosen size changes: measuring
    /// every cell of a long table on every frame would cost more than drawing it.
    pub(super) fn wanted_width(
        &mut self, ui: &Ui, rows: &[Vec<String>], columns: usize, scale: f32, version: u64,
    ) -> f32 {
        let key = (version, scale.to_bits());
        if let Some((seen, width)) = self.measured
            && seen == key
        {
            return width;
        }
        // The row-number column is part of the table the reader sees, so it is part of the width
        // the table asks for; leaving it out squeezed the last column past the clip edge.
        let width = measure(ui, rows, columns, scale) + ROW_NUMBER_WIDTH + SLACK;
        self.measured = Some((key, width));
        width
    }
}

/// Each column as wide as its widest cell, plus the room a cell needs around its text and the
/// handle that resizes it.
fn measure(ui: &Ui, rows: &[Vec<String>], columns: usize, scale: f32) -> f32 {
    let font = egui::FontId::proportional(13.0 * scale);
    let mut total = 0.0;
    for column in 0..columns.max(1) {
        let mut widest = column_min_width(column);
        for row in rows.iter().take(MEASURE_ROWS) {
            let Some(cell) = row.get(column) else {
                continue;
            };
            let width = ui
                .painter()
                .layout_no_wrap(cell.clone(), font.clone(), egui::Color32::WHITE)
                .size()
                .x;
            widest = widest.max(width + CELL_AIR);
        }
        // egui_extras surrounds each cell with `item_spacing` and adds the resize handle beside
        // it; a width that leaves them out comes up short and the last column is clipped.
        total += widest + HANDLE_AIR + ui.spacing().item_spacing.x;
    }
    total
}

/// What the reader is looking at: how much of the file is on screen, and what the pointer last
/// touched. One line, because the table is the content and the line is the caption.
pub(super) fn summary(
    total: usize, columns: usize, truncated: bool, typing: bool, selected: Option<(usize, usize)>,
) -> String {
    let mut summary = if truncated {
        format!("{total} 行 × {columns} 列（只显示前 {MAX_ROWS} 行）")
    } else {
        format!("{total} 行 × {columns} 列")
    };
    if typing {
        summary.push_str("　·　正在改这一格，Enter 确认，Esc 取消");
    } else if let Some((row, column)) = selected {
        summary.push_str(&format!("　·　第 {row} 行第 {} 列，Ctrl+C 复制", column + 1));
    }
    summary
}
