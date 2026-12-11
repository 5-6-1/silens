//! The rename card: one visible field, and the keyboard it has to own.
//!
//! Renaming used to happen *inside* the tab chip, on a field with no frame, no background and no
//! focus of its own: the text was invisible against the chip, and every key went on into the
//! document. A card is the honest shape — the reader can see what they type, and nothing else
//! moves while they type it.
//!
//! The letters are put into the name here rather than left to the field's own focus. A drawn page
//! keeps asking for the keyboard every frame it is the one on screen, so a field inside a card can
//! lose the focus between two frames without anyone pressing anything — and then the card swallowed
//! every letter and Enter committed the old name unchanged. The card already takes every event;
//! it may as well be the one that applies them.

use crate::i18n;
use egui::{Key, Modal, RichText};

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

    /// The name the card means, with the extension put back when none was typed.
    fn rename_target(&self, name: &str) -> String {
        match (&self.rename_ext, name.contains('.')) {
            (Some(ext), false) => format!("{name}.{ext}"),
            _ => name.to_owned(),
        }
    }

    /// Draw the card and answer it. Enter commits, Esc cancels, the two buttons do the same.
    pub(crate) fn rename_card(&mut self, ctx: &egui::Context) {
        let Some((index, name)) = self.renaming.take() else {
            return;
        };
        // The keys were read at the top of the frame, before the body could see them.
        let asked = self.rename_go.take();
        let mut commit = asked == Some(true);
        let mut cancel = asked == Some(false);
        Modal::new(egui::Id::unique("rename-card")).show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.label(RichText::new(i18n::t("rename")).size(15.0));
            ui.add_space(6.0);
            // A drawn box, not a live field: the card applies the keys itself (see `rename_keys`),
            // and a field here would be a second place where the same letter could be typed.
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(296.0);
                let shown = if name.is_empty() { "…".to_owned() } else { name.clone() };
                ui.label(RichText::new(shown).size(13.0));
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(i18n::t("rename-enter")).clicked() {
                    commit = true;
                }
                if ui.button(i18n::t("cancel-esc")).clicked() {
                    cancel = true;
                }
            });
        });
        if commit && !name.trim().is_empty() {
            self.apply_rename(index, self.rename_target(name.trim()));
        } else if cancel {
            self.rename_fresh = false;
        } else {
            self.renaming = Some((index, name));
        }
    }

    /// Whether the card is up, and if so take every key: nothing may reach the document.
    pub(crate) fn rename_keys(&mut self, ctx: &egui::Context) -> bool {
        let Some((index, mut name)) = self.renaming.take() else {
            return false;
        };
        let (enter, escape, typed, backspaces, deletes) = ctx.input(|input| {
            let typed: String = input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Text(text) => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            let count = |key: Key| {
                input
                    .events
                    .iter()
                    .filter(|event| {
                        matches!(event, egui::Event::Key { key: other, pressed: true, .. } if *other == key)
                    })
                    .count()
            };
            (
                input.key_pressed(Key::Enter),
                input.key_pressed(Key::Escape),
                typed,
                count(Key::Backspace),
                count(Key::Delete),
            )
        });
        if self.rename_fresh && (!typed.is_empty() || backspaces > 0) {
            // The old name is a placeholder: the first thing typed replaces it, the way a rename
            // field in a file manager works.
            name.clear();
            self.rename_fresh = false;
        }
        name.push_str(&typed);
        for _ in 0..backspaces.saturating_sub(deletes) {
            name.pop();
        }
        self.renaming = Some((index, name));
        if enter {
            self.rename_go = Some(true);
        } else if escape {
            self.rename_go = Some(false);
        }
        ctx.input_mut(|input| input.events.retain(|event| !is_typing(event)));
        true
    }
}

#[cfg(test)]
#[path = "rename_card_tests.rs"]
mod tests;

/// Text, paste, cut, and any key: while the card is up, nothing may reach the document.
fn is_typing(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Cut | egui::Event::Key { .. }
    )
}
