//! The Markdown preview's table of contents column.
//!
//! Split out of markdown.rs only to keep that file inside the line budget.

use super::markdown_outline::Heading;
use egui::Ui;

/// The reading measure of the page, in points: the widest a line of text is allowed to get.
pub(super) const MEASURE: f32 = 780.0;
/// The air the page keeps at its own edges once the outline has taken its column.
pub(super) const MARGIN: f32 = 28.0;

impl super::markdown::MarkdownRender {
    /// The outline's share of the width, and the column the text gets once it is taken.
    ///
    /// The page keeps a margin on both sides: a page whose text starts at the window edge reads
    /// like a text box, not like a page. It lives here, beside the column it is measured against,
    /// so the two cannot disagree about how wide the outline is.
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
    ///
    /// A column, not a modal: the space comes out of the page's width, and the page re-lays itself
    /// out at what is left.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn outline_column(
        &mut self, ui: &mut Ui, width: f32, palette: &crate::theme::Palette, outline: &[Heading],
        current: Option<&str>, total: f32, commands: &mut Vec<super::Command>,
    ) {
        self.outline_panel(ui, width, palette, outline, current);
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
            if hot { palette.accent } else { palette.border },
        );
        if hot {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if response.dragged() {
            match dragged_width(width, total, response.drag_delta().x) {
                OutlineDrag::Width(width) => self.set_outline_width(width),
                OutlineDrag::Close => {
                    self.outline_width = None;
                    commands.push(super::Command::Parameter { key: "outline", value: 0.0 });
                }
            }
        }
    }

    /// A table of contents, the way a preview shows it: a fixed column on the left.
    ///
    /// It replaces both the empty margin and the old dropdown: the shape of the document is
    /// visible without opening anything, and a click jumps to the heading.
    pub(super) fn outline_panel(
        &mut self, ui: &mut Ui, width: f32, palette: &crate::theme::Palette, outline: &[Heading],
        current: Option<&str>,
    ) {
        ui.vertical(|ui| {
            ui.set_width(width);
            // Quick Look's Contents: a heading with weight, a rule under it, then a list whose
            // rows are far enough apart to read at a glance.
            let body = egui::TextStyle::Body.resolve(ui.style()).size;
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Contents").size(body + 3.0).strong().color(palette.text));
            ui.add_space(6.0);
            let (rule, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(rule, 0.0, palette.border);
            ui.add_space(8.0);
            if outline.is_empty() {
                ui.label(
                    egui::RichText::new(crate::i18n::t("outline-untitled"))
                        .size(body)
                        .color(palette.text3),
                );
            }

            egui::ScrollArea::vertical()
                .id_salt("markdown-outline")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for heading in outline {
                        let depth = heading.level.saturating_sub(1) as f32;
                        // Quick Look steps in per level and keeps one size; only weight and
                        // colour change, so the list reads as one column of text.
                        let indent = 8.0 + depth * 14.0;
                        let panel_left = ui.min_rect().left();
                        let here = current == Some(heading.id.as_str());
                        let mut text = egui::RichText::new(&heading.text).size(body);
                        text = if here {
                            text.strong().color(palette.accent)
                        } else {
                            text.color(palette.text)
                        };
                        // The row is interactive like a link: a hover highlight painted behind
                        // the text (the shape is reserved first) and a pointing hand.
                        let highlight = ui.painter().add(egui::Shape::Noop);
                        let row = ui.horizontal_top(|ui| {
                            ui.add_space(indent);
                            // Wrap instead of truncating: a contents entry is a sentence, and
                            // the current one gets a bar on the left, like the reference.
                            let _bar = ui.allocate_space(egui::vec2(3.0, 1.0));
                            let response = ui.add(egui::Label::new(text).wrap().selectable(false));
                            // The row is as wide as the column, not as wide as its words: a click
                            // anywhere on the line — indent, text or the space beside it — is a
                            // click on the heading.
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
                            row.response.rect,
                            ui.scope_id().with(&heading.id),
                            egui::Sense::click(),
                        );
                        if hit.hovered() {
                            ui.painter().set(
                                highlight,
                                egui::Shape::rect_filled(
                                    row.response.rect.expand2(egui::vec2(4.0, 2.0)),
                                    3.0,
                                    palette.hover,
                                ),
                            );
                        }
                        let hit = hit.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if hit.clicked() {
                            self.pending_jump = Some(heading.id.clone());
                        }
                        // Generous pitch: the reference leaves a clear gap between entries.
                        ui.add_space(14.0);
                    }
                });
        });
    }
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
pub(super) enum OutlineDrag {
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
