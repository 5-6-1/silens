//! The 视图 menu: immediately applied ways of looking at the file, remembered in `view.conf`.
//!
//! 永远置顶 is not a setting: a relaunch comes back not always on top, because a window that
//! reappears over everything, with no visible reason for it, is a surprise rather than a
//! remembered preference. Long-lived habits, per-file settings and key bindings stay on the
//! settings page; the choices here take effect on the press and never edit its draft.

use crate::app::icons::Glyph;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::*;

/// 永远置顶, as last asked for.
///
/// `ViewportInfo` reports `fullscreen` back but never the window level, so the request itself
/// is the only record of it that this side of the window can read.
static ALWAYS_ON_TOP: AtomicBool = AtomicBool::new(false);

/// A toggle's icon slot: a tick while it is on, its own icon while it is off.
///
/// One popup used to say the same thing three ways — 自动换行 swapped its label for
/// "关闭自动换行", 大文件自动载入 / 全屏 / 永远置顶 wrote 开/关 in the shortcut column, and
/// 侧边栏 said nothing at all, so its state had to be inferred from the page. A tick is the
/// Windows convention, and it is what the 工具栏 submenu already used.
fn tick(glyph: Glyph, on: bool) -> Glyph {
    if on { Glyph::Check } else { glyph }
}

