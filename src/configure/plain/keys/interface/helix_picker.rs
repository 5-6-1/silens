//! hx's file picker (`<space>f`): a card listing the files of the directory the reader is in, and a
//! prompt row that narrows the list as they type.
//!
//! hx builds this picker from a fuzzy search over every file below the working directory
//! (`helix-term/src/commands.rs`, `file_picker`), and the typed line is a fuzzy query. This one lists
//! one directory and matches a substring: the same shape, a cheaper search, which
//! `docs/helix-parity.md` records as a deliberate simplification.
use std::path::{Path, PathBuf};

use egui::{Align2, Id, Order, vec2};

use crate::configure::plain::session::PlainSession;
use crate::theme;

/// One file the picker offers.
#[derive(Clone)]
struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
}

#[derive(Clone)]
pub(crate) struct Picker {
    root: PathBuf,
    entries: Vec<Entry>,
    filter: String,
    chosen: usize,
}

impl Picker {
    fn new(root: PathBuf) -> Self {
        let entries = list(&root);
        Self { root, entries, filter: String::new(), chosen: 0 }
    }

    /// The entries the filter still lets through, in display order.
    fn shown(&self) -> Vec<usize> {
        let needle = self.filter.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| needle.is_empty() || entry.name.to_lowercase().contains(&needle))
            .map(|(index, _)| index)
            .collect()
    }

    fn chosen_path(&self) -> Option<&Entry> {
        let shown = self.shown();
        shown.get(self.chosen).map(|&index| &self.entries[index])
    }
}

fn list(root: &Path) -> Vec<Entry> {
    let mut entries = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(root) {
        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
            entries.push(Entry { name, path: entry.path(), is_dir });
        }
    }
    entries.sort_by(|left, right| {
        right
            .is_dir
            .cmp(&left.is_dir)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    entries
}

fn read(session: &PlainSession) -> Option<Picker> {
    session.picker.clone()
}

fn write(session: &mut PlainSession, picker: Option<Picker>) {
    session.picker = picker;
}

/// Open the picker on `root` (the active file's directory, or the working directory).
pub(crate) fn open(session: &mut PlainSession, root: PathBuf) {
    write(session, Some(Picker::new(root)));
}

/// Whether the picker is up; the tests use it to check that a key closed it.
#[cfg(test)]
pub(crate) fn is_open(session: &PlainSession) -> bool {
    read(session).is_some()
}

/// The prompting line, for the row under the status strip.
pub(crate) fn prompt(session: &PlainSession) -> Option<String> {
    read(session).map(|picker| format!("file:{}", picker.filter))
}

/// Take this frame's keys if the picker is up. `Some(consumed)` means it took them.
pub(crate) fn keys(
    session: &mut PlainSession, chars: &[char], enter: bool, backspace: bool, escape: bool,
) -> Option<bool> {
    let mut picker = read(session)?;
    if escape {
        write(session, None);
        return Some(false);
    }
    if enter {
        if let Some(entry) = picker.chosen_path() {
            if entry.is_dir {
                // Descend instead of closing: hx's picker walks down the same way.
                let root = entry.path.clone();
                write(session, Some(Picker::new(root)));
                return Some(false);
            }
            let path = entry.path.clone();
            session.picked_path = Some(path);
        }
        write(session, None);
        return Some(false);
    }
    if backspace {
        picker.filter.pop();
        picker.chosen = 0;
        write(session, Some(picker));
        return Some(false);
    }
    if chars.is_empty() {
        return Some(false);
    }
    for ch in chars {
        picker.filter.push(*ch);
    }
    picker.chosen = 0;
    write(session, Some(picker));
    Some(false)
}

/// The path Enter chose, once.
pub(crate) fn take(session: &mut PlainSession) -> Option<PathBuf> {
    session.picked_path.take()
}

/// The directory the picker should start from: the folder of the active tab, else the process's.
pub(crate) fn start_dir(active: Option<&Path>) -> PathBuf {
    match active.and_then(|path| path.parent()) {
        Some(parent) => parent.to_path_buf(),
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    }
}

/// Paint the card. It sits above the status strip, right aligned, the way hx draws its picker.
pub(crate) fn show(ctx: &egui::Context, session: &mut PlainSession) {
    let Some(mut picker) = read(session) else {
        return;
    };
    let facts = crate::configure::input_facts::InputFacts::capture(ctx);
    let shown = picker.shown();
    if facts.pressed(egui::Key::ArrowDown) {
        picker.chosen = (picker.chosen + 1).min(shown.len().saturating_sub(1));
        write(session, Some(picker));
    }
    let Some(picker) = read(session) else {
        return;
    };
    let shown = picker.shown();
    if facts.pressed(egui::Key::ArrowUp) {
        let mut up = picker;
        up.chosen = up.chosen.saturating_sub(1);
        write(session, Some(up));
        return;
    }

    let palette = theme::active();
    let width = 320.0;
    let row_h = 21.0;
    let rows = shown.len().clamp(1, 18) as f32;
    let height = row_h * rows + 8.0;
    let screen = ctx.content_rect();
    let anchor = super::helix_menu::card_anchor(screen, width, height);
    let font = egui::FontId::proportional(12.0);
    let small = egui::FontId::proportional(11.0);

    egui::Area::new(Id::unique("helix-picker-card"))
        .order(Order::Foreground)
        .fixed_pos(anchor)
        .interactable(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
            let painter = super::helix_menu::card_painter(ui, rect);
            theme::paint_surface(&painter, rect, theme::Surface::High);
            let title = format!("Files · {}", picker.root.display());
            super::helix_menu::frame_label(
                ui,
                &title,
                egui::pos2(rect.left() + 10.0, rect.top()),
                palette.card,
                palette.text2,
                &small,
                Align2::LEFT_CENTER,
            );
            for (row, &index) in shown.iter().take(18).enumerate() {
                let entry = &picker.entries[index];
                let top = rect.top() + 4.0 + row as f32 * row_h;
                if row == picker.chosen {
                    // The chosen row is a chosen row, not a selection: same chip as the menu
                    // cards, so the two pickers cannot drift apart again.
                    // The chosen row is a chosen row, not a selection: same chip as the menu
                    // cards, so the two pickers cannot drift apart again.
                    theme::paint_chip(
                        &painter,
                        egui::Rect::from_min_size(
                            egui::pos2(rect.left() + 2.0, top),
                            vec2(width - 4.0, row_h),
                        ),
                        theme::hover(),
                    );
                }
                let name =
                    if entry.is_dir { format!("{}/", entry.name) } else { entry.name.clone() };
                painter.text(
                    egui::pos2(rect.left() + 10.0, top + 3.0),
                    Align2::LEFT_TOP,
                    name,
                    font.clone(),
                    palette.text,
                );
            }
        });
}

#[cfg(test)]
#[path = "helix_picker_tests.rs"]
mod tests;
