//! Layout bounds and navigation targets for the language-services panel.

use std::path::PathBuf;

const PANEL_WIDTH: f32 = 560.0;
const PANEL_MARGIN: f32 = 48.0;
const PANEL_TOP: f32 = 96.0;
const FIXED_CHROME: f32 = 640.0;

pub(super) enum Jump {
    Current(usize, usize),
    Related(Option<PathBuf>, usize, usize),
}

/// Keep the panel inside the window so its controls and shortcut footer stay reachable.
pub(super) fn limits(screen: &egui::Rect) -> (f32, f32) {
    let width = (screen.width() - PANEL_MARGIN).clamp(240.0, PANEL_WIDTH);
    let height = (screen.height() - PANEL_TOP - 16.0).max(240.0);
    (width, height)
}

/// The list is the only scroller. Leave enough room for the fixed header and shortcut footer.
pub(super) fn diagnostics_height(max_height: f32) -> f32 {
    (max_height - FIXED_CHROME).clamp(120.0, 300.0)
}
