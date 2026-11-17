//! Search navigation and chapter selection: the two behaviours that ride on the viewer's
//! cache rather than on the paint list, so they are measured directly instead of by geometry.

use egui_commonmark::CommonMarkCache;
#[test]
fn search_moves_the_active_match_through_the_document() {
    // `update_search_matches(id, content)` searches `search_query` inside `content`; passing the
    // query as the content searched the query for itself — one match, no navigation.
    let context = egui::Context::default();
    let mut cache = CommonMarkCache::default();
    let page = egui::Id::unique("search-diag");
    let source = "第一段正文\n\n第二段正文\n\n第三段正文\n";
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))),
        ..Default::default()
    };
    let _ = crate::test_frame::run(&context, input, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui_commonmark::CommonMarkViewer::new().show_with_id(page, ui, &mut cache, source);
        });
    });

    *cache.search_query_mut(&page) = "正文".to_owned();
    cache.update_search_matches(&page, source);
    assert_eq!(cache.active_match(&page), Some(0), "the search finds the document");
    cache.go_to_match(&page, 1);
    assert_eq!(cache.active_match(&page), Some(1), "Enter moves to the next match");
    cache.go_to_match(&page, -1);
    assert_eq!(cache.active_match(&page), Some(0), "Shift+Enter moves back");
}
#[test]
fn the_current_chapter_is_the_last_heading_above_the_viewport() {
    use super::markdown::chapter_index;
    let ys = [10.0, 50.0, 90.0];
    // Before anything has scrolled the document title is the chapter, not "none".
    assert_eq!(chapter_index(&ys, 0.0), Some(0));
    assert_eq!(chapter_index(&ys, 49.0), Some(0));
    // Crossing a heading switches the mark exactly at its position.
    assert_eq!(chapter_index(&ys, 50.0), Some(1));
    assert_eq!(chapter_index(&ys, 89.0), Some(1));
    assert_eq!(chapter_index(&ys, 90.0), Some(2));
    assert_eq!(chapter_index(&ys, 10_000.0), Some(2), "the last chapter sticks");
    // A heading whose position is not known yet can never be current.
    assert_eq!(chapter_index(&[f32::MAX, 40.0], 60.0), Some(1));
    assert_eq!(chapter_index(&[], 0.0), None);
}
