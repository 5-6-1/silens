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
        ui.set_width(Self::MENU_W);
        if Self::menu_row_icon(ui, Some(Glyph::Typography), "排版…", "") {
            self.typography_backup = Some(self.config_values.clone());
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
        if Self::menu_row_icon(ui, Some(tick(Glyph::Wrap, self.body_wrap())), "自动换行", "") {
            *action = Some(Action::Wrap);
            ui.close();
        }
        // The source beside the page it renders, in the same column the outline uses. Said the
        // same way `--cmd compare` says it, so the menu and the command never disagree.
        if Self::menu_row_icon(ui, Some(tick(Glyph::Compare, self.settings.compare)), "对照", "")
        {
            let companion = CONFIGURES[self.resolved_config()].companion();
            self.settings.compare = !self.settings.compare;
            self.settings.save();
            let said = if self.settings.compare { companion.said() } else { "" };
            let state = if self.settings.compare { "对照已开" } else { "对照已关" };
            self.notice_info(format!("{state}{said}"));
            ui.close();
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
        let auto = self.settings.auto_load_large;
        if Self::menu_row_icon(ui, Some(tick(Glyph::LargeFile, auto)), "大文件自动载入", "")
        {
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
        let showing = self.sidebar.is_some() && self.sidebar_open;
        if Self::menu_row_icon(ui, Some(tick(Glyph::Sidebar, showing)), "侧边栏", "Ctrl+B") {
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
        if Self::menu_row_icon(ui, Some(tick(Glyph::Fullscreen, fullscreen)), "全屏", "") {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
            ui.close();
        }
        let on_top = ALWAYS_ON_TOP.load(Ordering::Relaxed);
        if Self::menu_row_icon(ui, Some(tick(Glyph::Pin, on_top)), "永远置顶", "") {
            ALWAYS_ON_TOP.store(!on_top, Ordering::Relaxed);
            let level =
                if on_top { egui::WindowLevel::Normal } else { egui::WindowLevel::AlwaysOnTop };
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            ui.close();
        }
    }
}
