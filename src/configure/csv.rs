//! CSV / TSV renderer: delimiter-separated text as a striped, scrollable table.
//!
//! Zero dependencies: the delimiter comes from the suffix (`,` for csv, tab for
//! tsv/tab) and the parser handles quoted fields (`""` escaping) and CRLF.

use egui::{RichText, Ui};

use super::{Identity, Parameter, Render, RenderConfigure, View};
use crate::configure::Command;
use just_open::types::document::{Data, Document, Ty};
use measure::summary;
use parse::{fingerprint, parse};

mod measure;
mod parse;

/// Keep the table responsive: a Grid lays out every cell it is given.
const MAX_ROWS: usize = 5_000;

pub struct CsvRender {
    /// (column, ascending) chosen by clicking a header.
    sort: Option<(usize, bool)>,
    /// The cell under the pointer's last click, in *display* order so a copy matches
    /// what the reader sees.
    selected: Option<(usize, usize)>,
    /// The cell opened for typing, in display order, with the text being typed.
    editing: Option<(usize, usize, String)>,
    /// The width the cells ask for, kept until the text (or the chosen size) changes: measuring
    /// every cell of a long table on every frame would cost more than drawing it.
    measured: Option<((u64, u32), f32)>,
    /// Give the cell editor the keyboard on the frame after it opens.
    focus: bool,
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
        // The buffer is the truth when there is one: cells are written back into it, and a
        // table drawn from the file on disk would hide the reader's own edit.
        let text = match view.source {
            Some(source) => source.to_owned(),
            None => match view.doc.data() {
                Data::Text(text) => text.text.clone(),
                _ => {
                    ui.label("not a text document");
                    return;
                }
            },
        };
        let editable = view.editable;

        let version = fingerprint(&text);
        let cached = self.parsed.as_ref().is_some_and(|(seen, _)| *seen == version);
        if !cached {
            self.parsed = Some((version, parse(&text, delimiter)));
            // Row order changed underneath the selection, so drop it.
            self.selected = None;
            self.editing = None;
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
        let mut open_edit: Option<(usize, usize, String)> = None;
        let mut commit: Option<(usize, usize)> = None;
        let mut cancel_edit = false;
        let mut area = egui::ScrollArea::vertical().id_salt("csv-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            // egui_extras' table virtualises rows, keeps the header on top and
            // lets the reader resize columns: no hand-rolled grid needed.
            // A table is a block, not a page: it hangs in the middle of the window at the width
            // its own cells ask for, instead of stretching across a wide screen and starting in
            // its top-left corner.
            let wanted = self.wanted_width(ui, &rows, columns, scale, version);
            super::centred::column(ui, wanted, 12.0, |ui| {
                // The caption sits in the same column as the table, so it starts where the table
                // does instead of hanging on the window's left edge.
                let typing = self.editing.is_some();
                let caption = summary(total, columns, truncated, typing, self.selected);
                ui.label(RichText::new(caption).size(11.5).color(view.palette.text2));
                ui.add_space(4.0);
                let last = columns.max(1) - 1;
                let first = if last == 0 {
                    egui_extras::Column::remainder().at_least(column_min_width(0))
                } else {
                    egui_extras::Column::auto().at_least(column_min_width(0))
                };
                let mut table = egui_extras::TableBuilder::new(ui)
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(first);
                for index in 1..=last {
                    // The last column takes what is left of the centred column, so the table
                    // fills it edge to edge and the margins on its two sides are equal.
                    let column = if index == last {
                        egui_extras::Column::remainder().at_least(column_min_width(1))
                    } else {
                        egui_extras::Column::auto().at_least(column_min_width(1))
                    };
                    table = table.column(column);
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
                                    if self.editing.as_ref().is_some_and(
                                        |(at_row, at_column, _)| {
                                            *at_row == index && *at_column == column
                                        },
                                    ) {
                                        let Some((_, _, draft)) = self.editing.as_mut() else {
                                            return;
                                        };
                                        let response = ui.add_sized(
                                            [ui.available_width(), 20.0],
                                            egui::TextEdit::singleline(draft)
                                                .desired_width(f32::INFINITY)
                                                .font(egui::TextStyle::Body),
                                        );
                                        if std::mem::take(&mut self.focus) {
                                            response.request_focus();
                                        }
                                        let entered = response.lost_focus()
                                            && ui
                                                .input(|input| input.key_pressed(egui::Key::Enter));
                                        if entered {
                                            commit = Some((index, column));
                                        } else if ui
                                            .input(|input| input.key_pressed(egui::Key::Escape))
                                        {
                                            cancel_edit = true;
                                        }
                                        return;
                                    }
                                    let chosen = self.selected == Some((index, column));
                                    let label = ui.selectable_label(
                                        chosen,
                                        RichText::new(cell)
                                            .size(13.0 * scale)
                                            .color(view.palette.text),
                                    );
                                    // A table cell is edited where it is drawn: double-click opens it
                                    // as text, and the commit travels back to the bytes it came from.
                                    // Sorting moves rows, so a sorted table stays read-only.
                                    if label.double_clicked() && editable && self.sort.is_none() {
                                        pick = Some((index, column, cell.to_owned()));
                                        open_edit = Some((index, column, cell.to_owned()));
                                    } else if label.clicked() {
                                        pick = Some((index, column, cell.to_owned()));
                                    }
                                });
                            }
                        });
                    });
            });
        });

        if let Some(sort) = sort_click {
            self.sort = Some(sort);
            // The rows move, so the old row index would point at another record.
            self.selected = None;
        }
        if let Some((row, column, cell)) = open_edit {
            self.editing = Some((row, column, cell));
            self.focus = true;
        }
        if cancel_edit {
            self.editing = None;
        }
        if let Some((row, column)) = commit
            && let Some((_, _, value)) = self.editing.take()
            && let Some(span) = super::csv_cells::field_span(&text, row, column, delimiter)
        {
            let written = super::csv_cells::encode_field(&value, delimiter);
            if text.get(span.clone()) != Some(written.as_str()) {
                view.commands.push(Command::Edit { span, text: written });
                view.edited = true;
            }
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

    /// The table edits, so a tab of it opens on its editing side.
    fn aspect(&self) -> crate::configure::Aspect {
        crate::configure::Aspect::Edit
    }
}

// The table is the editing side: a cell is changed where it is drawn, and the shell makes the
// one undo step out of the bytes that come back.
impl crate::configure::Configure for CsvConfigure {
    fn editable(&self) -> bool {
        true
    }
}

impl RenderConfigure for CsvConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(CsvRender {
            sort: None,
            selected: None,
            editing: None,
            measured: None,
            focus: false,
            parsed: None,
        }))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}

#[cfg(test)]
mod tests;
