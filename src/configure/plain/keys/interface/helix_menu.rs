//! The popup every prefix key opens, shaped like Helix's own menu.
//!
//! Helix does not keep a permanent legend on screen: pressing `Space`, or a key that begins a
//! longer binding, opens a bordered list of the keys that may follow, each with the sentence that
//! says what it does. `helix-term/src/ui/menu.rs` builds that list as a table whose first column
//! is as wide as the longest key and whose rows are `key`, `description`; `helix-term/src/ui/
//! popup.rs` owns the border and repeats the prefix on the frame. This is the same thing in
//! egui: a small card above the status bar, one row per key, picked with the arrows or by typing.

use egui::{Align2, Id, Order, vec2};

use crate::i18n;
use crate::theme;

/// What the reader picked. The document ones are done by the menu's caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Open the file picker (`Space f`), which is how hx opens files.
    PickFile,
    /// Open the list of tabs to pick one from.
    Buffers,
    /// Switch to the tab at this index.
    Buffer(usize),
    /// Copy what the selection covers to the system clipboard (Space y).
    YankClipboard,
    /// Put what the clipboard holds where the caret is (Space p).
    PasteClipboard,
    Close,
}

/// A list of keys that may follow the prefix the reader just typed.
#[derive(Clone, Debug)]
pub(crate) struct Menu {
    /// Written on the top border, as in Helix: the key that opened the list.
    pub(crate) title: String,
    /// Drawn again on the bottom border, right aligned — Helix repeats the prefix there.
    pub(crate) footer: String,
    rows: Vec<(String, String)>,
    /// Which row Enter would take.
    pub(crate) chosen: usize,
    /// True until the first frame has drawn it: the key that opened the card is still in this
    /// frame's events, and reading it back would close the card the moment it appeared.
    freshly: bool,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Space,
    Goto,
    Buffers,
    Match,
}

impl Menu {
    /// `Space`: the things this editor can do to the file it is showing.
    pub(crate) fn space() -> Self {
        Self {
            title: "Space".to_owned(),
            footer: "<space>".to_owned(),
            // Only the rows this editor can carry out. hx's own card is longer (`e` file
            // browser, `s` symbols, `d` diagnostics, `j` jump list, `?` palette), and its `w`
            // opens the window menu rather than saving — hx saves with `:w`, which this editor
            // keeps too, so there is no save row here.
            rows: pair_rows(&[
                ("f", &i18n::t("hx-file")),
                ("b", &i18n::t("hx-buffers")),
                ("y", &i18n::t("hx-yank")),
                ("p", &i18n::t("hx-paste")),
                ("Esc", &i18n::t("hx-close-list")),
            ]),
            chosen: 0,
            freshly: true,
            kind: Kind::Space,
        }
    }

    /// `g`: the keys that turn `g` into a jump. The list closes as soon as one is typed and the
    /// translator sees `g` and that key together.
    pub(crate) fn goto() -> Self {
        Self {
            title: "g".to_owned(),
            footer: "<g>".to_owned(),
            rows: pair_rows(&[
                ("g", &i18n::t("hx-goto-start")),
                ("e", &i18n::t("hx-goto-end")),
                ("h", &i18n::t("hx-line-start")),
                ("l", &i18n::t("hx-line-end")),
                ("s", &i18n::t("hx-first-nonspace")),
            ]),
            chosen: 0,
            freshly: true,
            kind: Kind::Goto,
        }
    }

    /// `Space b`: hx's buffer picker, one row per open tab.
    pub(crate) fn buffers(names: &[String]) -> Self {
        Self {
            title: "Buffers".to_owned(),
            footer: "<space>b".to_owned(),
            rows: names.iter().map(|name| (String::new(), name.clone())).collect(),
            chosen: 0,
            freshly: true,
            kind: Kind::Buffers,
        }
    }

    /// `m`: the match verbs, in the order hx's own keymap lists them. Like `g`, the card only
    /// names what may follow — the `m` itself still reaches the translator, which puts match mode
    /// in its verb stage.
    pub(crate) fn match_hint() -> Self {
        Self {
            title: "m".to_owned(),
            footer: "<m>".to_owned(),
            rows: pair_rows(&[
                ("m", &i18n::t("hx-match")),
                ("s", &i18n::t("hx-surround-add")),
                ("d", &i18n::t("hx-surround-remove")),
                ("r", &i18n::t("hx-surround-replace")),
                ("i", &i18n::t("hx-select-inside")),
                ("a", &i18n::t("hx-select-around")),
            ]),
            chosen: 0,
            freshly: true,
            kind: Kind::Match,
        }
    }

    pub(crate) fn is_goto(&self) -> bool {
        self.kind == Kind::Goto
    }

    /// Whether this card belongs to a prefix that is waiting for the rest of its command.
    pub(crate) fn is_match(&self) -> bool {
        self.kind == Kind::Match
    }

    fn action(&self, row: usize) -> Action {
        match (self.kind, row) {
            (Kind::Space, 0) => Action::PickFile,
            (Kind::Space, 1) => Action::Buffers,
            (Kind::Space, 2) => Action::YankClipboard,
            (Kind::Space, 3) => Action::PasteClipboard,
            (Kind::Buffers, index) => Action::Buffer(index),
            _ => Action::Close,
        }
    }
}

