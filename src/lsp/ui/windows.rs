//! Floating hover, list and signature windows.

use super::super::{ListView, Popup, PopupKind, markup};
use super::completion_columns::{completion_row_text, popup_second_column};
use crate::i18n::t;
use crate::theme::popup_metrics::{
    COMPLETION_W, LIST_MAX_H, LIST_ROW_GAP, PAD_X, PAD_Y, ROW_H, WIDE_W,
};
use std::hash::{Hash, Hasher};

/// Where a floating language window starts, next to the caret and inside the page.
///
/// `anchor` is the bottom edge of the caret's cell. A window opens below it when there is room,
/// otherwise above the caret row. Keeping this in one pure function lets both hover and
/// signature cards follow the same placement as completion.
pub(crate) fn place(
    screen: egui::Rect, anchor: Option<egui::Pos2>, row_h: f32,
) -> (egui::Pos2, egui::Align2) {
    place_width(screen, anchor, row_h, WIDE_W)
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
const HOVER_PAD_X: f32 = PAD_X;
const HOVER_PAD_Y: f32 = PAD_Y;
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

fn list_view(popup: &Popup) -> ListView {
    let kind = match popup.kind {
        PopupKind::Completion => 0,
        PopupKind::Locations => 1,
        PopupKind::Actions => 2,
        PopupKind::Hover => 3,
    };
    ListView { kind, items: popup.items.len(), selected: popup.selected }
}

/// Start a reopened list at its selection instead of inheriting the previous scroll offset.
pub(super) fn forget_list_view(list: &mut Option<ListView>) {
    *list = None;
}

fn take_list_reveal(list: &mut Option<ListView>, view: ListView) -> bool {
    let changed = *list != Some(view);
    *list = Some(view);
    changed
}

fn list_floor(items: usize) -> f32 {
    (items as f32 * (ROW_H + LIST_ROW_GAP)).clamp(64.0, LIST_MAX_H)
}

/// Completion rows are short; the wider panel is for file paths and action titles.
fn popup_width(kind: &PopupKind) -> f32 {
    match kind {
        PopupKind::Completion => COMPLETION_W,
        PopupKind::Locations | PopupKind::Actions | PopupKind::Hover => WIDE_W,
    }
}

/// The content last measured by the floating language window.
///
/// All popup kinds share one egui `Area`. egui reuses an area's previous size on the next
/// frame, so a hover card opened after a wide list, or a long card after a short one, would
/// otherwise be laid out inside the old footprint. Remembering what the size belongs to lets
/// us drop that size whenever the content changes and let egui measure the new content.
#[derive(Debug, Default)]
pub(crate) struct PopupFootprint {
    key: Option<u64>,
}

fn popup_key(popup: &Popup, width: f32) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let kind = match popup.kind {
        PopupKind::Hover => 0u8,
        PopupKind::Completion => 1,
        PopupKind::Locations => 2,
        PopupKind::Actions => 3,
    };
    kind.hash(&mut hasher);
    width.to_bits().hash(&mut hasher);
    popup.title.hash(&mut hasher);
    popup.text.hash(&mut hasher);
    popup.items.len().hash(&mut hasher);
    for item in &popup.items {
        item.label.hash(&mut hasher);
        item.detail.hash(&mut hasher);
        item.documentation.hash(&mut hasher);
    }
    if let Some(item) = popup.items.get(popup.selected) {
        item.documentation.hash(&mut hasher);
    }
    hasher.finish()
}

fn forget_area_size(ctx: &egui::Context, id: egui::Id) {
    let layer = egui::LayerId::new(egui::Order::Foreground, id);
    if let Some(mut state) = egui::AreaState::load(ctx, id) {
        state.size = None;
        ctx.memory_mut(|memory| memory.areas_mut().set_state(layer, state));
    }
}

pub(super) fn popup_window(
    popup: &Popup, ctx: &egui::Context, anchor: Option<egui::Pos2>, hover_scroll_fresh: bool,
    footprint: &mut PopupFootprint, list: &mut Option<ListView>,
) -> PopupDraw {
    let mut chosen = None;
    let screen = ctx.content_rect();
    let area_id = egui::Id::unique("lsp-popup-area");
    let width = if matches!(popup.kind, PopupKind::Hover) {
        hover_width(&popup.text)
    } else {
        popup_width(&popup.kind)
    };
    let key = popup_key(popup, width);
    if footprint.key != Some(key) {
        footprint.key = Some(key);
        forget_area_size(ctx, area_id);
    }
    if matches!(popup.kind, PopupKind::Hover) {
        forget_list_view(list);
        let (position, pivot, max_height) = place_hover(screen, anchor, 20.0, width);
        let drawn = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .pivot(pivot)
            .fixed_pos(position)
            .default_width(width)
            .show(ctx, |ui| hover_card(ui, popup, width, hover_scroll_fresh, max_height));
        return PopupDraw { chosen: None, hover_rect: Some(drawn.response.rect) };
    }
    let title = if popup.title.is_empty() {
        match popup.kind {
            PopupKind::Completion => format!(
                "{} · {}",
                t("lsp-popup-completion"),
                t(if popup.automatic { "complete-auto" } else { "complete-manual" })
            ),
            PopupKind::Locations => t("lsp-popup-locations"),
            PopupKind::Actions => t("lsp-popup-actions"),
            PopupKind::Hover => unreachable!("hover cards have their own frame"),
        }
    } else {
        popup.title.clone()
    };
    let hint = t("lsp-popup-hint");
    let (position, pivot) = place_width(screen, anchor, 20.0, width);
    egui::Area::new(area_id)
        .order(egui::Order::Foreground)
        .pivot(pivot)
        .fixed_pos(position)
        .default_width(width)
        .show(ctx, |ui| {
            crate::theme::floating()
                .inner_margin(egui::Margin::symmetric(PAD_X as i8, PAD_Y as i8))
                .show(ui, |ui| {
                    ui.set_min_width(width);
                    ui.set_max_width(width);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(title).strong());
                        ui.label(egui::RichText::new(hint).size(10.5).color(crate::theme::text3()));
                    });
                    ui.separator();
                    // A reused Area starts at its previous frame's size, so give the viewport a
                    // content-sized floor while the list grows up to its ceiling. One row is the
                    // shared card row height plus the compact gap between rows.
                    let view = list_view(popup);
                    let reveal = take_list_reveal(list, view);
                    let floor = list_floor(popup.items.len());
                    egui::ScrollArea::vertical()
                        .max_height(LIST_MAX_H)
                        .min_scrolled_height(floor)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = LIST_ROW_GAP;
                            let name_width = popup
                                .items
                                .iter()
                                .map(|i| i.label.chars().count())
                                .max()
                                .unwrap_or(0)
                                .clamp(8, 24);
                            let detail_width = popup
                                .items
                                .iter()
                                .map(|i| popup_second_column(i).chars().count())
                                .max()
                                .unwrap_or(0)
                                .clamp(8, 36);
                            for (at, item) in popup.items.iter().enumerate() {
                                let selected = at == popup.selected;
                                let text = completion_row_text(item, name_width, detail_width);
                                let response = ui.add_sized(
                                    egui::vec2(ui.available_width(), ROW_H),
                                    egui::Button::selectable(
                                        selected,
                                        egui::RichText::new(text).monospace().size(12.0),
                                    ),
                                );
                                let clicked = response.clicked();
                                if selected && reveal {
                                    response.scroll_to_me(Some(egui::Align::Center));
                                }
                                if clicked {
                                    chosen = Some(at);
                                }
                            }
                        });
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

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
