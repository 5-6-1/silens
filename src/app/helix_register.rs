//! hx's registers: `"` picks one for the next yank, delete, paste or replace.
//!
//! Read from `helix-view/src/register.rs`: `_` throws away everything written to it, `+` and `*`
//! are the system clipboards, and `#`, `.`, `%` are computed on read and refuse a write. All six
//! are here; the computed ones take the selection set and the file name as arguments instead of
//! reading the editor, because the translator is handed a document, not an `App`.
//!
//! The state sits in egui's temp data rather than in `Helix`, for the same reason the match prefix
//! does: the translator is about to hit the line budget, and none of this belongs to the model.

use std::collections::BTreeMap;

use egui::{Align2, Id, Order, Stroke, vec2};

use super::doc::Doc;
use super::helix::Helix;
use crate::theme;

/// The registers this session wrote, and the name `"` is waiting on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Registers {
    values: BTreeMap<char, Vec<String>>,
    /// The register `"` picked, waiting for the command that will use it.
    pub(crate) selected: Option<char>,
    /// True while `"` waits for its name.
    pub(crate) waiting: bool,
    /// The active tab's path, for `%` — `None` until the window reports one.
    path: Option<String>,
}

/// The text of every selection, the primary first: hx's `Selection::fragments`.
fn fragments(doc: &Doc, state: &Helix) -> Vec<String> {
    std::iter::once(state.range)
        .chain(state.others.iter().copied())
        .map(|range| {
            let (from, to) = range.min_width_1(doc);
            doc.bytes_in(from, to)
        })
        .collect()
}

/// The system clipboard's text, or `None` when there is no clipboard to ask (`arboard` is the
/// same crate the context menu's paste uses, text only).
fn clipboard_text() -> Option<String> {
    let mut clipboard = arboard::Clipboard::new().ok()?;
    clipboard.get_text().ok()
}

/// Record what a step yanked: into the register picked with `"`, or into the unnamed buffer.
///
/// hx keeps the two apart — `"ayw` followed by `yw` fills `a` and leaves `"` alone — so only the
/// unnamed path writes the translator's paste buffer and the clipboard.
pub(crate) fn record(
    ctx: &egui::Context, registers: &mut Registers, picked: Option<char>, yanked: &[String],
    paste: &mut Vec<String>, state: &mut Helix,
) {
    if yanked.is_empty() {
        return;
    }
    match picked {
        Some(name) => match registers.write_values(name, yanked.to_vec()) {
            Ok(()) if name == '+' || name == '*' => ctx.copy_text(yanked.join("\n")),
            Ok(()) => {}
            Err(error) => super::helix_run::set_message(ctx, error),
        },
        None => {
            ctx.copy_text(yanked.join("\n"));
            *paste = yanked.to_vec();
            state.paste = yanked.join("\n");
        }
    }
}

impl Registers {
    /// The text `name` holds. `_` is the black hole and never holds anything.
    ///
    /// `#`, `.` and `%` are computed the way `Registers::read` computes them in hx: the count of
    /// selections, the selections' own text, and the file name (hx's `display_name`, which is
    /// `[scratch]` for a document without a path). `+` and `*` ask the system clipboard and fall
    /// back to what this session last wrote there, which is hx's own order.
    #[cfg(test)]
    pub(crate) fn read(&self, name: char, doc: &Doc, state: &Helix) -> Option<String> {
        let values = self.values(name, doc, state);
        (!values.is_empty()).then(|| values.join("\n"))
    }

    /// The values `name` holds. hx's paste walks one value per selection and repeats the last one
    /// once they run out, which is why `#` and `.` come back as a list here.
    pub(crate) fn values(&self, name: char, doc: &Doc, state: &Helix) -> Vec<String> {
        match name {
            '_' => Vec::new(),
            '#' => (1..=1 + state.others.len()).map(|index| index.to_string()).collect(),
            '.' => fragments(doc, state),
            '%' => vec![self.path.clone().unwrap_or_else(|| "[scratch]".to_owned())],
            '+' | '*' => clipboard_text()
                .map(|text| vec![text])
                .or_else(|| self.values.get(&name).cloned())
                .unwrap_or_default(),
            _ => self.values.get(&name).cloned().unwrap_or_default(),
        }
    }

    /// Stores `text` where `name` says. `_` throws it away, the way hx's black hole does.
    ///
    /// `#`, `.` and `%` are computed on read, so hx refuses a write to them and says so; the
    /// message is hx's own wording, because it lands on the prompt row.
    #[cfg(test)]
    pub(crate) fn write(&mut self, name: char, text: String) -> Result<(), String> {
        self.write_values(name, vec![text])
    }

    /// Stores one value per selection, which is what hx's yank does when it covers several.
    pub(crate) fn write_values(&mut self, name: char, values: Vec<String>) -> Result<(), String> {
        match name {
            '_' => Ok(()),
            '#' | '.' | '%' => Err(format!("Register {name} does not support writing")),
            _ => {
                let values: Vec<String> =
                    values.into_iter().filter(|text| !text.is_empty()).collect();
                if !values.is_empty() {
                    self.values.insert(name, values);
                }
                Ok(())
            }
        }
    }