/// Paints the menu and answers the keys it owns this frame.
///
/// Arrow keys, Enter and Escape are taken here; every other key falls through to the translator,
/// which closes the list when a key arrives (see `helix_run::keys`).
use super::helix_menu_keys::{pair_rows, take_keys};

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
    // Seven for the label that hangs over the top border, seven for the first row's breathing
    // room, and four under the last row so its descenders are not shaved by the border.
    let height = 18.0 + menu.rows.len() as f32 * row_h;
    let anchor = card_anchor(screen, width, height);
    let font = egui::FontId::proportional(12.5);
    let small = egui::FontId::proportional(11.0);

    // The card takes the mouse as well as the keys: hx's card is a picker, and a row the reader
    // can see but not click reads as a broken card.
    let mut clicked = None;
    egui::Area::new(Id::unique("helix-menu"))
        .order(Order::Foreground)
        .fixed_pos(anchor)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
            let painter = card_painter(ui, rect);
            theme::paint_surface(&painter, rect, theme::Surface::High);
            frame_label(
                ui,
                &menu.title,
                egui::pos2(rect.left() + 10.0, rect.top()),
                palette.card,
                palette.text2,
                &small,
                Align2::LEFT_CENTER,
            );
            frame_label(
                ui,
                &menu.footer,
                egui::pos2(rect.right() - 10.0, rect.bottom()),
                palette.card,
                palette.text3,
                &small,
                Align2::RIGHT_CENTER,
            );

            for (index, (key, what)) in menu.rows.iter().enumerate() {
                let top = rect.top() + 7.0 + index as f32 * row_h;
                let row_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 4.0, top - 1.0),
                    vec2(width - 8.0, row_h),
                );
                let row = ui.interact(
                    row_rect,
                    egui::Id::unique(("helix-menu-row", index)),
                    egui::Sense::click(),
                );
                if row.clicked() {
                    clicked = Some(index);
                }
                if index == menu.chosen {
                    // One recipe for every chosen row in every card: the same chip the rest of
                    // the chrome uses, so a change to the chip lands here too.
                    theme::paint_chip(
                        &painter,
                        egui::Rect::from_min_size(
                            egui::pos2(rect.left() + 4.0, top - 1.0),
                            vec2(width - 8.0, row_h),
                        ),
                        theme::hover(),
                    );
                }
                let colour = if index == menu.chosen { palette.text } else { palette.text2 };
                if !key.is_empty() {
                    painter.text(
                        egui::pos2(rect.left() + 12.0, top + 3.0),
                        Align2::LEFT_TOP,
                        key,
                        egui::FontId::monospace(12.0),
                        colour,
                    );
                }
                painter.text(
                    egui::pos2(
                        rect.left() + if key.is_empty() { 12.0 } else { 12.0 + key_width },
                        top + 3.0,
                    ),
                    Align2::LEFT_TOP,
                    what,
                    font.clone(),
                    colour,
                );
            }
        });

    if let Some(index) = clicked {
        return Some(menu.action(index));
    }
    if escape {
        return Some(Action::Close);
    }
    if enter {
        return Some(menu.action(menu.chosen));
    }
    let key_that_opened_it = std::mem::take(&mut menu.freshly);
    if key_that_opened_it {
        return None;
    }
    // `g` is different: hx runs the key as a jump (`gg` goes to the top), so the card stays a
    // legend there and the translator sees the key.
    if menu.kind == Kind::Goto {
        return None;
    }
    // hx's card takes the key printed on the row, so `Space b` picks "buffers" the way the card
    // says it does instead of closing it and sending `b` to the translator.
    let facts = crate::configure::input_facts::InputFacts::capture(ctx);
    let printed = |ch: char| menu.rows.iter().any(|(key, _)| key.starts_with(ch));
    let typed = facts.events().iter().find_map(|event| match event {
        crate::configure::input::InputEvent::Text(text) => {
            text.chars().next().filter(|ch| printed(*ch))
        }
        _ => None,
    });
    facts.retain(|event| {
        !matches!(event, crate::configure::input::InputEvent::Text(text) if text.chars().next().is_some_and(printed))
    });
    if let Some(row) =
        typed.and_then(|ch| menu.rows.iter().position(|(key, _)| key.starts_with(ch)))
    {
        return Some(menu.action(row));
    }
    None
}

/// A key label sitting on the frame itself, with the card's own fill behind it so the border
/// looks interrupted where the label is — the way Helix's bordered block titles read.
#[allow(clippy::too_many_arguments)]
pub(crate) fn frame_label(
    ui: &egui::Ui, text: &str, at: egui::Pos2, fill: egui::Color32, colour: egui::Color32,
    font: &egui::FontId, align: Align2,
) {
    let galley = ui.ctx().fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font.clone(), colour));
    let rect = align.anchor_size(at, galley.size());
    // The label straddles the card's border on purpose. A painter clipped to the card would shave
    // the half that hangs outside it — which is exactly what the reader saw as "space 没显示全" —
    // so the title goes onto the tooltip layer, above every card and clipped by nothing.
    let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("silens/card-label"));
    let label = ui.ctx().layer_painter(layer);
    label.rect_filled(rect.expand2(vec2(3.0, 0.0)), 2.0, fill);
    label.galley(rect.min, galley, colour);
}

/// Where a card hangs: above the status strip and the prompt row, so neither is covered by it.
pub(crate) fn card_anchor(screen: egui::Rect, _width: f32, height: f32) -> egui::Pos2 {
    // Bottom left, where reading starts: the card used to hang in the far corner of the window,
    // and the eye had to leave the line it was on to read it.
    let below = theme::STRIPS_H + 8.0;
    egui::pos2(screen.left() + 14.0, (screen.bottom() - height - below).max(screen.top()))
}

/// A painter that cannot draw outside the card it belongs to: a row too long to fit is cut at the
/// border instead of running out of the window.
pub(crate) fn card_painter(ui: &egui::Ui, rect: egui::Rect) -> egui::Painter {
    ui.painter().with_clip_rect(rect)
}

#[cfg(test)]
#[path = "helix_menu_tests.rs"]
mod tests;