impl App {
    /// The rows of the 视图 menu; `action` carries the ones the menu bar dispatches.
    pub(crate) fn view_menu(&mut self, ui: &mut egui::Ui, action: &mut Option<Action>) {
        // The three things that make a page readable, in the order a reader thinks of them: the
        // face, its size, and how bright the paper is. 字体 names its answer in the grey column
        // and opens the sheet of specimens; the two steppers stay usable because this popup does
        // not close on a press inside it.
        let family = self.family_label();
        if Self::menu_row_icon(ui, Some(Glyph::Typography), &i18n::t("view-font"), &family) {
            self.show_font_sheet = true;
            ui.close();
        }
        let mut size = self.body_size();
        let (smallest, largest) =
            (crate::configure::typography::SIZE_MIN, crate::configure::typography::SIZE_MAX);
        if Self::menu_step_row(
            ui,
            Some(Glyph::Size),
            &i18n::t("view-size"),
            &mut size,
            smallest,
            largest,
        ) {
            self.set_body_size(size);
        }
        let mut brightness = self.settings.brightness as f32;
        let (dim, bright) =
            (crate::theme_brightness::MIN as f32, crate::theme_brightness::MAX as f32);
        if Self::menu_step_row(
            ui,
            Some(Glyph::Brightness),
            &i18n::t("view-brightness"),
            &mut brightness,
            dim,
            bright,
        ) {
            self.set_brightness(brightness.round() as i32, ui.ctx());
        }
        if Self::menu_row_icon(ui, Some(Glyph::Outline), &i18n::t("view-outline"), "") {
            self.toggle_outline();
            ui.close();
        }
        if self.settings_page.open {
            let shown = self.settings_outline_on();
            if Self::menu_row_icon(
                ui,
                Some(tick(Glyph::Outline, shown)),
                &i18n::t("view-settings-outline"),
                "",
            ) {
                self.set_parameter("outline", if shown { 0.0 } else { 1.0 });
                self.persist();
                self.refresh_instance();
                ui.close();
            }
        }
        // One language for the whole window: it sits with the other window-wide choices, not
        // among the per-suffix ones in the configuration popup.
        // The row names its answer, the way 字体 does: the question and the current answer in
        // one line, so the submenu need not be opened to know.
        let language = match i18n::Locale::from_code(&self.settings.lang) {
            Some(locale) if self.settings.lang != "auto" => locale.name().to_owned(),
            _ => i18n::t("view-language-auto"),
        };
        // The answer goes in the grey column rather than into the label: `界面语言 (简体中文)`
        // was the one row in the menu with nothing on its right, and the label alone was
        // wider than every other row in the popup.
        Self::menu_submenu(ui, Some(Glyph::Language), &i18n::t("view-language"), &language, |ui| {
            let auto = self.settings.lang == "auto";
            // A row that is *not* the answer draws nothing in its icon slot: a tick means
            // "this one", so a list where all eleven carry one says nothing at all. That was
            // the bug — the slot was given `Glyph::Check` as its off state, so every row drew
            // a tick whether it was chosen or not.
            if Self::menu_row_icon(
                ui,
                auto.then_some(Glyph::Check),
                &i18n::t("view-language-auto"),
                "",
            ) {
                self.settings.lang = "auto".to_owned();
                i18n::set_locale(i18n::resolve(&self.settings.lang));
                // The CJK face follows the language: a Japanese window needs the Japanese
                // face for its kana, so the stack is rebuilt rather than reused.
                self.fonts_dirty = true;
                self.settings.save_view();
                ui.close();
            }
            ui.separator();
            for &locale in i18n::ALL {
                let on = !auto && i18n::Locale::from_code(&self.settings.lang) == Some(locale);
                if Self::menu_row_icon(ui, on.then_some(Glyph::Check), locale.name(), "") {
                    self.settings.lang = locale.code().to_owned();
                    i18n::set_locale(locale);
                    self.fonts_dirty = true;
                    self.settings.save_view();
                    ui.close();
                }
            }
        });
        // A message that scrolled away is not lost: the log keeps the last fifty.
        if Self::menu_row_icon(ui, Some(Glyph::History), &i18n::t("view-history"), "") {
            self.notices.open = !self.notices.open;
            ui.close();
        }
        // Language services are optional: the row opens the panel, and the panel owns the
        // consent switches. A reader never needs to edit lsp.conf by hand to find them.
        if Self::menu_row_icon(
            ui,
            Some(tick(Glyph::Language, self.lsp.panel_open)),
            &i18n::t("view-language-services"),
            "",
        ) {
            self.lsp.panel_open = !self.lsp.panel_open;
            ui.close();
        }
        if Self::menu_row_icon(
            ui,
            Some(tick(Glyph::Wrap, self.body_wrap())),
            &i18n::t("view-wrap"),
            "",
        ) {
            *action = Some(Action::Wrap);
            ui.close();
        }
        // The source column is not here: whether this page has anything to put beside itself is
        // the page's own answer, so the switch sits among the configuration's own knobs and each
        // file kind keeps its own. `--cmd compare on` still reaches it.
        // Folding hides a block's body; the folded row says how many lines went.
        if Self::menu_row_icon(ui, Some(Glyph::Fold), &i18n::t("view-fold"), "") {
            self.fold_at_caret();
            ui.close();
        }
        if Self::menu_row_icon(ui, Some(Glyph::Unfold), &i18n::t("view-unfold-all"), "") {
            self.unfold_all();
            ui.close();
        }
        // Appearance: the mode, a theme pack if the reader put one in the folder, and one
        // honest intensity control on top of either. A pack is a tint over the built-in
        // palette, so it never has to describe every colour to be usable.
        Self::menu_submenu(ui, Some(Glyph::Theme), &i18n::t("view-theme"), "", |ui| {
            // One list, one answer: picking a mode turns the pack switch off, picking a pack turns
            // it on and records the name the settings page also shows.
            let mut choice = theme::Choice::from_settings(&self.settings);
            let mut picked = false;
            // One family: 跟随系统 only picks light or dark *for* the reader, the palettes
            // themselves all come from the Material set, so it is not offered as a topic of its
            // own next to them.
            let modes = [("system", i18n::t("view-theme-system"))];
            for (mode, label) in modes {
                let chosen = choice.pack.is_none() && choice.theme == mode;
                let mark = if chosen { "●" } else { "" };
                if Self::menu_row_icon(ui, None, &label, mark) {
                    choice.theme = mode.to_owned();
                    choice.pack = None;
                    picked = true;
                }
            }
            let packs = theme::pack_names();
            if !packs.is_empty() {
                ui.separator();
                for name in packs {
                    let chosen = choice.pack.as_deref() == Some(name.as_str());
                    let mark = if chosen { "●" } else { "" };
                    // The family is the only one there is, so repeating "Material" on every row
                    // is noise: the pack's own name is what tells them apart.
                    let label = name.strip_prefix("Material ").unwrap_or(&name);
                    if Self::menu_row_icon(ui, None, label, mark) {
                        choice.pack = Some(name);
                        picked = true;
                    }
                }
            }
            // Brightness is not here: it is a stepper, and two presses of one is what the 视图
            // popup itself provides now, one row below. A list of modes is a list of answers.
            if picked {
                self.settings.theme = choice.theme.clone();
                self.settings.theme_pack = choice.pack.is_some();
                if let Some(pack) = &choice.pack {
                    self.settings.theme_name = pack.clone();
                }
                self.settings.brightness = choice.brightness;
                self.settings.save_view();
                theme::use_choice(ui.ctx(), &choice);
                self.refresh_instance();
                // The popup stays open for its steppers, so a choice has to close it itself.
                egui::Popup::close_all(ui.ctx());
            }
        });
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
