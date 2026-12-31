//! Placement and drawing tests for the floating language windows.

use super::{
    HOVER_MAX_H, HOVER_MAX_W, HOVER_MIN_W, PopupFootprint, forget_list_view, hover_scroll_id,
    hover_width, list_floor, place, place_hover, place_width, popup_key, popup_width, popup_window,
    take_list_reveal,
};
use crate::lsp::{ListView, Popup, PopupItem, PopupKind};
use egui::{Align2, Pos2, RawInput, Rect, pos2};

fn screen() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1400.0, 1000.0))
}

#[test]
fn language_cards_follow_the_caret_and_stay_inside_the_page() {
    let (at, pivot) = place(screen(), Some(pos2(320.0, 240.0)), 20.0);
    assert_eq!((at, pivot), (pos2(320.0, 244.0), Align2::LEFT_TOP));

    let (right, _) = place(screen(), Some(pos2(1380.0, 240.0)), 20.0);
    assert_eq!(right.x, 832.0, "a card near the right edge is moved left by its width");

    let (low, pivot) = place(screen(), Some(pos2(320.0, 900.0)), 20.0);
    assert_eq!((low, pivot), (pos2(320.0, 876.0), Align2::LEFT_BOTTOM));
}

#[test]
fn short_hovers_stay_compact_and_long_docs_use_the_full_width() {
    let short = hover_width("`i32`");
    let medium = hover_width("`struct FormattingOptions { width: Option<usize> }`");
    let long = hover_width(&"x".repeat(100));
    assert_eq!(short, HOVER_MIN_W);
    assert!(medium > short && medium < HOVER_MAX_W, "short={short} medium={medium}");
    assert_eq!(long, HOVER_MAX_W);
    assert!(hover_width("这是一段中文说明").is_finite());
}

#[test]
fn tall_hovers_use_the_roomier_side_and_stay_inside_the_page() {
    let (at, pivot, content) = place_hover(screen(), Some(pos2(320.0, 240.0)), 20.0, 440.0);
    assert_eq!((at, pivot, content), (pos2(320.0, 244.0), Align2::LEFT_TOP, HOVER_MAX_H));
    let (at, pivot, content) = place_hover(screen(), Some(pos2(320.0, 900.0)), 20.0, 440.0);
    assert_eq!((at, pivot, content), (pos2(320.0, 876.0), Align2::LEFT_BOTTOM, HOVER_MAX_H));
    let small = Rect::from_min_max(pos2(0.0, 0.0), pos2(1100.0, 720.0));
    let (_, _, content) = place_hover(small, Some(pos2(320.0, 360.0)), 20.0, 440.0);
    assert!(content < HOVER_MAX_H, "a card between both edges shrinks instead of overflowing");
}

#[test]
fn pointer_cards_are_clamped_by_their_actual_width() {
    let (at, _) = place_width(screen(), Some(pos2(1000.0, 200.0)), 20.0, 260.0);
    assert_eq!(at.x, 1000.0, "a compact card still fits next to the pointer");
    let (right, _) = place_width(screen(), Some(pos2(1200.0, 200.0)), 20.0, 560.0);
    assert_eq!(right.x, 832.0);
}

#[test]
fn a_hover_scroll_reset_targets_the_id_the_scroll_area_loads() {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        egui::Frame::new().show(ui, |ui| {
            let reset = hover_scroll_id(ui);
            egui::scroll_area::State::default().store(ui.ctx(), reset);
            let drawn = egui::ScrollArea::vertical().id_salt("lsp-hover-card").show(ui, |ui| {
                ui.label("hover");
            });
            assert_eq!(reset, drawn.id);
            assert_eq!(drawn.state.clamped_offset(), egui::Vec2::ZERO);
        });
    });
    output.textures_delta.clear();
}

