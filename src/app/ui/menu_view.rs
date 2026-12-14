//! The 视图 menu: ways of looking at the file, and the one window toggle that belongs here.
//!
//! Split out of `menu.rs`, which sits on its line budget; the appearance controls (主题, 亮度)
//! grew this one past it.
//!
//! 永远置顶 is not a setting: a relaunch comes back not always on top, because a window that
//! reappears over everything, with no visible reason for it, is a surprise rather than a
//! remembered preference. 侧边栏, 工具栏 and 全屏 used to sit here too and do not any more: the
//! first two are window furniture with their own doors (目录 in the bar, the bar itself), and
//! 全屏 belongs to the window title bar rather than to a file.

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
        ui.set_min_width(Self::MENU_W);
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
        let (dim, bright) = (theme::BRIGHTNESS_MIN as f32, theme::BRIGHTNESS_MAX as f32);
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
        // One language for the whole window: it sits with the other window-wide choices, not
        // among the per-suffix ones in the configuration popup. Hidden until the catalogue covers
        // every drawn string (see `i18n::READY`), because half a translation is worse than one.
        if i18n::READY {
            // The row names its answer, the way 字体 does: the question and the current answer in
            // one line, so the submenu need not be opened to know.
            let language = match i18n::Locale::from_code(&self.settings.lang) {
                Some(locale) if self.settings.lang != "auto" => locale.name().to_owned(),
                _ => i18n::t("view-language-auto"),
            };
            // The answer goes in the grey column rather than into the label: `界面语言 (简体中文)`
            // was the one row in the menu with nothing on its right, and the label alone was
            // wider than every other row in the popup.
            Self::menu_submenu(
                ui,
                Some(Glyph::Language),
                &i18n::t("view-language"),
                &language,
                |ui| {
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
                        self.persist();
                        ui.close();
                    }
                    ui.separator();
                    for &locale in i18n::ALL {
                        let on =
                            !auto && i18n::Locale::from_code(&self.settings.lang) == Some(locale);
                        if Self::menu_row_icon(ui, on.then_some(Glyph::Check), locale.name(), "") {
                            self.settings.lang = locale.code().to_owned();
                            i18n::set_locale(locale);
                            self.fonts_dirty = true;
                            self.persist();
                            ui.close();
                        }
                    }
                },
            );
        }
        // A message that scrolled away is not lost: the log keeps the last fifty.
        if Self::menu_row_icon(ui, Some(Glyph::History), &i18n::t("view-history"), "") {
            self.notices.open = !self.notices.open;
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
        // On by default; turning it off cancels a read already in flight, because the reader
        // has just said they do not want the whole file.
        let auto = self.settings.auto_load_large;
        if Self::menu_row_icon(
            ui,
            Some(tick(Glyph::LargeFile, auto)),
            &i18n::t("view-large-file"),
            "",
        ) {
            self.settings.auto_load_large = !self.settings.auto_load_large;
            if !self.settings.auto_load_large {
                self.loads.clear();
                for state in &mut self.state {
                    state.view.pending_load = None;
                }
            } else {
                // Turning it on applies to what is on screen now, not only to the next file
                // opened.
                self.want_load(self.active);
            }
            self.settings.save();
            ui.close();
        }
        // Appearance: the mode, a theme pack if the reader put one in the folder, and one
        // honest intensity control on top of either. A pack is a tint over the built-in
        // palette, so it never has to describe every colour to be usable.
        Self::menu_submenu(ui, Some(Glyph::Theme), &i18n::t("view-theme"), "", |ui| {
            // One list, one answer: the three modes and every pack are the same kind of thing to
            // the reader, so a pack is not a tint applied *to* a mode but an alternative to it.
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
                // A pack carries its own idea of light or dark; picking a dark pack while the
                // mode still says 跟随系统 would tint a light page with dark colours, which is
                // how a pack looks broken.
                if let Some(name) = choice.pack.as_deref() {
                    choice.theme =
                        if theme::pack_is_dark(name) { "dark" } else { "light" }.to_owned();
                }
                self.settings.theme = choice.theme.clone();
                self.settings.theme_name = choice.pack.clone();
                self.settings.brightness = choice.brightness;
                self.settings.save();
                theme::use_choice(ui.ctx(), &choice);
                self.render = None;
                // The popup stays open for its steppers, so a choice has to close it itself.
                egui::Popup::close_all(ui.ctx());
            }
        });
        // The key map is a choice, not a hidden setting: 常规 types as it always did, Helix
        // gives the keys to the translator. Ctrl+S, Ctrl+F and the rest keep working either way.
        Self::menu_submenu(ui, Some(Glyph::Keyboard), &i18n::t("view-keymode"), "", |ui| {
            let helix = self.settings.key_mode == crate::settings::KeyMode::Helix;
            for (wanted, label) in
                [(false, i18n::t("view-keymode-normal")), (true, "Helix".to_owned())]
            {
                let mark = if wanted == helix { "●" } else { "" };
                if Self::menu_row_icon(ui, None, &label, mark) {
                    self.settings.key_mode = if wanted {
                        crate::settings::KeyMode::Helix
                    } else {
                        crate::settings::KeyMode::Normal
                    };
                    self.settings.save();
                    self.notice_info(if wanted {
                        i18n::t("view-keymode-helix-hint")
                    } else {
                        i18n::t("view-keymode-normal-hint")
                    });
                    egui::Popup::close_all(ui.ctx());
                }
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
