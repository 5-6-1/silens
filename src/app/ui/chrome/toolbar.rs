//! The quick tools in the middle of the menu bar.
//!
//! The middle of the bar was empty, and it is the one strip that is always on screen and never
//! scrolls away, so it is where a handful of one-press commands belong. Which ones is the
//! reader's choice (`tools = goto` in the settings file, or the 视图 menu), and an
//! unknown name is simply not drawn — a settings file shared with a later build must not break.
//!
//! The row stays short on purpose: every icon is a promise that the command is worth its width,
//! so a tool only exists here when it has an `Action` behind it and a key in the menus. Save,
//! undo, redo and find are not among them: they are keys the hand already knows, and a button
//! for each of them only crowded out the ones that are not. Find is the one exception the reader
//! asked for: a bar with a single tool and a "hide all" row underneath is not a bar, it is a menu
//! with one entry, and finding something is the command a hand away from the keyboard reaches for.

use super::icons::Glyph;
use crate::i18n::{self, Val};
use crate::*;

/// One tool the reader can put in the bar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tool {
    Goto,
    Find,
    Wrap,
}

impl Tool {
    /// Every tool, in the order the 视图 menu lists them.
    pub(crate) const ALL: [Self; 3] = [Self::Goto, Self::Find, Self::Wrap];

    /// The name the settings file uses.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Goto => "goto",
            Self::Find => "find",
            Self::Wrap => "wrap",
        }
    }

    /// What the row is called in the menu.
    pub(crate) fn label(self) -> String {
        match self {
            Self::Goto => i18n::t("tool-goto"),
            Self::Find => i18n::t("tool-find"),
            Self::Wrap => i18n::t("tool-wrap"),
        }
    }

    /// The chord the menu row already shows, so the bar and the menu cannot disagree.
    pub(crate) fn shortcut(self) -> &'static str {
        match self {
            Self::Goto => "Ctrl+G / F4",
            Self::Find => "Ctrl+F",
            Self::Wrap => "Alt+Z",
        }
    }

    pub(crate) fn glyph(self) -> Glyph {
        match self {
            Self::Goto => Glyph::Goto,
            Self::Find => Glyph::Find,
            Self::Wrap => Glyph::Wrap,
        }
    }

    /// The action a press runs: the same one the menu row runs.
    pub(crate) fn action(self) -> Action {
        match self {
            Self::Goto => Action::Goto,
            Self::Find => Action::Find,
            Self::Wrap => Action::Wrap,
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
    // An icon button says nothing on its own: the glyph is a shape, not a word. The tooltip is
    // not read out by a screen reader, so the name goes in as the widget's own label.
    let name = i18n::tf(
        "tool-tip",
        &[("name", Val::Str(tool.label())), ("keys", Val::Text(tool.shortcut()))],
    );
    let response = response.on_hover_text(&name);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &name));
    if response.clicked() {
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