#[test]
fn a_list_reveals_its_selection_only_when_opened_or_moved() {
    let mut list = None;
    let first = ListView { kind: 1, items: 24, selected: 0 };
    assert!(take_list_reveal(&mut list, first), "a new list starts at its selection");
    assert!(!take_list_reveal(&mut list, first), "later frames leave scrolling to the pointer");
    assert!(
        take_list_reveal(&mut list, ListView { selected: 1, ..first }),
        "keyboard movement reveals the new selection"
    );
    assert!(
        take_list_reveal(&mut list, ListView { items: 25, selected: 1, ..first }),
        "new results reveal the selected row"
    );
    forget_list_view(&mut list);
    assert!(take_list_reveal(&mut list, first), "reopening starts fresh");
}

#[test]
fn a_list_viewport_grows_with_its_rows_to_the_ceiling() {
    assert_eq!(list_floor(0), 64.0);
    assert_eq!(list_floor(2), 64.0);
    assert_eq!(list_floor(6), 168.0);
    assert_eq!(list_floor(9), 252.0);
    assert_eq!(list_floor(100), 280.0);
}

#[test]
fn completions_are_narrower_than_split_location_panels() {
    let completion = popup_width(&crate::lsp::PopupKind::Completion);
    let locations = popup_width(&crate::lsp::PopupKind::Locations);
    assert_eq!(completion, 360.0);
    assert_eq!(locations, 560.0);
    assert!(completion < locations);
}

fn hover(text: &str) -> Popup {
    Popup {
        kind: PopupKind::Hover,
        items: Vec::new(),
        candidates: Vec::new(),
        query: String::new(),
        text: text.to_string(),
        selected: 0,
        title: String::new(),
        automatic: false,
        origin: None,
    }
}

fn completion(count: usize) -> Popup {
    let items = (0..count)
        .map(|at| PopupItem {
            label: format!("item_{at}"),
            detail: "fn() -> ()".into(),
            ..Default::default()
        })
        .collect::<Vec<_>>();
    Popup {
        kind: PopupKind::Completion,
        items: items.clone(),
        candidates: items,
        query: String::new(),
        text: String::new(),
        selected: 0,
        title: String::new(),
        automatic: false,
        origin: None,
    }
}

fn draw_frame(
    ctx: &egui::Context, popup: &Popup, anchor: Pos2, footprint: &mut PopupFootprint,
    list: &mut Option<ListView>, screen: Rect,
) -> super::PopupDraw {
    let raw = RawInput { screen_rect: Some(screen), ..Default::default() };
    let mut drawn = None;
    let mut output = ctx.run_ui(raw, |ui| {
        drawn = Some(popup_window(popup, ui.ctx(), Some(anchor), false, footprint, list));
    });
    output.textures_delta.clear();
    drawn.expect("the popup draws every frame")
}

fn assert_rect_close(actual: Rect, expected: Rect) {
    assert!(
        (actual.min.x - expected.min.x).abs() < 1.5
            && (actual.min.y - expected.min.y).abs() < 1.5
            && (actual.max.x - expected.max.x).abs() < 1.5
            && (actual.max.y - expected.max.y).abs() < 1.5,
        "actual={actual:?} expected={expected:?}"
    );
}

#[test]
fn a_hover_card_measures_its_own_size_after_a_wide_list_and_after_long_text() {
    let ctx = egui::Context::default();
    let mut footprint = PopupFootprint::default();
    let mut list = None;
    let anchor = pos2(120.0, 120.0);
    let list_draw = draw_frame(&ctx, &completion(3), anchor, &mut footprint, &mut list, screen());
    assert!(list_draw.hover_rect.is_none());

    let short = hover("`i32`");
    let first = draw_frame(&ctx, &short, anchor, &mut footprint, &mut list, screen())
        .hover_rect
        .expect("hover cards publish their rectangle");
    assert!((first.width() - HOVER_MIN_W).abs() <= 3.0, "first={first:?}");
    let second = draw_frame(&ctx, &short, anchor, &mut footprint, &mut list, screen())
        .hover_rect
        .expect("hover cards publish their rectangle");
    assert_rect_close(second, first);

    let long = hover(&"paragraph line ".repeat(120));
    let tall = draw_frame(&ctx, &long, anchor, &mut footprint, &mut list, screen())
        .hover_rect
        .expect("hover cards publish their rectangle");
    assert!(tall.height() > first.height() + 100.0, "tall={tall:?} short={first:?}");
    assert!(tall.width() <= HOVER_MAX_W + 3.0, "tall={tall:?}");
    let tall_again = draw_frame(&ctx, &long, anchor, &mut footprint, &mut list, screen())
        .hover_rect
        .expect("hover cards publish their rectangle");
    assert_rect_close(tall_again, tall);

    let back = draw_frame(&ctx, &short, anchor, &mut footprint, &mut list, screen())
        .hover_rect
        .expect("hover cards publish their rectangle");
    assert_rect_close(back, first);
}

