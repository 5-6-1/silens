//! The quick tools in the middle of the menu bar.
//!
//! The middle of the bar was empty, and it is the one strip that is always on screen and never
//! scrolls away, so it is where a handful of one-press commands belong. Which ones is the
//! reader's choice (`tools = save, undo, find` in the settings file, or the 视图 menu), and an
//! unknown name is simply not drawn — a settings file shared with a later build must not break.
//!
//! The row stays short on purpose: every icon is a promise that the command is worth its width,
//! so a tool only exists here when it has an `Action` behind it and a key in the menus.

use super::icons::Glyph;
use crate::*;

/// One tool the reader can put in the bar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tool {
    Save,
    Undo,
    Redo,
    Find,
    Goto,
}

impl Tool {
    /// Every tool, in the order the 视图 menu lists them.
    pub(crate) const ALL: [Self; 5] = [Self::Save, Self::Undo, Self::Redo, Self::Find, Self::Goto];

    /// The name the settings file uses.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Save => "save",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Find => "find",
            Self::Goto => "goto",
        }
    }

    /// What the row is called in the menu.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Save => "保存",
            Self::Undo => "撤销",
            Self::Redo => "重做",
            Self::Find => "查找",
            Self::Goto => "跳行",
        }
    }

    /// The chord the menu row already shows, so the bar and the menu cannot disagree.
    pub(crate) fn shortcut(self) -> &'static str {
        match self {
            Self::Save => "Ctrl+S",
            Self::Undo => "Ctrl+Z",
            Self::Redo => "Ctrl+Shift+Z",
            Self::Find => "Ctrl+F",
            Self::Goto => "Ctrl+G / F4",
        }
    }

    pub(crate) fn glyph(self) -> Glyph {
        match self {
            Self::Save => Glyph::Save,
            Self::Undo => Glyph::Undo,
            Self::Redo => Glyph::Redo,
            Self::Find => Glyph::Find,
            Self::Goto => Glyph::Goto,
        }
    }

    /// The action a press runs: the same one the menu row runs.
    pub(crate) fn action(self) -> Action {
        match self {
            Self::Save => Action::Save,
            Self::Undo => Action::Undo,
            Self::Redo => Action::Redo,
            Self::Find => Action::Find,
            Self::Goto => Action::Goto,
        }
    }

    pub(crate) fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.name() == name)
    }
}

/// One button: a chip on hover, the glyph otherwise, and the shortcut as its tooltip.
fn button(ui: &mut egui::Ui, tool: Tool, action: &mut Option<Action>) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
    if response.hovered() {
        theme::paint_chip(ui.painter(), rect, theme::hover());
    }
    super::icons::paint(
        ui.painter(),
        super::icons::slot(rect, 4.0),
        tool.glyph(),
        if response.hovered() { theme::text() } else { theme::text2() },
    );
    if response.on_hover_text(format!("{}（{}）", tool.label(), tool.shortcut())).clicked() {
        *action = Some(tool.action());
    }
}

/// Draw the bar for the given names, in order; a name this build does not know is skipped.
pub(crate) fn bar(ui: &mut egui::Ui, names: &[String], action: &mut Option<Action>) {
    let tools = names.iter().filter_map(|name| Tool::parse(name)).collect::<Vec<_>>();
    if tools.is_empty() {
        return;
    }
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for tool in tools {
            button(ui, tool, action);
        }
    });
}
