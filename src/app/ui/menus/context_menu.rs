//! The right-click menu on the text.
//!
//! It offers what the menu bar and the keyboard already own, in the order a reader expects: undo
//! and redo, the clipboard, select all, folding, save, close. Nothing here is a new capability —
//! the items pick an [`crate::Action`], which is the same vocabulary the menu bar uses, so the two
//! can never disagree about what “fold this block” means.
//!
//! Paste is here too: egui delivers Ctrl+V as an event carrying the clipboard text, but a menu row
//! has no such event to read, so it asks the clipboard itself (`arboard`, text only).

use super::icons::{self, Glyph};
use crate::Action;

#[path = "context_menu_lsp.rs"]
mod lsp;
use lsp::{SEMANTIC, semantic_state};
pub(crate) use lsp::{SemanticMenu, publish};

/// The card's inner width.
///
/// Chosen, not measured: two thirds of the former 236-point card. The popup's own margins add
/// sixteen points, so the visible card is about 168 points wide.
const CONTEXT_W: f32 = 152.0;

/// The rows, in order. `None` is a separator; a row is label, the keys it shows, what it does.
///
/// One table, for the same reason the tool table is one: a label that says Ctrl+Shift+Z while the
/// keymap parses something else is a lie a reader only discovers by pressing it.
pub(crate) const ITEMS: &[Option<(Glyph, &str, &str, Action)>] = &[
    Some((Glyph::Undo, "menu-undo", "Ctrl+Z", Action::Undo)),
    Some((Glyph::Redo, "menu-redo", "Ctrl+Shift+Z", Action::Redo)),
    None,
    Some((Glyph::Copy, "menu-copy", "Ctrl+C", Action::Copy)),
    Some((Glyph::Cut, "menu-cut", "Ctrl+X", Action::Cut)),
    Some((Glyph::Paste, "menu-paste", "Ctrl+V", Action::Paste)),
    None,
    Some((Glyph::SelectAll, "menu-select-all", "Ctrl+A", Action::SelectAll)),
    None,
    Some((Glyph::Fold, "menu-fold-block", "", Action::FoldBlock)),
    Some((Glyph::Unfold, "menu-unfold-all", "", Action::UnfoldAll)),
    None,
    Some((Glyph::Save, "menu-save", "Ctrl+S", Action::Save)),
    Some((Glyph::Close, "menu-close-tab", "Ctrl+W", Action::CloseTab)),
];

/// Show the menu when the reader right-clicks the text; answer with what they picked.
///
/// It is attached to the widget that already owns the text rather than to one of its own: a
/// second widget over the same rectangle takes the primary clicks away from the first, and the
/// caret stops moving — which is exactly what happened when this had a widget of its own.
pub(crate) fn attach(response: &egui::Response) -> Option<Action> {
    let semantic = semantic_state(&response.ctx);
    let mut action = None;
    response.context_menu(|ui| action = body_with(ui, semantic));
    action
}

/// Draw the rows and answer with the one that was clicked.
#[cfg(test)]
pub(crate) fn body(ui: &mut egui::Ui) -> Option<Action> {
    rows(ui).0
}

fn body_with(ui: &mut egui::Ui, semantic: SemanticMenu) -> Option<Action> {
    rows_with(ui, semantic).0
}

/// Draw the rows, answering the click and saying where each row landed.
///
/// The rectangles are what a test needs to click a row: the menu is drawn by egui in a layer of its
/// own, so nothing outside knows the buttons' positions otherwise.
#[cfg(test)]
pub(crate) fn rows(ui: &mut egui::Ui) -> (Option<Action>, Vec<(Action, egui::Rect)>) {
    rows_with(ui, SemanticMenu::default())
}

