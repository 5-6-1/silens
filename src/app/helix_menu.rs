//! The popup every prefix key opens, shaped like Helix's own menu.
//!
//! Helix does not keep a permanent legend on screen: pressing `Space`, or a key that begins a
//! longer binding, opens a bordered list of the keys that may follow, each with the sentence that
//! says what it does. `helix-term/src/ui/menu.rs` builds that list as a table whose first column
//! is as wide as the longest key and whose rows are `key`, `description`; `helix-term/src/ui/
//! popup.rs` owns the border and repeats the prefix on the frame. This is the same thing in
//! egui: a small card above the status bar, one row per key, picked with the arrows or by typing.

use egui::{Align2, Id, Order, Stroke, vec2};

use crate::theme;

/// What the reader picked. The document ones are done by the menu's caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Save,
    Undo,
    Redo,
    Close,
}

/// A list of keys that may follow the prefix the reader just typed.
#[derive(Clone, Debug)]
pub(crate) struct Menu {
    /// Written on the top border, as in Helix: the key that opened the list.
    pub(crate) title: String,
    /// Drawn again on the bottom border, right aligned — Helix repeats the prefix there.
    pub(crate) footer: String,
    rows: Vec<(&'static str, &'static str)>,
    /// Which row Enter would take.
    pub(crate) chosen: usize,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Space,
    Goto,
}

impl Menu {
    /// `Space`: the things this editor can do to the file it is showing.
    pub(crate) fn space() -> Self {
        Self {
            title: "Space".to_owned(),
            footer: "<space>".to_owned(),
            rows: vec![
                ("f", "打开文件…"),
                ("w", "保存"),
                ("u", "撤销"),
                ("U", "重做"),
                ("Esc", "关闭这份列表"),
            ],
            chosen: 0,
            kind: Kind::Space,
        }
    }

    /// `g`: the keys that turn `g` into a jump. The list closes as soon as one is typed and the
    /// translator sees `g` and that key together.
    pub(crate) fn goto() -> Self {
        Self {
            title: "g".to_owned(),
            footer: "<g>".to_owned(),
            rows: vec![
                ("g", "跳到文件开头"),
                ("G", "跳到文件结尾"),
                ("h", "跳到行首"),
                ("l", "跳到行尾"),
                ("s", "跳到第一个非空白字符"),
            ],
            chosen: 0,
            kind: Kind::Goto,
        }
    }

    pub(crate) fn is_goto(&self) -> bool {
        self.kind == Kind::Goto
    }

    fn action(&self, row: usize) -> Action {
        match (self.kind, row) {
            (Kind::Space, 0) => Action::Open,
            (Kind::Space, 1) => Action::Save,
            (Kind::Space, 2) => Action::Undo,
            (Kind::Space, 3) => Action::Redo,
            _ => Action::Close,
        }
    }
}

/// Paints the menu and answers the keys it owns this frame.
///
/// Arrow keys, Enter and Escape are taken here; every other key falls through to the translator,
/// which closes the list when a key arrives (see `helix_run::keys`).
pub(crate) fn show(ctx: &egui::Context, menu: &mut Menu) -> Option<Action> {
    let palette = theme::active();
    let moved = take_keys(ctx, |key| match key {
        egui::Key::ArrowDown | egui::Key::Tab => Some(1),
        egui::Key::ArrowUp => Some(-1),
        _ => None,
    });
    let rows = menu.rows.len() as i32;
    menu.chosen = (menu.chosen as i32 + moved).rem_euclid(rows) as usize;
    let enter = take_keys(ctx, |key| (key == egui::Key::Enter).then_some(1)) > 0;
    let escape = take_keys(ctx, |key| (key == egui::Key::Escape).then_some(1)) > 0;

    let screen = ctx.content_rect();
    let key_width = 34.0;
    let width = 252.0;
    let row_h = 21.0;
    let height = 14.0 + menu.rows.len() as f32 * row_h;
    let anchor = egui::pos2(screen.right() - width - 14.0, screen.bottom() - height - 46.0);
    let font = egui::FontId::proportional(12.5);
    let small = egui::FontId::proportional(11.0);

    egui::Area::new(Id::unique("helix-menu"))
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
            frame_label(
                ui,
                painter,
                &menu.title,
                egui::pos2(rect.left() + 10.0, rect.top()),
                palette.card,
                palette.text2,
                &small,
                Align2::LEFT_CENTER,
            );
            frame_label(
                ui,
                painter,
                &menu.footer,
                egui::pos2(rect.right() - 10.0, rect.bottom()),
                palette.card,
                palette.text3,
                &small,
                Align2::RIGHT_CENTER,
            );

            for (index, (key, what)) in menu.rows.iter().enumerate() {
                let top = rect.top() + 7.0 + index as f32 * row_h;
                if index == menu.chosen {
                    painter.rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(rect.left() + 4.0, top - 1.0),
                            vec2(width - 8.0, row_h),
                        ),
                        theme::radius_sm(),
                        palette.hover,
                    );
                }
                let colour = if index == menu.chosen { palette.text } else { palette.text2 };
                painter.text(
                    egui::pos2(rect.left() + 12.0, top + 3.0),
                    Align2::LEFT_TOP,
                    *key,
                    egui::FontId::monospace(12.0),
                    colour,
                );
                painter.text(
                    egui::pos2(rect.left() + 12.0 + key_width, top + 3.0),
                    Align2::LEFT_TOP,
                    *what,
                    font.clone(),
                    colour,
                );
            }
        });

    if escape {
        return Some(Action::Close);
    }
    if enter {
        return Some(menu.action(menu.chosen));
    }
    None
}

/// A key label sitting on the frame itself, with the card's own fill behind it so the border
/// looks interrupted where the label is — the way Helix's bordered block titles read.
#[allow(clippy::too_many_arguments)]
pub(crate) fn frame_label(
    ui: &egui::Ui, painter: &egui::Painter, text: &str, at: egui::Pos2, fill: egui::Color32,
    colour: egui::Color32, font: &egui::FontId, align: Align2,
) {
    let galley = ui.ctx().fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font.clone(), colour));
    let rect = align.anchor_size(at, galley.size());
    painter.rect_filled(rect.expand2(vec2(3.0, 0.0)), 2.0, fill);
    painter.galley(rect.min, galley, colour);
}

/// Removes the keys `pick` claims from this frame and folds them into one number.
fn take_keys(ctx: &egui::Context, pick: impl Fn(egui::Key) -> Option<i32>) -> i32 {
    ctx.input_mut(|input| {
        let mut sum = 0;
        input.events.retain(|event| match event {
            egui::Event::Key { key, pressed: true, modifiers, .. } if !modifiers.command => {
                match pick(*key) {
                    Some(value) => {
                        sum += value;
                        false
                    }
                    None => true,
                }
            }
            _ => true,
        });
        sum
    })
}

#[cfg(test)]
#[path = "helix_menu_tests.rs"]
mod tests;
