//! The table itself: where each cell sits, what a click on one means, and what a commit writes.
//!
//! Split out of `csv.rs` so the renderer's own file stays under the 350-line limit; a child
//! module sees the parent's private fields, so the state the table touches is still `CsvRender's`.

use super::*;

impl Render for CsvRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let scale = view.params.number("size").unwrap_or(13.0) / 13.0;
        let delimiter = match view.doc.ty() {
            Ty::Suffix(suffix) if matches!(suffix.as_str(), "tsv" | "tab" | "psv") => b'\t',
            _ => b',',
        };
        let Some(text) = super::text::text_of(view) else {
            ui.label("not a text document");
            return;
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
        let scrolled;
        {
            let mut area = super::super::scroll_rail::area(
                egui::ScrollArea::vertical().id_salt("csv-view"),
                &mut self.rail,
            );
            if pending {
                area = area.vertical_scroll_offset(offset);
            }
            let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
                // egui_extras' table virtualises rows, keeps the header on top and
                // lets the reader resize columns: no hand-rolled grid needed.
                // A table is a block, not a page: it hangs in the middle of the window at the width
                // its own cells ask for, instead of stretching across a wide screen and starting in
                // its top-left corner.
                let measured = self.measured(ui, &rows, columns, scale, version);
                let natural = measured.widths.clone();
                let wanted = measured.wanted;
                crate::configure::centred::column(ui, wanted, 12.0, |ui| {
                    // The caption sits in the same column as the table, so it starts where the table
                    // does instead of hanging on the window's left edge.
                    let typing = self.editing.is_some();
                    let caption =
                        summary(total.saturating_sub(1), columns, truncated, typing, self.selected);
                    ui.label(RichText::new(caption).size(11.5).color(view.palette.text2));
                    ui.add_space(4.0);
                    // Widths come from the measured cells rather than egui_extras' automatic
                    // sizing: cells are painted by hand (for the selection band and the editor),
                    // so the table cannot discover their content width on its own.
                    let fitted = super::measure::fit_widths(&natural, ui.available_width());
                    let table_width = ui.available_width();
                    let mut table = egui_extras::TableBuilder::new(ui)
                        .id_salt(("csv-table", (table_width * 2.0).round() as i32))
                        .striped(true)
                        // egui 0.38 made the cell margin part of `TableStyle` (4, 2 by default);
                        // pin it to zero so the columns keep the width 0.37 gave them.
                        .cell_margin(egui::Margin::ZERO)
                        .resizable(true)
                        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                        // The record's number, so a reader can say "row 3" and be understood. The
                        // header counts as no record: this is the only place a table can say which
                        // line of the file a row came from without being asked.
                        .column(egui_extras::Column::exact(ROW_NUMBER_WIDTH));
                    for width in fitted {
                        // Clipping is the last line of defence: text also truncates with an ellipsis
                        // inside the cell, and a hover names the whole value.
                        table = table.column(egui_extras::Column::initial(width).clip(true));
                    }

                    table
                        .header(HEADER_HEIGHT, |mut header| {
                            header.col(|_ui| {});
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
                                            .frame(false)
                                            .truncate(),
                                        )
                                        .on_hover_text(format!("{cell}\n点击按此列排序"))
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
                            body.rows(super::text::ROW_HEIGHT, data, |mut row| {
                                let index = row.index() + 1;
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(index.to_string())
                                            .size(11.5 * scale.min(1.0))
                                            .color(view.palette.gutter),
                                    );
                                });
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
                                                    .align(egui::Align2::LEFT_TOP)
                                                    .desired_width(f32::INFINITY)
                                                    .font(egui::TextStyle::Body),
                                            );
                                            if std::mem::take(&mut self.focus) {
                                                response.request_focus();
                                            }
                                            let facts =
                                                crate::configure::input_facts::InputFacts::capture(
                                                    ui.ctx(),
                                                );
                                            // A single-line TextEdit keeps focus on Enter, so waiting
                                            // for `lost_focus()` alone swallowed the confirmation.
                                            let entered = facts.pressed(egui::Key::Enter)
                                                && (response.has_focus() || response.lost_focus());
                                            if entered {
                                                commit = Some((index, column));
                                            } else if facts.pressed(egui::Key::Escape) {
                                                cancel_edit = true;
                                            }
                                            return;
                                        }
                                        let chosen = self.selected == Some((index, column));
                                        // Painted here rather than by `selectable_label`: egui's own
                                        // selection is a whisper of a tint, and a cell whose value is
                                        // about to be copied has to be visible at a glance — in the
                                        // dark theme most of all. A fill plus its own edge reads as
                                        // one cell at any brightness.
                                        let (rect, label) = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width(), 20.0),
                                            egui::Sense::click(),
                                        );
                                        if chosen {
                                            ui.painter().rect_filled(
                                                rect,
                                                2.0,
                                                view.palette.selection,
                                            );
                                            ui.painter().rect_stroke(
                                                rect,
                                                2.0,
                                                egui::Stroke::new(1.0, view.palette.accent),
                                                egui::StrokeKind::Inside,
                                            );
                                        }
                                        let font = egui::FontId::proportional(13.0 * scale);
                                        let line = rect.shrink2(egui::vec2(2.0, 0.0));
                                        let paint = ui.painter().layout_no_wrap(
                                            cell.to_owned(),
                                            font.clone(),
                                            view.palette.text,
                                        );
                                        let truncated = paint.size().x > line.width();
                                        let mut text_ui = ui.new_child(
                                            egui::UiBuilder::new().max_rect(line).layout(
                                                egui::Layout::left_to_right(egui::Align::Center),
                                            ),
                                        );
                                        text_ui.set_clip_rect(ui.clip_rect().intersect(line));
                                        text_ui.add(
                                            egui::Label::new(
                                                RichText::new(cell)
                                                    .font(font)
                                                    .color(view.palette.text),
                                            )
                                            .truncate()
                                            .selectable(false)
                                            .sense(egui::Sense::empty()),
                                        );
                                        let label = if truncated {
                                            label.on_hover_text(cell)
                                        } else {
                                            label
                                        };
                                        // A table cell is edited where it is drawn: double-click opens it
                                        // as text, and the commit travels back to the bytes it came from.
                                        // Sorting moves rows, so a sorted table stays read-only.
                                        if label.double_clicked() && editable && self.sort.is_none()
                                        {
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
                && let Some(span) =
                    crate::configure::csv_cells::field_span(&text, row, column, delimiter)
            {
                let written = crate::configure::csv_cells::encode_field(&value, delimiter);
                if text.get(span.clone()) != Some(written.as_str()) {
                    view.commands.push(Command::Edit {
                        span,
                        text: written,
                        run: crate::configure::EditRun::Alone,
                    });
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
            let copy_asked = {
                let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
                facts.modifiers().command && facts.pressed(egui::Key::C)
            };
            if self.selected.is_some()
                && copy_asked
                && let Some((row, column)) = self.selected
            {
                let cell =
                    rows.get(row).and_then(|line| line.get(column)).cloned().unwrap_or_default();
                copied = Some(cell);
            }
            if let Some(cell) = copied {
                ui.ctx().copy_text(cell);
            }
            super::super::scroll_rail::show(
                ui,
                ui.clip_rect(),
                scroll.state.clamped_offset().y,
                scroll.content_size.y,
                &mut self.rail,
            );
            scrolled = scroll.state.clamped_offset().y;
        }
        view.scroll_offset = scrolled;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}
