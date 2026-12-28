//! Floating hover, list and signature windows.

use super::super::{Popup, PopupKind, features::SignatureHelp, markup};
use crate::i18n::t;

/// Where a floating language window starts, next to the caret and inside the page.
///
/// `anchor` is the bottom edge of the caret's cell. A window opens below it when there is room,
/// otherwise above the caret row. Keeping this in one pure function lets both hover and
/// signature cards follow the same placement as completion.
pub(crate) fn place(
    screen: egui::Rect, anchor: Option<egui::Pos2>, row_h: f32,
) -> (egui::Pos2, egui::Align2) {
    place_width(screen, anchor, row_h, 560.0)
}

fn place_width(
    screen: egui::Rect, anchor: Option<egui::Pos2>, row_h: f32, width: f32,
) -> (egui::Pos2, egui::Align2) {
    let anchor = anchor.unwrap_or_else(|| egui::pos2((screen.right() - 620.0).max(20.0), 110.0));
    let x = anchor
        .x
        .clamp(screen.left() + 8.0, (screen.right() - width - 8.0).max(screen.left() + 8.0));
    if anchor.y + 300.0 <= screen.bottom() - 8.0 {
        (egui::pos2(x, anchor.y + 4.0), egui::Align2::LEFT_TOP)
    } else {
        (egui::pos2(x, anchor.y - row_h - 4.0), egui::Align2::LEFT_BOTTOM)
    }
}

/// A hover card is only as wide as its content needs, up to the same limit as other cards.
/// A short signature should sit next to the pointer instead of opening a page-wide panel.
fn hover_width(text: &str) -> f32 {
    (markup::natural_width(text, HOVER_TEXT) + HOVER_PAD_X * 2.0).clamp(HOVER_MIN_W, HOVER_MAX_W)
}

const HOVER_MIN_W: f32 = 260.0;
const HOVER_MAX_W: f32 = 380.0;
const HOVER_TEXT: f32 = 12.5;
const HOVER_PAD_X: f32 = 12.0;
const HOVER_PAD_Y: f32 = 10.0;
const HOVER_MAX_H: f32 = 400.0;

/// Place a hover card on the side of the anchor with more room, and cap its content height to
/// that room so a tall card never runs off the window.
fn place_hover(
    screen: egui::Rect, anchor: Option<egui::Pos2>, row_h: f32, width: f32,
) -> (egui::Pos2, egui::Align2, f32) {
    let anchor = anchor.unwrap_or_else(|| egui::pos2((screen.right() - 620.0).max(20.0), 110.0));
    let x = anchor
        .x
        .clamp(screen.left() + 8.0, (screen.right() - width - 8.0).max(screen.left() + 8.0));
    let below = anchor.y + 4.0;
    let above = anchor.y - row_h - 4.0;
    let room_below = (screen.bottom() - 8.0 - below).max(0.0);
    let room_above = (above - screen.top() - 8.0).max(0.0);
    let wanted = HOVER_MAX_H + HOVER_PAD_Y * 2.0 + 2.0;
    let opens_below = if room_below >= wanted {
        true
    } else if room_above >= wanted {
        false
    } else {
        room_below >= room_above
    };
    let room = if opens_below { room_below } else { room_above };
    let content = (room - HOVER_PAD_Y * 2.0 - 2.0).clamp(96.0, HOVER_MAX_H);
    if opens_below {
        (egui::pos2(x, below), egui::Align2::LEFT_TOP, content)
    } else {
        (egui::pos2(x, above), egui::Align2::LEFT_BOTTOM, content)
    }
}

fn hover_shadow() -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: egui::Color32::from_black_alpha(if crate::theme::is_dark() { 90 } else { 26 }),
    }
}

/// The memory key of the reused hover scroll area. It has to be built from an `IdSalt` to match
/// the key `ScrollArea::id_salt` derives for itself.
fn hover_scroll_id(ui: &egui::Ui) -> egui::Id {
    ui.make_persistent_id(egui::IdSalt::new("lsp-hover-card"))
}

