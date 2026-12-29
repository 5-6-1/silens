use super::{
    HOVER_MAX_H, HOVER_MAX_W, HOVER_MIN_W, forget_list_view, hover_scroll_id, hover_width,
    list_floor, place, place_hover, place_width, popup_width, take_list_reveal,
};
use crate::lsp::ListView;
use egui::{Align2, Rect, pos2};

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
    assert_eq!(list_floor(6), 192.0);
    assert_eq!(list_floor(9), 280.0);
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
