//! The 视图 menu: ways of looking at the file, and the two window toggles.
//!
//! Split out of `menu.rs`, which sits on its line budget; the appearance controls (主题, 亮度)
//! and the window toggles (全屏, 永远置顶) grew this one past it.
//!
//! Neither window toggle is a setting: a relaunch comes back windowed and not always on top,
//! because a window that reappears over everything, with no visible reason for it, is a
//! surprise rather than a remembered preference.

use crate::app::icons::Glyph;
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
        if Self::menu_row_icon(ui, Some(Glyph::Typography), "排版…", "") {
            self.show_typography = true;
            ui.close();
        }
        if Self::menu_row_icon(ui, Some(Glyph::Outline), "符号大纲", "") {
            self.toggle_outline();
            ui.close();
        }
        // A message that scrolled away is not lost: the log keeps the last fifty.
        if Self::menu_row_icon(ui, Some(Glyph::History), "消息历史", "") {
            self.notices.open = !self.notices.open;
            ui.close();
        }
        let wrap = if self.body_wrap() { "关闭自动换行" } else { "自动换行" };
        if Self::menu_row_icon(ui, Some(Glyph::Wrap), wrap, "") {
            *action = Some(Action::Wrap);
            ui.close();
        }
        // A Markdown document has two sides with names of their own; every other file has one
        // side, so the submenu is only there when it means something.
        if self.is_markdown() {
            Self::menu_submenu(ui, Some(Glyph::Typography), "Markdown", |ui| {
                let rendered = self.markdown_rendered();
                for (label, wanted) in [("语法", false), ("已编排", true)] {
                    let mark = if wanted == rendered { "●" } else { "" };
                    if Self::menu_row_icon(ui, None, label, mark) {
                        self.set_markdown_side(wanted);
                        ui.close();
                    }
                }
                // The library page is prettier; this one can be clicked, and a click lands on a
                // source byte. The choice is the reader's because the typography is better there.
                let mark = if self.settings.markdown_page { "●" } else { "" };
                if Self::menu_row_icon(ui, None, "可编辑页面", mark) {
                    self.settings.markdown_page = !self.settings.markdown_page;
                    self.settings.save();
                    ui.close();
                }
            });
        }
        // Folding hides a block's body; the folded row says how many lines went.
        if Self::menu_row_icon(ui, Some(Glyph::Fold), "折叠 / 展开当前块", "") {
            self.fold_at_caret();
            ui.close();
        }
        if Self::menu_row_icon(ui, Some(Glyph::Unfold), "展开全部", "") {
            self.unfold_all();
            ui.close();
        }
        // On by default; turning it off cancels a read already in flight, because the reader
        // has just said they do not want the whole file.
        let auto = if self.settings.auto_load_large { "开" } else { "关" };
        if Self::menu_row_icon(ui, Some(Glyph::LargeFile), "大文件自动载入", auto) {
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
        Self::menu_submenu(ui, Some(Glyph::Theme), "主题", |ui| {
            // One list, one answer: the three modes and every pack are the same kind of thing to
            // the reader, so a pack is not a tint applied *to* a mode but an alternative to it.
            let mut choice = theme::Choice::from_settings(&self.settings);
            let mut picked = false;
            // One family: 跟随系统 only picks light or dark *for* the reader, the palettes
            // themselves all come from the Material set, so it is not offered as a topic of its
            // own next to them.
            let modes = [("system", "跟随系统")];
            for (mode, label) in modes {
                let chosen = choice.pack.is_none() && choice.theme == mode;
                let mark = if chosen { "●" } else { "" };
                if Self::menu_row_icon(ui, None, label, mark) {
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
            // Brightness is not here: a menu closes on any click inside it, so a stepper that
            // needs two presses cannot live in one. It is the first control in 排版… instead.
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
            }
        });
        // The key map is a choice, not a hidden setting: 常规 types as it always did, Helix
        // gives the keys to the translator. Ctrl+S, Ctrl+F and the rest keep working either way.
        Self::menu_submenu(ui, Some(Glyph::Keyboard), "键位", |ui| {
            let helix = self.settings.key_mode == crate::settings::KeyMode::Helix;
            for (wanted, label) in [(false, "常规"), (true, "Helix")] {
                let mark = if wanted == helix { "●" } else { "" };
                if Self::menu_row_icon(ui, None, label, mark) {
                    self.settings.key_mode = if wanted {
                        crate::settings::KeyMode::Helix
                    } else {
                        crate::settings::KeyMode::Normal
                    };
                    self.settings.save();
                    self.notice_info(
                        if wanted {
                            "键位：Helix（i 插入，Esc 回普通）"
                        } else {
                            "键位：常规"
                        }
                        .to_owned(),
                    );
                }
            }
        });
        if Self::menu_row_icon(ui, Some(Glyph::Sidebar), "侧边栏", "Ctrl+B") {
            if self.sidebar.is_some() {
                self.sidebar_open = !self.sidebar_open;
                self.persist();
            } else {
                *action = Some(Action::OpenFolder);
            }
            ui.close();
        }
        // Which quick tools stand in the middle of the bar. A tick in the icon slot is the whole
        // affordance: a menu row closes on the press, so one press per tool is what there is.
        Self::menu_submenu(ui, Some(Glyph::Check), "工具栏", |ui| {
            for tool in crate::app::toolbar::Tool::ALL {
                let on = self.settings.tools.iter().any(|name| name == tool.name());
                let glyph = on.then_some(Glyph::Check);
                if Self::menu_row_icon(ui, glyph, tool.label(), tool.shortcut()) {
                    let name = tool.name().to_owned();
                    if on {
                        self.settings.tools.retain(|kept| *kept != name);
                    } else {
                        self.settings.tools.push(name);
                    }
                    self.settings.save();
                }
            }
            ui.separator();
            if Self::menu_row(ui, "全部隐藏", "") {
                self.settings.tools.clear();
                self.settings.save();
            }
        });
        ui.separator();
        let fullscreen = ui.input(|input| input.viewport().fullscreen).unwrap_or(false);
        if Self::menu_row_icon(
            ui,
            Some(Glyph::Fullscreen),
            "全屏",
            if fullscreen { "开" } else { "关" },
        ) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
            ui.close();
        }
        let on_top = ALWAYS_ON_TOP.load(Ordering::Relaxed);
        if Self::menu_row_icon(ui, Some(Glyph::Pin), "永远置顶", if on_top { "开" } else { "关" })
        {
            ALWAYS_ON_TOP.store(!on_top, Ordering::Relaxed);
            let level =
                if on_top { egui::WindowLevel::Normal } else { egui::WindowLevel::AlwaysOnTop };
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            ui.close();
        }
    }
}