fn rows_with(
    ui: &mut egui::Ui, semantic: SemanticMenu,
) -> (Option<Action>, Vec<(Action, egui::Rect)>) {
    let mut action = None;
    let mut drawn = Vec::new();
    // The popup sizes itself to its widest row, and a row that asks for `available_width` in a
    // popup that has not been sized yet gets the whole window — 860 px of card around four short
    // words. The card's width is a decision, not a measurement.
    ui.set_width(CONTEXT_W);
    if semantic.ready {
        for &(glyph, label, keys, wanted) in SEMANTIC {
            let label = if wanted == Action::LspFormat && semantic.has_selection {
                "menu-lsp-format-selection"
            } else if wanted == Action::LspFormat {
                "menu-lsp-format-document"
            } else {
                label
            };
            let response = button(ui, glyph, &crate::i18n::t(label), keys);
            drawn.push((wanted, response.rect));
            if response.clicked() {
                action = Some(wanted);
                ui.close();
            }
        }
        if !drawn.is_empty() {
            ui.separator();
        }
    }
    for item in ITEMS {
        match item {
            None => {
                ui.separator();
            }
            Some((glyph, label, keys, wanted)) => {
                let response = button(ui, *glyph, &crate::i18n::t(label), keys);
                drawn.push((*wanted, response.rect));
                if response.clicked() {
                    action = Some(*wanted);
                    ui.close();
                }
            }
        }
    }
    (action, drawn)
}

/// One menu row: the icon, the label, its keys at the right, the way a menu reads.
///
/// Drawn rather than built from `Button` for the one reason the icon needs: a button cannot hold a
/// shape, and an icon is what makes the list scannable.
fn button(ui: &mut egui::Ui, glyph: Glyph, label: &str, keys: &str) -> egui::Response {
    let width = CONTEXT_W;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 24.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            crate::theme::paint_chip(ui.painter(), rect, crate::theme::hover());
        }
        icons::paint(ui.painter(), icons::slot(rect, 6.0), glyph, crate::theme::text2());
        ui.painter().text(
            egui::pos2(rect.left() + 30.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            super::menu_row::fitted_label(
                ui,
                label,
                12.5,
                width
                    - 30.0
                    - 10.0
                    - if keys.is_empty() {
                        0.0
                    } else {
                        12.0 + ui
                            .painter()
                            .layout_no_wrap(
                                keys.to_owned(),
                                egui::FontId::proportional(11.5),
                                crate::theme::text3(),
                            )
                            .size()
                            .x
                    },
            ),
            egui::FontId::proportional(12.5),
            crate::theme::text(),
        );
        if !keys.is_empty() {
            ui.painter().text(
                egui::pos2(rect.right() - 10.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                keys,
                egui::FontId::proportional(11.5),
                crate::theme::text3(),
            );
        }
    }
    response
}

impl crate::App {
    /// Copy the selection, and cut it when asked and allowed.
    ///
    /// Copying is reading, so it works in a read-only view; cutting changes the document, so it
    /// obeys the same rule as the keyboard.
    pub(crate) fn copy_selection(&mut self, ctx: &egui::Context, cut: bool) {
        let allowed = cut && self.editable();
        let active = self.active;
        let Some(text) = (|| {
            let state = self.state.get_mut(active)?;
            let doc = state.edit.editor.as_mut()?;
            let text = doc.selected_text()?;
            if allowed && let Some((from, to)) = doc.selection() {
                let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(from, to, "")]);
            }
            Some(text)
        })() else {
            return;
        };
        ctx.copy_text(text);
        if allowed {
            if let Some(state) = self.state.get_mut(active) {
                state.edit.dirty = true;
                state.view.edit_pending = true;
            }
            self.refresh_instance();
        }
    }

    /// Paste what the clipboard holds, at the caret.
    ///
    /// The keyboard path reaches the same edit through egui's paste event; this is the way in
    /// for the menu, which has no event to read.
    pub(crate) fn paste_from_clipboard(&mut self) {
        let Ok(mut clipboard) = arboard::Clipboard::new() else {
            return;
        };
        let Ok(text) = clipboard.get_text() else {
            return;
        };
        self.paste_text(&text);
    }

    /// Put `text` where the caret is, replacing the selection, the way typing does.
    pub(crate) fn paste_text(&mut self, text: &str) {
        if text.is_empty() || !self.editable() {
            return;
        }
        let active = self.active;
        let Some(state) = self.state.get_mut(active) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        if doc.mapped_arc().is_some() {
            // A mapped body is painted straight from the file: it has nowhere to put an edit.
            return;
        }
        let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.caret()));
        let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(from, to, text)]);
        state.edit.dirty = true;
        state.view.edit_pending = true;
        self.refresh_instance();
    }
}

#[cfg(test)]
#[path = "context_menu_tests.rs"]
mod tests;
