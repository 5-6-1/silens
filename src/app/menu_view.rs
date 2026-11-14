//! The 视图 menu: ways of looking at the file, and the two window toggles.
//!
//! Split out of `menu.rs`, which sits on its line budget; the appearance controls (主题, 亮度)
//! and the window toggles (全屏, 永远置顶) grew this one past it.
//!
//! Neither window toggle is a setting: a relaunch comes back windowed and not always on top,
//! because a window that reappears over everything, with no visible reason for it, is a
//! surprise rather than a remembered preference.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::*;

/// 永远置顶, as last asked for.
///
/// `ViewportInfo` reports `fullscreen` back but never the window level, so the request itself
/// is the only record of it that this side of the window can read.
static ALWAYS_ON_TOP: AtomicBool = AtomicBool::new(false);

impl App {
    /// The rows of the 视图 menu; `action` carries the ones the menu bar dispatches.
    pub(crate) fn view_menu(&mut self, ui: &mut egui::Ui, action: &mut Option<Action>) {
        ui.set_width(Self::MENU_W);
        if Self::menu_row(ui, "排版…", "") {
            self.show_typography = true;
            ui.close();
        }
        // The face list used to be three clicks deep (排版 → 系统字体 → 选择字体…), and the
        // family switch was its only door. One row that opens the list itself is the fix.
        if Self::menu_row(ui, "字体…", "") {
            self.show_typography = true;
            self.show_font_picker = true;
            self.font_query.clear();
            ui.close();
        }
        if Self::menu_row(ui, "符号大纲", "") {
            self.toggle_outline();
            ui.close();
        }
        // A message that scrolled away is not lost: the log keeps the last fifty.
        if Self::menu_row(ui, "消息历史", "") {
            self.notices.open = !self.notices.open;
            ui.close();
        }
        let wrap = if self.body_wrap() { "关闭自动换行" } else { "自动换行" };
        if Self::menu_row(ui, wrap, "") {
            *action = Some(Action::Wrap);
            ui.close();
        }
        // Folding hides a block's body; the folded row says how many lines went.
        if Self::menu_row(ui, "折叠 / 展开当前块", "") {
            self.fold_at_caret();
            ui.close();
        }
        if Self::menu_row(ui, "展开全部", "") {
            self.unfold_all();
            ui.close();
        }
        // On by default; turning it off cancels a read already in flight, because the reader
        // has just said they do not want the whole file.
        let auto = if self.settings.auto_load_large { "开" } else { "关" };
        if Self::menu_row(ui, "大文件自动载入", auto) {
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
        ui.menu_button("主题", |ui| {
            ui.set_width(Self::MENU_W);
            let mut choice = theme::Choice::from_settings(&self.settings);
            let mut picked = false;
            for (mode, label) in [("system", "跟随系统"), ("light", "浅色"), ("dark", "深色")]
            {
                let mark = if choice.theme == mode { "●" } else { "" };
                if Self::menu_row(ui, label, mark) {
                    choice.theme = mode.to_owned();
                    picked = true;
                }
            }
            let packs = theme::pack_names();
            if !packs.is_empty() {
                ui.separator();
                let mark = if choice.pack.is_none() { "●" } else { "" };
                if Self::menu_row(ui, "内置配色", mark) {
                    choice.pack = None;
                    picked = true;
                }
                for name in packs {
                    let mark =
                        if choice.pack.as_deref() == Some(name.as_str()) { "●" } else { "" };
                    if Self::menu_row(ui, &name, mark) {
                        choice.pack = Some(name);
                        picked = true;
                    }
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("亮度").size(12.0));
                let mut value = choice.brightness as f32;
                let bounds = (theme::BRIGHTNESS_MIN as f32, theme::BRIGHTNESS_MAX as f32);
                if Self::stepper(ui, &mut value, bounds.0, bounds.1) {
                    choice.brightness = value.round() as i32;
                    picked = true;
                }
            });
            if picked {
                self.settings.theme = choice.theme.clone();
                self.settings.theme_name = choice.pack.clone();
                self.settings.brightness = choice.brightness;
                self.settings.save();
                theme::use_choice(ui.ctx(), &choice);
                self.render = None;
            }
        });
        if Self::menu_row(ui, "侧边栏", "Ctrl+B") {
            if self.sidebar.is_some() {
                self.sidebar_open = !self.sidebar_open;
                self.persist();
            } else {
                *action = Some(Action::OpenFolder);
            }
            ui.close();
        }
        ui.separator();
        let fullscreen = ui.input(|input| input.viewport().fullscreen).unwrap_or(false);
        if Self::menu_row(ui, "全屏", if fullscreen { "开" } else { "关" }) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
            ui.close();
        }
        let on_top = ALWAYS_ON_TOP.load(Ordering::Relaxed);
        if Self::menu_row(ui, "永远置顶", if on_top { "开" } else { "关" }) {
            ALWAYS_ON_TOP.store(!on_top, Ordering::Relaxed);
            let level =
                if on_top { egui::WindowLevel::Normal } else { egui::WindowLevel::AlwaysOnTop };
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            ui.close();
        }
    }
}
