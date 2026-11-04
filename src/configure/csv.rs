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

        let mut rows = parse(&text.text, delimiter);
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
        let mut area = egui::ScrollArea::vertical().id_salt("csv-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            ui.label(
                RichText::new(if truncated {
                    format!("{total} 行 × {columns} 列（只显示前 {MAX_ROWS} 行）")
                } else {
                    format!("{total} 行 × {columns} 列")
                })
                .size(11.5)
                .color(view.palette.text2),
            );
            ui.add_space(4.0);

            // egui_extras' table virtualises rows, keeps the header on top and
            // lets the reader resize columns: no hand-rolled grid needed.
            let mut table = egui_extras::TableBuilder::new(ui)
                .striped(true)
                .resizable(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(egui_extras::Column::auto().at_least(72.0));
            for _ in 1..columns.max(1) {
                table = table.column(egui_extras::Column::auto().at_least(64.0));
            }

            table
                .header(24.0, |mut header| {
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
                                ui.label(
                                    RichText::new(cell).size(13.0 * scale).color(view.palette.text),
                                );
                            });
                        }
                    });
                });
        });

        if let Some(sort) = sort_click {
            self.sort = Some(sort);
        }
        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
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

impl RenderConfigure for CsvConfigure {
    fn editable(&self) -> bool {
        false
    }

    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(CsvRender { sort: None }))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "size", label: "表格字号", min: 10.0, max: 22.0, default: 13.0 }]
    }
}
