//! Floating panels over the body: the card they sit in, the rows they list, and the outline.
//!
//! A file can be readable and still unnavigable — 500 MB of source with no way to find `main`
//! except searching for it. The list here is built by [`super::outline::scan`] on a worker thread so
//! the window never waits, and it works on both bodies: a rope is read a prefix at a time, and a
//! mapping is read straight from the file.
//!
//! The card and the row live here rather than inside the outline's drawing code because the message
//! log draws the same list. Two surfaces hanging over the text have to read as one family, and one
//! helper is the only way to keep them that way.

use crate::i18n::{self, Val};
use crate::*;

/// How much of a file the outline looks at. Enough for any source file a person wrote; a bound is
/// still needed because the scan runs on a worker and its result is held in memory.
const OUTLINE_BYTES: usize = 32 * 1024 * 1024;

/// Padding inside a floating panel, in points.
const PAD_X: i8 = 10;
const PAD_Y: i8 = 8;

/// Height kept for a panel's header row, so titles line up across panels.
const HEADER_H: f32 = 26.0;

/// Height of one row in a panel list.
const ROW_H: f32 = 21.0;

/// Width kept on the left of a row for its kind, and on the right for its line.
const LEADING_W: f32 = 44.0;
const TRAILING_W: f32 = 54.0;

/// What the reader asked of a panel this frame.
#[derive(Default)]
pub(crate) struct PanelReply {
    /// The cross asked to close the panel.
    pub(crate) close: bool,
    /// Index into the panel's actions of the one that was clicked, if any.
    pub(crate) action: Option<usize>,
}

/// Draw a floating panel: one card, one header, one scrolled body, on every panel in the app.
///
/// `id` names the area, the scroll state and the cross, so two panels never share widget memory.
/// `rect` is in screen points and the caller places the card; `actions` become borderless buttons
/// next to the cross, left to right, and are reported back by index.
pub(crate) fn panel(
    ui: &egui::Ui, id: &str, rect: egui::Rect, title: &str, actions: &[&str],
    body: impl FnOnce(&mut egui::Ui),
) -> PanelReply {
    let mut reply = PanelReply::default();
    let inner = rect.shrink2(egui::vec2(f32::from(PAD_X), f32::from(PAD_Y)));
    egui::Area::new(egui::Id::unique(id))
        // Middle, not Foreground: a panel floats over the text, but a menu or the quick-open
        // palette is drawn later in the frame and has to stay on top of it.
        .order(egui::Order::Middle)
        .fixed_pos(rect.min)
        .movable(false)
        .show(ui.ctx(), |ui| {
            // `card` over a page is invisible: it *is* the page. A lifted surface plus a border is
            // what makes a panel read as floating on both themes.
            theme::floating().inner_margin(egui::Margin::symmetric(PAD_X, PAD_Y)).show(ui, |ui| {
                ui.set_width(inner.width().max(80.0));
                // No blanket interaction over the card: a surface registered before the rows wins
                // every hit test, which made the rows unclickable. The page itself now leaves
                // presses over this rectangle alone, so falling through costs nothing.
                ui.allocate_ui_with_layout(
                    egui::vec2(inner.width(), HEADER_H),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(egui::RichText::new(title).size(11.0).color(theme::text3()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // A cross that is always at full strength is furniture. One that is
                            // quiet until the pointer is on the card is a way out.
                            let lifted = ui.rect_contains_pointer(ui.max_rect());
                            let cross =
                                egui::Button::new(egui::RichText::new("×").size(13.0).color(
                                    theme::text3().gamma_multiply(if lifted { 1.0 } else { 0.55 }),
                                ))
                                .frame(false);
                            if ui.add(cross).on_hover_text(i18n::t("outline-close")).clicked() {
                                reply.close = true;
                            }
                            // Right-to-left layout: add the actions in reverse so they
                            // still read left-to-right on screen.
                            for (index, label) in actions.iter().enumerate().rev() {
                                let button = egui::Button::new(
                                    egui::RichText::new(*label).size(11.0).color(theme::text3()),
                                )
                                .frame(false);
                                if ui.add(button).clicked() {
                                    reply.action = Some(index);
                                }
                            }
                        });
                    },
                );
                let tall = (inner.height() - HEADER_H - 4.0).max(40.0);
                egui::ScrollArea::vertical()
                    .id_salt(id)
                    // Full width, but only as tall as the list: an empty panel is a header and
                    // one line, not a column of nothing down the page.
                    .auto_shrink([false, true])
                    .max_height(tall)
                    .show(ui, |ui| body(ui));
            });
        });
    reply
}

