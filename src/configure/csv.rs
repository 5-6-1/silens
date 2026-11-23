//! CSV / TSV renderer: delimiter-separated text as a striped, scrollable table.
//!
//! Zero dependencies: the delimiter comes from the suffix (`,` for csv, tab for
//! tsv/tab) and the parser handles quoted fields (`""` escaping) and CRLF.

use egui::{RichText, Ui};

use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document, Ty};

/// Keep the table responsive: a Grid lays out every cell it is given.
const MAX_ROWS: usize = 5_000;

pub struct CsvRender {
    /// (column, ascending) chosen by clicking a header.
    sort: Option<(usize, bool)>,
    /// The cell under the pointer's last click, in *display* order so a copy matches
    /// what the reader sees.
    selected: Option<(usize, usize)>,
    /// The parse is the expensive part of a frame: keep it until the text changes.
    parsed: Option<(u64, Vec<Vec<String>>)>,
}

/// Height of the header row: a fixed number, so the first data row sits where it always did.
pub(crate) const HEADER_HEIGHT: f32 = 24.0;

/// Minimum width of a column. The first column is a label and gets more room than the rest.
pub(crate) fn column_min_width(index: usize) -> f32 {
    if index == 0 { 72.0 } else { 64.0 }
}

impl Render for CsvRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let scale = view.params.get("size").copied().unwrap_or(13.0) / 13.0;
        let delimiter = match view.doc.ty() {
            Ty::Suffix(suffix) if matches!(suffix.as_str(), "tsv" | "tab" | "psv") => b'\t',
            _ => b',',
        };
        let Data::Text(text) = view.doc.data() else {
            ui.label("not a text document");
            return;
        };

        let version = fingerprint(&text.text);
        let cached = self.parsed.as_ref().is_some_and(|(seen, _)| *seen == version);
        if !cached {
            self.parsed = Some((version, parse(&text.text, delimiter)));
            // Row order changed underneath the selection, so drop it.
            self.selected = None;
        }
        let mut rows = self.parsed.as_ref().map(|(_, rows)| rows.clone()).unwrap_or_default();
        if let Some((column, ascending)) = self.sort
            && rows.len() > 1
        {
            let sort_key = |row: &Vec<String>| row.get(column).cloned().unwrap_or_default();
            let body = &mut rows[1..];
            body.sort_by(|a, b| {
                let (left, right) = (sort_key(a), sort_key(b));
                let order = match (left.trim().parse::<f64>(), right.trim().parse::<f64>()) {
                    // Numbers sort numerically, so 10 > 9 rather than "10" < "9".
                    (Ok(left), Ok(right)) => {
                        left.partial_cmp(&right).unwrap_or(std::cmp::Ordering::Equal)
                    }
                    _ => left.to_lowercase().cmp(&right.to_lowercase()),
                };
                if ascending { order } else { order.reverse() }
            });
        }
        let total = rows.len();
        let truncated = total > MAX_ROWS;
        rows.truncate(MAX_ROWS);
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);

        let mut sort_click: Option<(usize, bool)> = None;
        let mut pick: Option<(usize, usize, String)> = None;
        let mut area = egui::ScrollArea::vertical().id_salt("csv-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            let mut summary = if truncated {
                format!("{total} 行 × {columns} 列（只显示前 {MAX_ROWS} 行）")
            } else {
                format!("{total} 行 × {columns} 列")
            };
            if let Some((row, column)) = self.selected {
                summary.push_str(&format!("　·　第 {row} 行第 {} 列，Ctrl+C 复制", column + 1));
            }
            ui.label(RichText::new(summary).size(11.5).color(view.palette.text2));
            ui.add_space(4.0);

            // egui_extras' table virtualises rows, keeps the header on top and
            // lets the reader resize columns: no hand-rolled grid needed.
            let mut table = egui_extras::TableBuilder::new(ui)
                .striped(true)
                .resizable(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(egui_extras::Column::auto().at_least(column_min_width(0)));
            for _ in 1..columns.max(1) {
                table = table.column(egui_extras::Column::auto().at_least(column_min_width(1)));
            }

            table
                .header(HEADER_HEIGHT, |mut header| {
                    for column in 0..columns {
                        header.col(|ui| {
                            let cell = rows
                                .first()
                                .and_then(|row| row.get(column))
                                .map(String::as_str)
                                .unwrap_or("");
                            let marker = match self.sort {
                                Some((sorted, ascending)) if sorted == column => {
                                    if ascending {
                                        " ▲"
                                    } else {
                                        " ▼"
                                    }
                                }
                                _ => "",
                            };
                            let clicked = ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("{cell}{marker}"))
                                            .size(13.0 * scale)
                                            .strong()
                                            .color(view.palette.text),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text("点击按此列排序")
                                .clicked();
                            if clicked {
                                sort_click = Some(match self.sort {
                                    Some((sorted, ascending)) if sorted == column => {
                                        (column, !ascending)
                                    }
                                    _ => (column, true),
                                });
                            }
                        });
                    }
                })
                .body(|body| {
                    let data = rows.len().saturating_sub(1);
                    body.rows(22.0, data, |mut row| {
                        let index = row.index() + 1;
                        for column in 0..columns {
                            let cell = rows
                                .get(index)
                                .and_then(|line| line.get(column))
                                .map(String::as_str)
                                .unwrap_or("");
                            row.col(|ui| {
                                let chosen = self.selected == Some((index, column));
                                let label = ui.selectable_label(
                                    chosen,
                                    RichText::new(cell).size(13.0 * scale).color(view.palette.text),
                                );
                                if label.clicked() {
                                    pick = Some((index, column, cell.to_owned()));
                                }
                            });
                        }
                    });
                });
        });

        if let Some(sort) = sort_click {
            self.sort = Some(sort);
            // The rows move, so the old row index would point at another record.
            self.selected = None;
        }
        let mut copied = None;
        if let Some((row, column, cell)) = pick {
            self.selected = Some((row, column));
            copied = Some(cell);
        }
        // Ctrl+C copies the selected cell: a table cell is a value, and the only useful
        // thing to do with one is to take it away.
        if self.selected.is_some()
            && ui.input(|input| input.modifiers.command && input.key_pressed(egui::Key::C))
            && let Some((row, column)) = self.selected
        {
            let cell = rows.get(row).and_then(|line| line.get(column)).cloned().unwrap_or_default();
            copied = Some(cell);
        }
        if let Some(cell) = copied {
            ui.ctx().copy_text(cell);
        }
        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// A cheap version stamp for the parsed text.
