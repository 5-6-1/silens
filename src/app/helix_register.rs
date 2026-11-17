//! hx's registers: `"` picks one for the next yank, delete, paste or replace.
//!
//! Read from `helix-view/src/register.rs`: `_` throws away everything written to it, `+` and `*`
//! are the system clipboards, and `#`, `.`, `%` are computed on read and refuse a write. This port
//! keeps the plain stores and `_`; the computed ones need the editor's own selection and file
//! path, which live in `App`, so the card leaves them out.
//!
//! The state sits in egui's temp data rather than in `Helix`, for the same reason the match prefix
//! does: the translator is about to hit the line budget, and none of this belongs to the model.

use std::collections::BTreeMap;

use egui::{Align2, Id, Order, Stroke, vec2};

use crate::theme;

/// The registers this session wrote, and the name `"` is waiting on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Registers {
    values: BTreeMap<char, String>,
    /// The register `"` picked, waiting for the command that will use it.
    pub(crate) selected: Option<char>,
    /// True while `"` waits for its name.
    pub(crate) waiting: bool,
}

impl Registers {
    /// The text `name` holds. `_` is the black hole and never holds anything.
    pub(crate) fn read(&self, name: char) -> Option<String> {
        if name == '_' {
            return None;
        }
        self.values.get(&name).cloned()
    }

    /// Stores `text` where `name` says. `_` throws it away, the way hx's black hole does.
    pub(crate) fn write(&mut self, name: char, text: String) {
        if name == '_' || text.is_empty() {
            return;
        }
        self.values.insert(name, text);
    }

    /// Every register that holds text, by name: the card's rows.
    pub(crate) fn rows(&self) -> Vec<(char, String)> {
        self.values
            .iter()
            .map(|(name, text)| (*name, text.lines().next().unwrap_or_default().to_owned()))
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
    let mut rows = vec![('_', "<black hole>".to_owned())];
    rows.extend(registers.rows());

    let screen = ctx.content_rect();
    let key_width = 34.0;
    let width = 252.0;
    let row_h = 21.0;
    let height = 14.0 + rows.len() as f32 * row_h;
    let anchor = egui::pos2(screen.right() - width - 14.0, screen.bottom() - height - 46.0);
    let font = egui::FontId::proportional(12.5);
    let small = egui::FontId::proportional(11.0);

    egui::Area::new(Id::unique("helix-registers"))
        .order(Order::Foreground)
        .fixed_pos(anchor)
        .interactable(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, theme::radius_md(), palette.card);
            painter.rect_stroke(
                rect,
                theme::radius_md(),
                Stroke::new(1.0, palette.border),
                egui::StrokeKind::Inside,
            );
            super::helix_menu::frame_label(
                ui,
                painter,
                "Select register",
                egui::pos2(rect.left() + 10.0, rect.top()),
                palette.card,
                palette.text2,
                &small,
                Align2::LEFT_CENTER,
            );
            super::helix_menu::frame_label(
                ui,
                painter,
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
