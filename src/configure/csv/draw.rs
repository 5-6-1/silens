//! The table itself: where each cell sits, what a click on one means, and what a commit writes.
//!
//! Split out of `csv.rs` so the renderer's own file stays under the 350-line limit; a child
//! module sees the parent's private fields, so the state the table touches is still `CsvRender's`.

use super::*;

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
        let palette = *view.palette;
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

        // The record at the top of the table is the line the source column is put at. The column
        // is drawn first, so it moves on the frame after the table learned where it is; a sorted
        // table has moved its rows, so the record no longer names the line it came from.
        let row_height = crate::app::view::text_util::row_height(12.0);
        let read = match self.sort {
            None => super::follow::followed(self.note, &text, delimiter),
            Some(_) => None,
        };
        let band: Vec<(usize, usize)> =
            read.as_ref().map(|read| read.marks.clone()).unwrap_or_default();
        // Only a record the page just scrolled to moves the column: the reader may walk the
        // column himself, and then the page has not moved and must not push him back.
        if let Some(read) = &read
            && Some(read.line) != self.followed_line
            && let Some(side) = view.side.as_deref_mut()
        {
            let want = read.line as f32 * row_height;
            if (side.offset - want).abs() > 0.5 {
                side.offset = want;
            }
            self.followed_line = Some(read.line);
        }

        let mut sort_click: Option<(usize, bool)> = None;
        let mut pick: Option<(usize, usize, String)> = None;
        let mut open_edit: Option<(usize, usize, String)> = None;
        let mut commit: Option<(usize, usize)> = None;
        let mut cancel_edit = false;
        // The source column, when the reader asked for it, takes the left of the row.
        let full = ui.available_width();
        let source = crate::configure::compare_column::width(ui.ctx(), self.compare_width, full);
        let mut scrolled = 0.0;
        // The first row the table draws, noted for the next frame's column.
        let mut seen: Option<usize> = None;
        ui.horizontal_top(|ui| {
            if source > 0.0 {
                let editable = view.editable;
                let _ = crate::configure::compare_column::column(ui, view, source, &band, editable);
            }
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
                crate::configure::centred::column(ui, wanted, 12.0, |ui| {
                    // The caption sits in the same column as the table, so it starts where the table
                    // does instead of hanging on the window's left edge.
                    let typing = self.editing.is_some();
                    let caption =
                        summary(total.saturating_sub(1), columns, truncated, typing, self.selected);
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
                        // The record's number, so a reader can say "row 3" and be understood. The
                        // header counts as no record: this is the only place a table can say which
                        // line of the file a row came from without being asked.
                        .column(egui_extras::Column::exact(ROW_NUMBER_WIDTH))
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
                            body.rows(super::follow::ROW_HEIGHT, data, |mut row| {
                                let index = row.index() + 1;
                                if seen.is_none() {
                                    seen = Some(index - 1);
                                }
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
                                                    .desired_width(f32::INFINITY)
                                                    .font(egui::TextStyle::Body),
                                            );
                                            if std::mem::take(&mut self.focus) {
                                                response.request_focus();
                                            }
                                            let entered = response.lost_focus()
                                                && ui.input(|input| {
                                                    input.key_pressed(egui::Key::Enter)
                                                });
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
                                        ui.painter().text(
                                            rect.left_center() + egui::vec2(2.0, 0.0),
                                            egui::Align2::LEFT_CENTER,
                                            cell,
                                            egui::FontId::proportional(13.0 * scale),
                                            view.palette.text,
                                        );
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

            // The note the next frame's column reads.
            self.note = seen;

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
                let cell =
                    rows.get(row).and_then(|line| line.get(column)).cloned().unwrap_or_default();
                copied = Some(cell);
            }
            if let Some(cell) = copied {
                ui.ctx().copy_text(cell);
            }
            scrolled = scroll.state.clamped_offset().y;
        });
        if source > 0.0 {
            crate::configure::compare_column::draw_divider(
                ui,
                source,
                full,
                &palette,
                &mut self.compare_width,
            );
        }
        view.scroll_offset = scrolled;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}
