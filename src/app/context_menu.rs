//! The right-click menu on the text.
//!
//! It offers what the menu bar and the keyboard already own, in the order a reader expects: undo
//! and redo, the clipboard, select all, folding, save, close. Nothing here is a new capability —
//! the items pick an [`crate::Action`], which is the same vocabulary the menu bar uses, so the two
//! can never disagree about what "折叠当前块" means.
//!
//! Paste is not here: egui delivers a paste as an event carrying the clipboard text, which only
//! the platform produces when Ctrl+V is pressed. A menu item cannot ask for the clipboard without
//! a second dependency, so the shortcut stays the way to paste.

use crate::Action;

/// Show the menu when the reader right-clicks the text; answer with what they picked.
///
/// It is attached to the widget that already owns the text rather than to one of its own: a
/// second widget over the same rectangle takes the primary clicks away from the first, and the
/// caret stops moving — which is exactly what happened when this had a widget of its own.
pub(crate) fn attach(response: &egui::Response) -> Option<Action> {
    let mut action = None;
    response.context_menu(|ui| {
        if button(ui, "撤销", "Ctrl+Z") {
            action = Some(Action::Undo);
            ui.close();
        }
        if button(ui, "重做", "Ctrl+Shift+Z") {
            action = Some(Action::Redo);
            ui.close();
        }
        ui.separator();
        if button(ui, "复制", "Ctrl+C") {
            action = Some(Action::Copy);
            ui.close();
        }
        if button(ui, "剪切", "Ctrl+X") {
            action = Some(Action::Cut);
            ui.close();
        }
        ui.separator();
        if button(ui, "全选", "Ctrl+A") {
            action = Some(Action::SelectAll);
            ui.close();
        }
        ui.separator();
        if ui.button("折叠当前块").clicked() {
            action = Some(Action::FoldBlock);
            ui.close();
        }
        if ui.button("展开全部").clicked() {
            action = Some(Action::UnfoldAll);
            ui.close();
        }
        ui.separator();
        if button(ui, "保存", "Ctrl+S") {
            action = Some(Action::Save);
            ui.close();
        }
        if button(ui, "关闭标签", "Ctrl+W") {
            action = Some(Action::CloseTab);
            ui.close();
        }
    });
    action
}

/// One menu row: the label on the left, its keys on the right, the way a menu reads.
fn button(ui: &mut egui::Ui, label: &str, keys: &str) -> bool {
    ui.add(egui::Button::new(label).shortcut_text(keys)).clicked()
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
            let doc = state.editor.as_mut()?;
            let text = doc.selected_text()?;
            if allowed {
                doc.backspace();
            }
            Some(text)
        })() else {
            return;
        };
        ctx.copy_text(text);
        if allowed {
            if let Some(state) = self.state.get_mut(active) {
                state.dirty = true;
                state.edit_pending = true;
            }
            self.render = None;
        }
    }
}