    /// The file name `%` reports; hx reads it from the document, this port from the tab.
    pub(crate) fn set_path(&mut self, path: Option<String>) {
        self.path = path;
    }

    /// Every register that holds text, by name: the card's rows.
    pub(crate) fn rows(&self) -> Vec<(char, String)> {
        self.values
            .iter()
            .map(|(name, values)| {
                // hx's `iter_preview` shows the first line of the last value.
                let text = values.last().map(String::as_str).unwrap_or_default();
                (*name, text.lines().next().unwrap_or_default().to_owned())
            })
            .collect()
    }
}

fn state_id() -> Id {
    Id::unique("just-open/helix-registers")
}

pub(crate) fn read_state(ctx: &egui::Context) -> Registers {
    ctx.data(|data| data.get_temp::<Registers>(state_id()).unwrap_or_default())
}

pub(crate) fn write_state(ctx: &egui::Context, registers: Registers) {
    ctx.data_mut(|data| data.insert_temp(state_id(), registers));
}

/// Tells the registers which file `%` should name. The window calls this each frame with the
/// active tab's path; the translator only ever sees the document.
pub(crate) fn set_path(ctx: &egui::Context, path: Option<std::path::PathBuf>) {
    let mut registers = read_state(ctx);
    registers.set_path(path.map(|path| path.display().to_string()));
    write_state(ctx, registers);
}

/// Reads `"` and the name after it, the way hx's `select_register` waits for one key.
///
/// Answers `Some(false)` when the keys belonged to the prefix — the name is never a command, so
/// nothing in the document moved.
pub(crate) fn keys(registers: &mut Registers, chars: &[char], escape: bool) -> Option<bool> {
    if registers.waiting {
        registers.waiting = false;
        if escape {
            return Some(false);
        }
        if let Some(name) = chars.first() {
            // `"` itself means "no register", which is what the unnamed yank already is.
            registers.selected = (*name != '"').then_some(*name);
        }
        return Some(false);
    }
    if matches!(chars, ['"']) {
        registers.waiting = true;
        return Some(false);
    }
    None
}

/// The prompt row's share of the prefix: hx repeats the `"` it is waiting on.
pub(crate) fn prompt(ctx: &egui::Context) -> Option<&'static str> {
    read_state(ctx).waiting.then_some("\"")
}

/// The card hx opens while it waits: every register that holds something, with its first line.
pub(crate) fn show(ctx: &egui::Context) {
    let registers = read_state(ctx);
    if !registers.waiting {
        return;
    }
    let palette = theme::active();
    // The six hx names first, with the descriptions its picker shows, then what was written.
    let mut rows = vec![
        ('_', "<empty>".to_owned()),
        ('#', "<selection indices>".to_owned()),
        ('.', "<selection contents>".to_owned()),
        ('%', "<document path>".to_owned()),
        ('+', "<system clipboard>".to_owned()),
        ('*', "<primary clipboard>".to_owned()),
    ];
    rows.extend(registers.rows());

    let screen = ctx.content_rect();
    let key_width = 34.0;
    let width = 252.0;
    let row_h = 21.0;
    let height = 14.0 + rows.len() as f32 * row_h;
    let anchor = super::helix_menu::card_anchor(screen, width, height);
    let font = egui::FontId::proportional(12.5);
    let small = egui::FontId::proportional(11.0);

    egui::Area::new(Id::unique("helix-registers"))
        .order(Order::Foreground)
        .fixed_pos(anchor)
        .interactable(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
            let painter = super::helix_menu::card_painter(ui, rect);
            painter.rect_filled(rect, theme::radius_md(), palette.card);
            painter.rect_stroke(
                rect,
                theme::radius_md(),
                Stroke::new(1.0, palette.border),
                egui::StrokeKind::Inside,
            );
            super::helix_menu::frame_label(
                ui,
                &painter,
                "Select register",
                egui::pos2(rect.left() + 10.0, rect.top()),
                palette.card,
                palette.text2,
                &small,
                Align2::LEFT_CENTER,
            );
            super::helix_menu::frame_label(
                ui,
                &painter,
                "\"",
                egui::pos2(rect.right() - 10.0, rect.bottom()),
                palette.card,
                palette.text3,
                &small,
                Align2::RIGHT_CENTER,
            );
            for (index, (name, preview)) in rows.iter().enumerate() {
                let top = rect.top() + 7.0 + index as f32 * row_h;
                let mut label = [0u8; 4];
                painter.text(
                    egui::pos2(rect.left() + 12.0, top + 3.0),
                    Align2::LEFT_TOP,
                    name.encode_utf8(&mut label),
                    egui::FontId::monospace(12.0),
                    palette.text,
                );
                painter.text(
                    egui::pos2(rect.left() + 12.0 + key_width, top + 3.0),
                    Align2::LEFT_TOP,
                    preview,
                    font.clone(),
                    palette.text2,
                );
            }
        });
}

#[cfg(test)]
#[path = "helix_register_tests.rs"]
mod tests;
