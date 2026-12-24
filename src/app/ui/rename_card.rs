//! Renaming a tab in place: the chip itself holds a real, visible text field.
//!
//! While the field is open it owns typing, selection and the clipboard. The rest of the frame —
//! the document behind the strip — must not also see those events, so they are removed once the
//! field has handled them in `tabs_ui`.

use crate::theme;
use egui::{Key, TextEdit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RenameOutcome {
    Continue,
    Commit,
    Cancel,
}

impl crate::App {
    /// Start renaming a tab: the field holds the stem, and the extension rides along unless the
    /// reader types a new one — the way a file manager's rename field behaves.
    pub(crate) fn begin_rename(&mut self, index: usize) {
        let Some(doc) = self.tabs.get(index) else {
            return;
        };
        let full = doc.name().to_owned();
        let path = std::path::Path::new(&full);
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .filter(|stem| !stem.is_empty())
            .unwrap_or_else(|| full.clone());
        self.rename_ext = path.extension().map(|ext| ext.to_string_lossy().into_owned());
        self.renaming = Some((index, stem));
        self.rename_fresh = true;
    }

    /// The name the field means, with the extension put back when none was typed.
    pub(super) fn rename_target(&self, name: &str) -> String {
        match (&self.rename_ext, name.contains('.')) {
            (Some(ext), false) => format!("{name}.{ext}"),
            _ => name.to_owned(),
        }
    }
}

/// The title-area field on a tab chip. Enter or losing focus commits; Escape cancels.
pub(super) fn rename_field(
    ui: &mut egui::Ui, index: usize, rect: egui::Rect, name: &mut String, fresh: &mut bool,
) -> RenameOutcome {
    let id = egui::Id::unique(("tab-rename-field", index));
    if *fresh {
        // Ask egui for focus before it handles this frame's keys, so the very first letter
        // after opening (or after an empty Enter) is already delivered to this field.
        ui.ctx().memory_mut(|memory| memory.request_focus(id));
    }
    let field = TextEdit::singleline(name)
        .id(id)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::same(0))
        .text_color(theme::text())
        .font(egui::FontId::proportional(12.5))
        .min_size(rect.size())
        .desired_width(rect.width());
    let response = ui.put(rect, field);
    if *fresh {
        // Selecting the stem happens after taking focus: the widget puts the caret at the end
        // when it gains focus, which would otherwise undo a selection stored before the draw.
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let chars = name.chars().count();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(chars),
        )));
        TextEdit::store_state(ui.ctx(), id, state);
        *fresh = false;
    }
    let (enter, escape) =
        ui.ctx().input(|input| (input.key_pressed(Key::Enter), input.key_pressed(Key::Escape)));
    let focused = response.has_focus() || response.lost_focus();
    let outcome = if escape && focused {
        RenameOutcome::Cancel
    } else if (enter && focused) || response.lost_focus() {
        RenameOutcome::Commit
    } else {
        RenameOutcome::Continue
    };
    if outcome != RenameOutcome::Continue {
        ui.ctx().memory_mut(|memory| memory.surrender_focus(id));
    }
    // The field has already applied these to its own text and cursor. Leave nothing for the
    // document (or the window shortcut table) to apply a second time.
    ui.ctx().input_mut(|input| input.events.retain(|event| !is_typing(event)));
    outcome
}

#[cfg(test)]
#[path = "rename_card_tests.rs"]
mod tests;

/// Text, paste, cut, and any key: while the field is up, nothing may reach the document.
fn is_typing(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Cut | egui::Event::Key { .. }
    )
}
