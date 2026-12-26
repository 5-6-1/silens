//! The side outline shared by the Markdown preview and the settings page.
//!
//! Markdown's outline came first; the settings directory now uses the same rows, divider and
//! drag gesture instead of its own lookalike list.

use super::markdown_outline::Heading;
use crate::theme::Palette;
use egui::Ui;

/// The reading measure of the page, in points: the widest a line of text is allowed to get.
pub(super) const MEASURE: f32 = 780.0;
/// The air the page keeps at its own edges once the outline has taken its column.
pub(super) const MARGIN: f32 = 28.0;

/// One line of a side outline. `depth` is the zero-based outline level.
pub(crate) struct OutlineRow<'a> {
    pub(crate) text: &'a str,
    pub(crate) depth: u16,
}

impl super::markdown::MarkdownRender {
    /// The outline's share of the width, and the column the text gets once it is taken.
    ///
    /// The page keeps a margin on both sides: its text does not start at the window edge.
    pub(super) fn widths(
        &self, total: f32, outline: &[Heading], outline_on: bool,
    ) -> (f32, f32, f32) {
        let mut outline_width = if !outline_on {
            0.0
        } else {
            self.outline_width.unwrap_or_else(|| {
                if outline.is_empty() { 0.0 } else { (total * 0.24).clamp(150.0, 260.0) }
            })
        };
        if (!outline_on || outline.is_empty()) && self.outline_width.is_none() {
            outline_width = 0.0;
        }
        page_columns(total, Some(outline_width))
    }

    /// The outline column and the divider the reader drags to resize it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn outline_column(
        &mut self, ui: &mut Ui, width: f32, palette: &Palette, outline: &[Heading],
        current: Option<&str>, total: f32, commands: &mut Vec<super::Command>,
    ) {
        self.outline_panel(ui, width, palette, outline, current);
        let (drag, _) = outline_divider(ui, width, total);
        match drag {
            Some(OutlineDrag::Width(width)) => self.set_outline_width(width),
            Some(OutlineDrag::Close) => {
                self.outline_width = None;
                commands.push(super::Command::Parameter { key: "outline", value: 0.0 });
            }
            None => {}
        }
    }

    /// A table of contents, the way a preview shows it: a fixed column on the left.
    pub(super) fn outline_panel(
        &mut self, ui: &mut Ui, width: f32, palette: &Palette, outline: &[Heading],
        current: Option<&str>,
    ) {
        let rows: Vec<_> = outline
            .iter()
            .map(|heading| OutlineRow {
                text: &heading.text,
                depth: heading.level.saturating_sub(1) as u16,
            })
            .collect();
        let active = current.and_then(|id| outline.iter().position(|heading| heading.id == id));
        if let Some(index) = outline_list(
            ui,
            width,
            palette,
            &crate::i18n::t("outline-contents"),
            &crate::i18n::t("outline-untitled"),
            &rows,
            active,
            "markdown-outline",
        ) && let Some(heading) = outline.get(index)
        {
            self.pending_jump = Some(heading.id.clone());
        }
    }
}