#[test]
fn hover_cards_near_both_edges_measure_within_the_screen_in_both_themes() {
    for visuals in [egui::Visuals::light(), egui::Visuals::dark()] {
        let ctx = egui::Context::default();
        ctx.set_visuals(visuals);
        let mut footprint = PopupFootprint::default();
        let mut list = None;
        let long = hover(&"paragraph line ".repeat(120));
        for anchor in [pos2(120.0, 30.0), pos2(120.0, 970.0)] {
            let rect = draw_frame(&ctx, &long, anchor, &mut footprint, &mut list, screen())
                .hover_rect
                .expect("hover cards publish their rectangle");
            assert!(
                rect.min.y >= 0.0 && rect.max.y <= screen().max.y,
                "anchor={anchor:?} rect={rect:?}"
            );
            assert!(rect.height() <= HOVER_MAX_H + 24.0, "anchor={anchor:?} rect={rect:?}");
        }
    }
}

#[test]
fn a_list_after_a_hover_returns_to_its_own_panel_size() {
    let ctx = egui::Context::default();
    let mut footprint = PopupFootprint::default();
    let mut list = None;
    let anchor = pos2(120.0, 120.0);
    let hovered = draw_frame(&ctx, &hover("`i32`"), anchor, &mut footprint, &mut list, screen())
        .hover_rect
        .expect("hover cards publish their rectangle");
    assert!((hovered.width() - HOVER_MIN_W).abs() <= 3.0, "hovered={hovered:?}");
    let small = completion(2);
    let first = draw_frame(&ctx, &small, anchor, &mut footprint, &mut list, screen());
    assert!(first.hover_rect.is_none());
    // Lists do not publish their rectangle; the area's own state records the measured size.
    let area = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("lsp-popup-area"));
    let state_size =
        |ctx: &egui::Context| egui::AreaState::load(ctx, area.id).and_then(|state| state.size);
    let two = state_size(&ctx).expect("the list area was measured");
    let large = completion(8);
    let _ = draw_frame(&ctx, &large, anchor, &mut footprint, &mut list, screen());
    let eight = state_size(&ctx).expect("the larger list area was measured");
    let completion_width = popup_width(&PopupKind::Completion);
    assert!(two.x >= completion_width && two.x <= completion_width + 28.0, "two={two:?}");
    assert!((two.x - eight.x).abs() <= 1.5, "two={two:?} eight={eight:?}");
    assert!(eight.y > two.y + 40.0, "two={two:?} eight={eight:?}");
    let _ = draw_frame(&ctx, &small, anchor, &mut footprint, &mut list, screen());
    let two_again = state_size(&ctx).expect("the shrunken list area was measured");
    assert!((two_again.y - two.y).abs() <= 1.5, "two={two:?} again={two_again:?}");
}

#[test]
fn the_popup_footprint_key_tracks_content_but_not_selection() {
    let popup = completion(3);
    let width = popup_width(&popup.kind);
    let moved = Popup { selected: 2, ..popup.clone() };
    assert_eq!(popup_key(&popup, width), popup_key(&moved, width));
    let mut documented = popup.clone();
    documented.items[2].documentation = "A longer explanation".into();
    assert_ne!(popup_key(&popup, width), popup_key(&documented, width));
    let shorter = completion(2);
    assert_ne!(popup_key(&popup, width), popup_key(&shorter, width));
    let hover_a = hover("`i32`");
    let hover_b = hover("`String`");
    assert_ne!(popup_key(&hover_a, HOVER_MIN_W), popup_key(&hover_b, HOVER_MIN_W));
}