/// One row of a panel list: full width, lifts under the pointer, reports a click when it is a target.
///
/// Painted instead of a `selectable_label`: a row is a place to jump to, so the fill has to sit under
/// the text, not wrap the row in egui's own widget frame with its own padding and min size.
pub(crate) fn row(
    ui: &mut egui::Ui, clickable: bool, leading: Option<&str>, text: &str, trailing: Option<&str>,
    colour: egui::Color32,
) -> bool {
    let size = egui::vec2(ui.available_width(), ROW_H);
    let sense = if clickable { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    // `rect_contains_pointer` ignores widgets of this layer, which is what a hover fill wants: the
    // label painted on top of the row must not switch the highlight off.
    if ui.rect_contains_pointer(rect) {
        theme::paint_chip(ui.painter(), rect, theme::hover());
        if clickable {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    let mut main = rect;
    main.min.x += 6.0;
    if let Some(leading) = leading {
        ui.painter().text(
            main.left_center(),
            egui::Align2::LEFT_CENTER,
            leading,
            egui::FontId::proportional(10.5),
            theme::text3(),
        );
        main.min.x += LEADING_W;
    }
    if let Some(trailing) = trailing {
        ui.painter().text(
            main.right_center() - egui::vec2(6.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            trailing,
            egui::FontId::proportional(10.5),
            theme::text3(),
        );
        main.max.x -= TRAILING_W;
    }
    let mut line = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(main)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let font = egui::FontId::proportional(12.5);
    let wide = ui.painter().layout_no_wrap(text.to_owned(), font, colour).size().x;
    let label =
        line.add(egui::Label::new(egui::RichText::new(text).size(12.5).color(colour)).truncate());
    // A declaration longer than the column used to be cut with no way to read the rest, which is
    // exactly the "长一点就看不全" a reader of the outline runs into. The row keeps one line — a row
    // that grows would stop lining up with the lines it points at — and the whole text is a hover
    // away.
    if wide > main.width() {
        label.on_hover_text(text);
    }
    response.clicked()
}

impl App {
    /// The outline of the active tab, scanning it now if no worker has finished yet.
    ///
    /// The scan is cheap enough (one pass over a prefix) that the command path may call it
    /// directly; the panel starts a worker instead, so a big file never delays a frame.
    pub(crate) fn active_outline(&mut self) -> Vec<super::outline::Entry> {
        let Some(state) = self.state.get_mut(self.active) else {
            return Vec::new();
        };
        if let Some(entries) = state.view.outline.take() {
            return entries;
        }
        let Some(doc) = state.edit.editor.as_ref() else {
            return Vec::new();
        };
        let text = doc.bytes_in(0, OUTLINE_BYTES.min(doc.len()));
        super::outline::scan(&text)
    }

    /// Show or hide the outline panel.
    pub(crate) fn toggle_outline(&mut self) {
        self.outline_open = !self.outline_open;
        if self.outline_open {
            self.request_outline();
        }
    }

    /// Start a worker scan for the active tab, unless one is already running.
    pub(crate) fn request_outline(&mut self) {
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        if state.view.outline.is_some() || state.view.outline_job.is_some() {
            return;
        }
        let Some(doc) = state.edit.editor.as_ref() else {
            return;
        };
        let text = doc.bytes_in(0, OUTLINE_BYTES.min(doc.len()));
        state.view.outline_job =
            Some(super::job::Job::spawn("outline", 0, move |_| super::outline::scan(&text)));
    }

    /// Collect a finished worker scan.
    pub(crate) fn poll_outline(&mut self) {
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(job) = state.view.outline_job.as_mut() else {
            return;
        };
        match job.poll() {
            super::job::Polled::Done(entries) => {
                state.view.outline = Some(entries);
                state.view.outline_job = None;
            }
            super::job::Polled::Lost => state.view.outline_job = None,
            super::job::Polled::Running => {}
        }
    }

    /// Draw the outline as a real column beside the body; rows jump to their line.
    ///
    /// A column, not a floating card: a card lies *over* the text, so its edge cannot be dragged and
    /// the lines beneath it are still there — just hidden. A column takes its width out of the body
    /// and the text reflows into what is left, which also means every character under the pointer is
    /// the one the reader can see.
    pub(crate) fn outline_side(&mut self, ui: &mut egui::Ui, side: egui::Rect) {
        self.poll_outline();
        self.request_outline();
        let entries = self.active_outline();
        let title = i18n::tf("outline-title", &[("count", Val::Num(entries.len() as f64))]);
        let inner = side.shrink2(egui::vec2(f32::from(PAD_X), 6.0));
        let mut column = ui.new_child(
            egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)),
        );
        column.set_clip_rect(inner);
        let mut jump = None;
        let mut close = false;
        column.allocate_ui_with_layout(
            egui::vec2(inner.width(), HEADER_H),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(egui::RichText::new(&title).size(12.0).color(theme::text2()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cross = egui::Button::new(
                        egui::RichText::new("×").size(13.0).color(theme::text3()),
                    )
                    .frame(false);
                    close = ui.add(cross).on_hover_text(i18n::t("outline-close")).clicked();
                });
            },
        );
        let rule = inner.top() + HEADER_H;
        column.painter().hline(inner.x_range(), rule, egui::Stroke::new(1.0, theme::border()));
        egui::ScrollArea::vertical().id_salt("outline-side").auto_shrink([false, false]).show(
            &mut column,
            |ui| {
                if entries.is_empty() {
                    ui.label(
                        egui::RichText::new(i18n::t("outline-empty"))
                            .size(12.0)
                            .color(theme::text3()),
                    );
                    return;
                }
                for entry in &entries {
                    let line = i18n::tf("outline-line", &[("line", Val::Num(entry.line as f64))]);
                    let kind = entry.kind.label();
                    if row(ui, true, Some(kind), &entry.text, Some(&line), theme::text()) {
                        jump = Some(entry.line);
                    }
                }
            },
        );
        if close {
            self.outline_open = false;
        }
        if let Some(line) = jump {
            self.jump_to_line(line);
        }
    }
}