/// Draw a titled outline column, returning the row the reader picked.
///
/// The caller owns what a pick means: Markdown remembers a heading id to scroll to; settings
/// stores a section index for its document to jump to. The rows all share one look: a wrap-safe
/// label, accent bar and colour for the active entry, hover highlight, pointing hand and a
/// full-row click target.
#[allow(clippy::too_many_arguments)]
pub(crate) fn outline_list(
    ui: &mut Ui, width: f32, palette: &Palette, title: &str, empty: &str, rows: &[OutlineRow<'_>],
    active: Option<usize>, id_salt: &str,
) -> Option<usize> {
    let mut picked = None;
    let body = egui::TextStyle::Body.resolve(ui.style()).size;
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.add_space(6.0);
        ui.label(egui::RichText::new(title).size(body + 3.0).strong().color(palette.text));
        ui.add_space(6.0);
        let (rule, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
        ui.painter().rect_filled(rule, 0.0, palette.border);
        ui.add_space(8.0);
        if rows.is_empty() {
            ui.label(egui::RichText::new(empty).size(body).color(palette.text3));
        }
        egui::ScrollArea::vertical().id_salt(id_salt.to_owned()).auto_shrink([false, false]).show(
            ui,
            |ui| {
                for (index, row) in rows.iter().enumerate() {
                    let indent = 8.0 + f32::from(row.depth) * 14.0;
                    let panel_left = ui.min_rect().left();
                    let here = active == Some(index);
                    let mut text = egui::RichText::new(row.text).size(body);
                    text = if here {
                        text.strong().color(palette.accent)
                    } else {
                        text.color(palette.text)
                    };
                    // Reserve the hover shape first so it paints behind the label.
                    let highlight = ui.painter().add(egui::Shape::Noop);
                    let line = ui.horizontal_top(|ui| {
                        ui.add_space(indent);
                        let _bar = ui.allocate_space(egui::vec2(3.0, 1.0));
                        let response = ui.add(egui::Label::new(text).wrap().selectable(false));
                        let rest = (panel_left + width - ui.cursor().left()).max(0.0);
                        ui.allocate_space(egui::vec2(rest, 1.0));
                        if here {
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(panel_left, response.rect.top()),
                                    egui::vec2(3.0, response.rect.height()),
                                ),
                                0.0,
                                palette.accent,
                            );
                        }
                        response
                    });
                    let hit = ui.interact(
                        line.response.rect,
                        ui.scope_id().with(index),
                        egui::Sense::click(),
                    );
                    if hit.hovered() {
                        ui.painter().set(
                            highlight,
                            egui::Shape::rect_filled(
                                line.response.rect.expand2(egui::vec2(4.0, 2.0)),
                                3.0,
                                palette.hover,
                            ),
                        );
                    }
                    if hit.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        picked = Some(index);
                    }
                    ui.add_space(14.0);
                }
            },
        );
    });
    picked
}

/// The seven-point rail beside an outline. Returns the drag step and whether the drag ended.
pub(crate) fn outline_divider(ui: &mut Ui, width: f32, total: f32) -> (Option<OutlineDrag>, bool) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(7.0, ui.available_height().max(400.0)),
        egui::Sense::drag(),
    );
    let hot = response.hovered() || response.dragged();
    let mid = rect.center().x;
    ui.painter().rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(mid - 0.5, rect.top()),
            egui::vec2(1.0, rect.height()),
        ),
        0.0,
        if hot { crate::theme::active().accent } else { crate::theme::active().border },
    );
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    let drag = if response.dragged() {
        ui.ctx().request_repaint();
        Some(dragged_width(width, total, response.drag_delta().x))
    } else {
        None
    };
    (drag, response.drag_stopped())
}

/// The outline share, reading measure and centring gutter used by every page with a side list.
///
/// `outline` is a width the reader already dragged; `None` picks the default share of the page.
pub(crate) fn page_columns(total: f32, outline: Option<f32>) -> (f32, f32, f32) {
    let width = outline.unwrap_or_else(|| (total * 0.24).clamp(150.0, 260.0));
    let column = MEASURE.min((total - width - MARGIN * 2.0).max(280.0));
    let pad = ((total - width - column) / 2.0).max(0.0);
    (width, column, pad)
}

/// The smallest outline a drag keeps before it counts as pushed shut.
pub(super) const CLOSE_AT: f32 = 72.0;

#[derive(Debug, PartialEq)]
pub(crate) enum OutlineDrag {
    Width(f32),
    Close,
}

/// One drag step of the divider. Closing is the same gesture as resizing to the very left edge.
pub(super) fn dragged_width(current: f32, total: f32, delta: f32) -> OutlineDrag {
    let next = current + delta;
    if next <= CLOSE_AT {
        OutlineDrag::Close
    } else {
        OutlineDrag::Width(next.min(total * 0.5).max(CLOSE_AT))
    }
}