/// A documentation card modelled on the hover surfaces of modern IDEs: one quiet paper plane,
/// a hairline outline, a soft shadow, and no title bar between the pointer and the answer.
fn hover_card(ui: &mut egui::Ui, popup: &Popup, width: f32, fresh: bool, max_height: f32) {
    let inner = (width - HOVER_PAD_X * 2.0).max(1.0);
    egui::Frame::new()
        .fill(crate::theme::card())
        .stroke(egui::Stroke::new(1.0, crate::theme::border()))
        .corner_radius(egui::CornerRadius::same(12))
        .shadow(hover_shadow())
        .inner_margin(egui::Margin::symmetric(HOVER_PAD_X as i8, HOVER_PAD_Y as i8))
        .show(ui, |ui| {
            ui.set_min_width(inner);
            ui.set_max_width(inner);
            // One scroll area is reused by every hover card so its memory does not grow
            // with each word. A newly opened card starts from the top again.
            let id = hover_scroll_id(ui);
            if fresh {
                egui::scroll_area::State::default().store(ui.ctx(), id);
            }
            egui::ScrollArea::vertical()
                .id_salt("lsp-hover-card")
                .max_height(max_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(inner);
                    markup::hover(ui, &popup.text, HOVER_TEXT, inner);
                });
        });
}

/// What a floating language window drew. Hover cards report their painted rectangle so the
/// next frame can tell that the pointer has walked from the word onto the card.
pub(super) struct PopupDraw {
    pub(super) chosen: Option<usize>,
    pub(super) hover_rect: Option<egui::Rect>,
}

type ListView = (u8, usize, usize);

fn list_view(popup: &Popup) -> ListView {
    let kind = match popup.kind {
        PopupKind::Completion => 0,
        PopupKind::Locations => 1,
        PopupKind::Actions => 2,
        PopupKind::Hover => 3,
    };
    (kind, popup.items.len(), popup.selected)
}

/// Start a reopened list at its selection instead of inheriting the previous scroll offset.
pub(super) fn forget_list_view(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<ListView>(egui::Id::unique("lsp-popup-list")));
}

fn take_list_reveal(ctx: &egui::Context, view: ListView) -> bool {
    ctx.data_mut(|data| {
        let id = egui::Id::unique("lsp-popup-list");
        let changed = data.get_temp::<ListView>(id) != Some(view);
        data.insert_temp(id, view);
        changed
    })
}

fn list_floor(items: usize) -> f32 {
    (items as f32 * 32.0).clamp(64.0, 280.0)
}

/// Completion rows are short; the wider panel is for file paths and action titles.
fn popup_width(kind: &PopupKind) -> f32 {
    match kind {
        PopupKind::Completion => 360.0,
        PopupKind::Locations | PopupKind::Actions | PopupKind::Hover => 560.0,
    }
}