///
/// FNV-1a over the bytes: one pass, no allocation, and any edit moves it — so the parse
/// cache cannot serve a stale table.
fn fingerprint(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Parse with the `csv` crate: it handles quotes, escaped quotes, embedded
/// newlines and CRLF, which is exactly the part that is easy to get wrong.
fn parse(input: &str, delimiter: u8) -> Vec<Vec<String>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter)
        .from_reader(input.as_bytes());
    reader
        .records()
        .filter_map(Result::ok)
        .map(|record| record.iter().map(str::to_owned).collect())
        .collect()
}

/// Claims the delimiter-separated suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct CsvConfigure;

impl Identity for CsvConfigure {
    fn name(&self) -> &'static str {
        "表格"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["csv", "tsv", "tab", "psv"]
    }
}

// One trait implementation per configuration: everything else is the default, so this
// configuration renders and does not edit.
impl crate::configure::Configure for CsvConfigure {}
impl RenderConfigure for CsvConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(CsvRender { sort: None, selected: None, parsed: None }))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_column_is_wider_and_the_header_keeps_its_height() {
        assert!(column_min_width(0) > column_min_width(1), "a label column needs more room");
        assert!((column_min_width(1) - column_min_width(9)).abs() < 1e-6);
        assert!((HEADER_HEIGHT - 24.0).abs() < 1e-6);
    }

    #[test]
    fn the_fingerprint_moves_when_the_text_does() {
        // The cache is keyed on this: a stale key would show the previous file's table.
        assert_eq!(fingerprint("a,b\n1,2"), fingerprint("a,b\n1,2"));
        assert_ne!(fingerprint("a,b\n1,2"), fingerprint("a,b\n1,3"));
        assert_ne!(fingerprint("ab"), fingerprint("ba"), "order must matter");
    }

    #[test]
    fn a_quoted_field_keeps_its_delimiter() {
        let rows = parse("name,note\n\"a,b\",\"say \"\"hi\"\"\"", b',');
        assert_eq!(rows[1], vec!["a,b", "say \"hi\""]);
    }

    #[test]
    fn a_ragged_row_is_kept_longer_than_it_is_wide() {
        let rows = parse("a,b,c\n1\n", b',');
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1], vec!["1"]);
    }
}
