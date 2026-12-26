//! How wide a table asks to be drawn, and the one line that says what is in it.
//!
//! Kept beside the renderer because both need the same numbers: the header height, the minimum
//! width of a column, and the font the cells are drawn in.

use crate::i18n::{self, Val};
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

/// The natural widths of the data columns and the whole block's width, cached together.
#[derive(Clone, Debug)]
pub(super) struct Measured {
    /// One entry per data column: its widest cell plus the room around it.
    pub(super) widths: Vec<f32>,
    /// What the whole block asks for: every column, the row numbers and the slack.
    pub(super) wanted: f32,
}

impl CsvRender {
    /// The widths the table asks for, kept until the text or the chosen size changes: measuring
    /// every cell of a long table on every frame would cost more than drawing it.
    pub(super) fn measured(
        &mut self, ui: &Ui, rows: &[Vec<String>], columns: usize, scale: f32, version: u64,
    ) -> Measured {
        let key = (version, scale.to_bits());
        if let Some((seen, measured)) = &self.measured
            && *seen == key
        {
            return measured.clone();
        }
        // The row-number column is part of the table the reader sees, so it is part of the width
        // the table asks for; leaving it out squeezed the last column past the clip edge.
        let widths = measure(ui, rows, columns, scale);
        let wanted = widths.iter().sum::<f32>() + ROW_NUMBER_WIDTH + SLACK;
        let measured = Measured { widths, wanted };
        self.measured = Some((key, measured.clone()));
        measured
    }
}

/// Each column as wide as its widest cell, plus the room a cell needs around its text and the
/// handle that resizes it. The header is measured with its sort marker, so the marker has room
/// when the reader sorts a column.
fn measure(ui: &Ui, rows: &[Vec<String>], columns: usize, scale: f32) -> Vec<f32> {
    let font = egui::FontId::proportional(13.0 * scale);
    let mut widths = Vec::with_capacity(columns.max(1));
    for column in 0..columns.max(1) {
        let mut widest = column_min_width(column);
        for (line, row) in rows.iter().take(MEASURE_ROWS).enumerate() {
            let Some(cell) = row.get(column) else {
                continue;
            };
            let text = if line == 0 { format!("{cell} ▲") } else { cell.clone() };
            let width =
                ui.painter().layout_no_wrap(text, font.clone(), egui::Color32::WHITE).size().x;
            widest = widest.max(width + CELL_AIR);
        }
        // egui_extras surrounds each cell with `item_spacing` and adds the resize handle beside
        // it; a width that leaves them out comes up short and the last column is clipped.
        widths.push(widest + HANDLE_AIR + ui.spacing().item_spacing.x);
    }
    widths
}

/// The inner widths the table gives its data columns for a block of `target` points.
///
/// When the natural widths fit, they are kept and the last column takes the slack. When they do
/// not, every column gives up the same share of the room above its minimum, so wide columns give
/// way first and narrow columns keep their text. Only a window too narrow for every minimum at
/// once scales below them. The sum never exceeds the space left after the row numbers and the
/// separators, which is what keeps one column's text from painting over its neighbour.
pub(super) fn fit_widths(natural: &[f32], target: f32) -> Vec<f32> {
    let count = natural.len();
    if count == 0 {
        return Vec::new();
    }
    let budget = (target - ROW_NUMBER_WIDTH - count as f32).max(0.0);
    let natural_total: f32 = natural.iter().sum();
    if natural_total <= budget {
        let mut widths = natural.to_vec();
        widths[count - 1] += budget - natural_total;
        return widths;
    }
    let minimums: Vec<f32> = (0..count).map(column_min_width).collect();
    let minimum_total: f32 = minimums.iter().sum();
    if budget >= minimum_total {
        let slack_total = natural_total - minimum_total;
        let give = natural_total - budget;
        return natural
            .iter()
            .zip(&minimums)
            .map(|(width, minimum)| width - give * (width - minimum) / slack_total)
            .collect();
    }
    if budget <= 0.0 {
        return vec![1.0; count];
    }
    minimums.iter().map(|minimum| (minimum * budget / minimum_total).max(1.0)).collect()
}

/// What the reader is looking at: how much of the file is on screen, and what the pointer last
/// touched. One line, because the table is the content and the line is the caption.
pub(super) fn summary(
    total: usize, columns: usize, truncated: bool, typing: bool, selected: Option<(usize, usize)>,
) -> String {
    let mut summary = if truncated {
        i18n::tf(
            "csv-shape-truncated",
            &[
                ("rows", Val::Num(total as f64)),
                ("columns", Val::Num(columns as f64)),
                ("max", Val::Num(MAX_ROWS as f64)),
            ],
        )
    } else {
        i18n::tf(
            "csv-shape",
            &[("rows", Val::Num(total as f64)), ("columns", Val::Num(columns as f64))],
        )
    };
    if typing {
        summary.push_str(&i18n::t("csv-editing-cell"));
    } else if let Some((row, column)) = selected {
        summary.push_str(&i18n::tf(
            "csv-cell-at",
            &[("row", Val::Num(row as f64)), ("column", Val::Num((column + 1) as f64))],
        ));
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::fit_widths;
    use crate::configure::csv::ROW_NUMBER_WIDTH;

    /// The widths a block of `target` points leaves for the data columns in total.
    fn budget(target: f32, count: usize) -> f32 {
        target - ROW_NUMBER_WIDTH - count as f32
    }

    #[test]
    fn columns_that_fit_keep_their_natural_widths_and_the_last_takes_the_slack() {
        let widths = fit_widths(&[200.0, 120.0, 80.0], 36.0 + 3.0 + 421.0);
        assert_eq!(widths, vec![200.0, 120.0, 101.0]);
        assert!((widths.iter().sum::<f32>() - 421.0).abs() < 0.01);
    }

    #[test]
    fn wide_columns_give_up_more_room_but_never_go_below_their_minimum() {
        let natural = [160.0, 200.0, 100.0];
        let target = 36.0 + 3.0 + 380.0;
        let widths = fit_widths(&natural, target);
        assert!((widths.iter().sum::<f32>() - 380.0).abs() < 0.01);
        assert!(widths[0] >= 72.0 && widths[1] >= 64.0 && widths[2] >= 64.0);
        assert!(widths[1] > widths[0] && widths[0] > widths[2], "{widths:?}");
        assert!(widths[0] < natural[0] && widths[1] < natural[1] && widths[2] < natural[2]);
        assert!(budget(target, 3) - widths.iter().sum::<f32>() < 0.01);
    }

    #[test]
    fn a_window_narrower_than_every_minimum_still_fits_the_table_in_its_block() {
        let natural = [160.0, 200.0, 100.0, 150.0];
        let target = 100.0;
        let widths = fit_widths(&natural, target);
        assert_eq!(widths.len(), 4);
        assert!(widths.iter().all(|width| *width >= 1.0));
        assert!((widths.iter().sum::<f32>() - budget(target, 4)).abs() < 0.01, "{widths:?}");
        assert!(widths[0] > widths[2], "the wider minimum keeps its share: {widths:?}");
    }

    #[test]
    fn no_columns_has_no_widths() {
        assert!(fit_widths(&[], 500.0).is_empty());
    }
}