pub(super) fn popup_window(
    popup: &Popup, ctx: &egui::Context, anchor: Option<egui::Pos2>, hover_scroll_fresh: bool,
) -> PopupDraw {
    let mut chosen = None;
    let screen = ctx.content_rect();
    if matches!(popup.kind, PopupKind::Hover) {
        forget_list_view(ctx);
        let width = hover_width(&popup.text);
        let (position, pivot, max_height) = place_hover(screen, anchor, 20.0, width);
        let drawn = egui::Area::new(egui::Id::unique("lsp-popup-area"))
            .order(egui::Order::Foreground)
            .pivot(pivot)
            .fixed_pos(position)
            .show(ctx, |ui| hover_card(ui, popup, width, hover_scroll_fresh, max_height));
        return PopupDraw { chosen: None, hover_rect: Some(drawn.response.rect) };
    }
    let title = if popup.title.is_empty() {
        match popup.kind {
            PopupKind::Completion => t("lsp-popup-completion"),
            PopupKind::Locations => t("lsp-popup-locations"),
            PopupKind::Actions => t("lsp-popup-actions"),
            PopupKind::Hover => unreachable!("hover cards have their own frame"),
        }
    } else {
        popup.title.clone()
    };
    let hint = t("lsp-popup-hint");
    let width = popup_width(&popup.kind);
    let (position, pivot) = place_width(screen, anchor, 20.0, width);
    egui::Area::new(egui::Id::unique("lsp-popup-area"))
        .order(egui::Order::Foreground)
        .pivot(pivot)
        .fixed_pos(position)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(12.0).show(ui, |ui| {
                ui.set_min_width(width);
                ui.set_max_width(width);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(title).strong());
                    ui.label(egui::RichText::new(hint).size(10.5).color(crate::theme::text3()));
                });
                ui.separator();
                // A reused Area starts at its previous frame's size, so give the viewport a
                // content-sized floor while the list grows up to its ceiling. Thirty-two points
                // per row is the height of the monospace selectable buttons including their gap.
                let view = list_view(popup);
                let reveal = take_list_reveal(ctx, view);
                let floor = list_floor(popup.items.len());
                egui::ScrollArea::vertical().max_height(280.0).min_scrolled_height(floor).show(
                    ui,
                    |ui| {
                        for (at, item) in popup.items.iter().enumerate() {
                            let selected = at == popup.selected;
                            let text = if item.detail.is_empty() {
                                item.label.clone()
                            } else {
                                format!("{}   {}", item.label, item.detail)
                            };
                            let response = ui.selectable_label(
                                selected,
                                egui::RichText::new(text).monospace().size(12.0),
                            );
                            let clicked = response.clicked();
                            if selected && reveal {
                                response.scroll_to_me(Some(egui::Align::Center));
                            }
                            if clicked {
                                chosen = Some(at);
                            }
                        }
                    },
                );
                if matches!(popup.kind, PopupKind::Completion)
                    && let Some(item) = popup.items.get(popup.selected)
                    && !item.documentation.trim().is_empty()
                {
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt("lsp-completion-doc")
                        .max_height(160.0)
                        .show(ui, |ui| {
                            markup::rich(ui, &item.documentation, 12.0);
                        });
                }
            });
        });
    PopupDraw { chosen, hover_rect: None }
}

pub(super) fn signature_window(
    help: &SignatureHelp, ctx: &egui::Context, anchor: Option<egui::Pos2>,
) {
    let Some(signature) = help.signatures.get(help.active_signature) else { return };
    let screen = ctx.content_rect();
    let (position, pivot) = place(screen, anchor, 20.0);
    egui::Area::new(egui::Id::unique("lsp-signature-area"))
        .order(egui::Order::Foreground)
        .pivot(pivot)
        .fixed_pos(position)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(12.0).show(ui, |ui| {
                ui.set_min_width(320.0);
                ui.set_max_width(560.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t("lsp-popup-signature")).strong());
                    if help.signatures.len() > 1 {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}/{}",
                                help.active_signature + 1,
                                help.signatures.len()
                            ))
                            .size(10.5)
                            .color(crate::theme::text3()),
                        );
                    }
                    ui.label(
                        egui::RichText::new(t("lsp-signature-hint"))
                            .size(10.5)
                            .color(crate::theme::text3()),
                    );
                });
                ui.separator();
                egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&signature.label)
                                .monospace()
                                .size(13.0)
                                .color(crate::theme::accent())
                                .strong(),
                        )
                        .wrap(),
                    );
                    if let Some((parameter, docs)) = signature.parameters.get(help.active_parameter)
                    {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new("▸").size(11.0).color(crate::theme::accent()),
                            );
                            ui.label(
                                egui::RichText::new(parameter)
                                    .monospace()
                                    .size(12.0)
                                    .color(crate::theme::accent()),
                            );
                        });
                        if !docs.trim().is_empty() {
                            markup::rich(ui, docs, 12.5);
                        }
                    }
                    if !signature.documentation.trim().is_empty() {
                        ui.separator();
                        markup::rich(ui, &signature.documentation, 12.5);
                    }
                });
            });
        });
}

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
