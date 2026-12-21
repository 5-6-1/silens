//! The 视图 menu: only ways of looking at the file and the window toggle that belongs here.
//!
//! Preferences moved to the settings page. The menu was their second home: a theme, language,
//! brightness, size, wrap, keymap and large-file switch all lived in both places, so two surfaces
//! wrote the same file. 永远置顶 is not a setting: a relaunch comes back not always on top,
//! because a window that reappears over everything, with no visible reason for it, is a surprise
//! rather than a remembered preference.

use crate::app::icons::Glyph;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::*;

/// 永远置顶, as last asked for.
///
/// `ViewportInfo` reports `fullscreen` back but never the window level, so the request itself
/// is the only record of it that this side of the window can read.
static ALWAYS_ON_TOP: AtomicBool = AtomicBool::new(false);

/// A toggle's icon slot: a tick while it is on, its own icon while it is off.
fn tick(glyph: Glyph, on: bool) -> Glyph {
    if on { Glyph::Check } else { glyph }
}

impl App {
    /// The rows of the 视图 menu; it no longer dispatches window actions.
    pub(crate) fn view_menu(&mut self, ui: &mut egui::Ui, _action: &mut Option<Action>) {
        ui.set_min_width(Self::MENU_W);
        // The font sheet stays one press away: it is a specimen picker, not a second place to
        // edit a number.
        let family = self.family_label();
        if Self::menu_row_icon(ui, Some(Glyph::Typography), &i18n::t("view-font"), &family) {
            self.show_font_sheet = true;
            ui.close();
        }
        if Self::menu_row_icon(ui, Some(Glyph::Outline), &i18n::t("view-outline"), "") {
            self.toggle_outline();
            ui.close();
        }
        // A message that scrolled away is not lost: the log keeps the last fifty.
        if Self::menu_row_icon(ui, Some(Glyph::History), &i18n::t("view-history"), "") {
            self.notices.open = !self.notices.open;
            ui.close();
        }
        // Folding hides a block's body; the folded row says how many lines went.
        if Self::menu_row_icon(ui, Some(Glyph::Fold), &i18n::t("view-fold"), "") {
            self.fold_at_caret();
            ui.close();
        }
        if Self::menu_row_icon(ui, Some(Glyph::Unfold), &i18n::t("view-unfold-all"), "") {
            self.unfold_all();
            ui.close();
        }
        let on_top = ALWAYS_ON_TOP.load(Ordering::Relaxed);
        if Self::menu_row_icon(ui, Some(tick(Glyph::Pin, on_top)), &i18n::t("view-on-top"), "") {
            ALWAYS_ON_TOP.store(!on_top, Ordering::Relaxed);
            let level =
                if on_top { egui::WindowLevel::Normal } else { egui::WindowLevel::AlwaysOnTop };
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            ui.close();
        }
    }
}
