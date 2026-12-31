//! A row too long to index: the page gives up wrapping and says which row it is.

use egui::{Context, RawInput};

use crate::app::doc::Doc;
use crate::app::viewer::{self, ViewSettings};
use crate::app::viewer_cache::RowCache;

#[test]
fn a_row_past_the_cap_leaves_the_page_unwrapped_and_says_which_row() {
    // The index cannot cover a row longer than `LINE_CAP`, so the frame reports the row instead
    // of painting a page that ends mid-row.
    let ctx = Context::default();
    let mut doc = Doc::new(format!("{}\n尾行\n", "a".repeat(crate::app::wrap_map::LINE_CAP + 1)));
    let mut rows = RowCache::default();
    let mut followed = usize::MAX;
    let mut wrap_cache = None;
    let mut look = crate::configure::scroll_look::Look::default();
    let mut wrap_width = 0.0;
    let mut long_row = None;
    let _ = crate::test_frame::run(&ctx, RawInput::default(), |ui| {
        let settings = &mut ViewSettings {
            session: None,
            font_size: 13.0,
            font: egui::FontId::monospace(13.0),
            palette: crate::theme::active(),
            offset: 0.0,
            x_offset: 0.0,
            look: &mut look,
            editable: true,
            caret: true,
            gutter: true,
            highlight: None,
            matches: &[],
            current_match: 0,
            rows: &mut rows,
            block_enter: false,
            indent: None,
            woken: None,
            followed: &mut followed,
            row_width: None,
            brackets: None,
            complete: None,
            symbols: &[],
            keywords: "",
            diagnostics: &[],
            inlays: &[],
            wrap_enabled: true,
            wrap_cache: &mut wrap_cache,
            wrap_width: &mut wrap_width,
            wrap_pin: None,
            folds: None,
            syntax: None,
            wrap_measured_elsewhere: false,
        };
        let outcome = viewer::view(ui, &mut doc, 0, settings);
        long_row = outcome.long_row;
        assert!(settings.wrap().is_none(), "a truncated index is not a wrap");
    });
    assert_eq!(long_row, Some(0), "the first row is the one that could not be covered");
}
