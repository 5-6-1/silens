//! One row of a menu: the label on the left, the shortcut right-aligned in grey, so the
//! accelerator column lines up for every item without padding with spaces.

use crate::*;

/// Where the icon starts, measured from the row's left edge.
///
/// It used to be 12 for a row that began with its label. With an icon in front, those 12 points
/// were blank space *and* the label moved 20 further right, so the popup read as double-padded;
/// the popup's own margin already gives the visual inset, so the row starts here instead.
pub(super) const TEXT_INSET: f32 = 4.0;

/// The room an icon takes before the label. Reserved even on a row that has no icon, so the
/// labels of a popup all start on one line — the failure this file already fixed once.
pub(super) const SLOT: f32 = 20.0;

/// The height of one row. A popup row and a 字体 sheet row are the same object to the eye, so
/// the sheet reads this instead of writing 26 again.
pub(crate) const ROW_H: f32 = 26.0;

/// The centre of the gutter glyph, measured from a row's left edge — the tick that marks a
/// chosen family and the icon that starts a menu row sit on the same axis.
pub(crate) const GUTTER_X: f32 = TEXT_INSET + SLOT / 2.0;

/// The air between a label and the shortcut column at the row's right edge.
const GAP: f32 = 10.0;

/// The room a submenu row's arrow takes at its right edge, after the answer column.
///
/// It has to be counted in the row's width: the arrow is painted, not measured by a label, so a
/// row that reserved nothing for it would draw it outside its own rect and the popup would clip
/// the half it does not own.
const ARROW_W: f32 = 12.0;

/// The width of the submenu arrow drawn in a row's right margin.
const ARROW_SIZE: f32 = 8.0;

/// What a row's own text needs: the icon slot, the label, a gap, then the shortcut.
pub(super) fn painter_width(ui: &egui::Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), egui::FontId::proportional(size), theme::text())
        .size()
        .x
}

fn text_width(ui: &egui::Ui, label: &str, shortcut: &str, arrow: bool) -> f32 {
    let shortcut = if shortcut.is_empty() { 0.0 } else { GAP + painter_width(ui, shortcut, 11.5) };
    let arrow = if arrow { ARROW_W } else { 0.0 };
    TEXT_INSET + SLOT + painter_width(ui, label, 12.5) + shortcut + arrow + TEXT_INSET
}

/// A label that fits `max` points, ending in an ellipsis when it would otherwise run under the
/// shortcut or the submenu arrow.
///
/// A narrow menu is allowed to be narrow, but it must not turn two pieces of text into one.
pub(crate) fn fitted_label(ui: &egui::Ui, label: &str, size: f32, max: f32) -> String {
    let measure = |text: &str| painter_width(ui, text, size);
    if measure(label) <= max {
        return label.to_owned();
    }
    let mut out = String::new();
    for ch in label.chars() {
        let mut trial = out.clone();
        trial.push(ch);
        trial.push('…');
        if measure(&trial) > max {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

/// The width one row takes: its own text, capped at the menu's fixed maximum.
///
/// The first frame of a popup has the whole screen as its available width; a row that believed
/// that number froze every menu at 200–420 points around a short label. The natural text width is
/// therefore the size request. Once egui has settled the popup, the offer is used only to fill
/// that already-sized popup so hover chips and shortcut columns share one right edge.
pub(super) fn row_width(ui: &egui::Ui, label: &str, shortcut: &str, arrow: bool) -> f32 {
    let natural = text_width(ui, label, shortcut, arrow).min(App::MENU_W);
    let offered = ui.available_width();
    let settled = offered.is_finite() && offered <= App::MENU_W + 8.0;
    if settled { offered.max(natural).min(App::MENU_W) } else { natural }
}

impl App {
    /// The widest a menu row's content may become.
    ///
    /// The popup adds its own 8-point margins, so 152 here is about three quarters of the old
    /// 200-point card. A shorter list stays shorter; a longer one clips the label before its
    /// shortcut rather than hiding either.
    pub(crate) const MENU_W: f32 = crate::theme::popup_metrics::CONTEXT_W;

    /// Draw one row; `true` when the reader picked it.
    pub(crate) fn menu_row(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
        Self::menu_row_icon(ui, None, label, shortcut)
    }

    /// Draw one row with an icon in the left slot; `true` when the reader picked it.
    pub(crate) fn menu_row_icon(
        ui: &mut egui::Ui, glyph: Option<super::icons::Glyph>, label: &str, shortcut: &str,
    ) -> bool {
        let width = row_width(ui, label, shortcut, false);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click());
        if response.hovered() {
            theme::paint_chip(ui.painter(), rect, theme::hover());
        }
        if let Some(glyph) = glyph {
            super::icons::paint(
                ui.painter(),
                super::icons::slot(rect, TEXT_INSET),
                glyph,
                theme::text2(),
            );
        }
        let shortcut_width =
            if shortcut.is_empty() { 0.0 } else { GAP + painter_width(ui, shortcut, 11.5) };
        let label = fitted_label(
            ui,
            label,
            12.5,
            width - (TEXT_INSET + SLOT) - TEXT_INSET - shortcut_width,
        );
        ui.painter().text(
            rect.left_center() + egui::vec2(TEXT_INSET + SLOT, 0.0),
            egui::Align2::LEFT_CENTER,
            &label,
            egui::FontId::proportional(12.5),
            theme::text(),
        );
        if !shortcut.is_empty() {
            ui.painter().text(
                rect.right_center() - egui::vec2(TEXT_INSET, 0.0),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                egui::FontId::proportional(11.5),
                theme::text3(),
            );
        }
        // A row is painted, not built from a widget, so nothing describes it to a screen reader
        // unless we say what it is. The shortcut goes in the label: it is how the row is reached
        // without a mouse, and a reader that only hears "隐藏侧栏" cannot tell how.
        let name =
            if shortcut.is_empty() { label.to_owned() } else { format!("{label} ({shortcut})") };
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &name));
        response.clicked()
    }

    /// Draw a row that opens a second popup, in the same column as every other row.
    ///
    /// Inside a menu egui sets `button_padding` to `vec2(2.0, 0.0)`, so a plain `menu_button`
    /// put its label about 12 pt left of every row painted here — 18 px at 1.5× — and that was
    /// the one row out of line in 视图. Borrowing egui's button keeps its working submenu
    /// machinery (opening, closing, keyboard); the padding override is what puts the label back
    /// in the column.
    ///
    /// A menu closes on any click inside it, so nothing in a popup may need more than one press:
    /// that is why the brightness stepper lives in the 排版 sheet and not here.
    ///
    /// The row is one target: the whole width answers a press and a hover, and the arrow that
    /// says "there is more behind this" sits at the right edge, after the answer column — not
    /// between the label and the answer, which is where a `Button` with `right_text` puts it and
    /// where the reader read it as `界面语言 ‹arrow› …… 简体中文` and could only press the label.
    pub(crate) fn menu_submenu(
        ui: &mut egui::Ui, glyph: Option<super::icons::Glyph>, label: &str, shortcut: &str,
        contents: impl FnOnce(&mut egui::Ui),
    ) {
        // Painted like every other row, so the icon, the label and the answer keep the same
        // geometry as the rows around them; `shortcut` is the answer the row names in grey, the
        // way 字体 names the current face.
        let width = row_width(ui, label, shortcut, true);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, ROW_H), egui::Sense::click());
        // Which submenu is open lives in the parent menu's state; a row that covers its own
        // submenu stays lit while it is open, or the only thing telling the reader where the list
        // beside them came from would be the list itself.
        let open = egui::containers::menu::MenuState::from_ui(ui, |state, _| {
            state.open_item == Some(egui::containers::menu::SubMenu::id_from_widget_id(response.id))
        });
        if response.hovered() || open {
            theme::paint_chip(ui.painter(), rect, theme::hover());
        }
        if let Some(glyph) = glyph {
            super::icons::paint(
                ui.painter(),
                super::icons::slot(rect, TEXT_INSET),
                glyph,
                theme::text2(),
            );
        }
        let arrow = egui::Rect::from_center_size(
            egui::pos2(rect.right() - TEXT_INSET - ARROW_SIZE / 2.0, rect.center().y),
            egui::vec2(ARROW_SIZE, ARROW_SIZE),
        );
        ui.painter().add(egui::containers::menu::SubMenuButton::arrow_shape(arrow, theme::text3()));
        let answer = if shortcut.is_empty() {
            0.0
        } else {
            GAP + GAP * 0.5 + painter_width(ui, shortcut, 11.5)
        };
        let label = fitted_label(
            ui,
            label,
            12.5,
            arrow.left() - answer - (rect.left() + TEXT_INSET + SLOT),
        );
        ui.painter().text(
            rect.left_center() + egui::vec2(TEXT_INSET + SLOT, 0.0),
            egui::Align2::LEFT_CENTER,
            &label,
            egui::FontId::proportional(12.5),
            theme::text(),
        );
        if !shortcut.is_empty() {
            ui.painter().text(
                egui::pos2(arrow.left() - GAP * 0.5, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                egui::FontId::proportional(11.5),
                theme::text3(),
            );
        }
        let name =
            if shortcut.is_empty() { label.to_owned() } else { format!("{label} ({shortcut})") };
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &name));
        // egui's own submenu machinery: it decides when to open (press, hover, arrow-right on a
        // focused row) and when to close, and it is what keeps one list open at a time.
        egui::containers::menu::SubMenu::new().show(ui, &response, |ui| {
            contents(ui);
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_long_label_ends_before_the_room_reserved_for_its_neighbour() {
        let ctx = egui::Context::default();
        let mut short = String::new();
        let mut long = String::new();
        let mut width = 0.0_f32;
        let _ = crate::test_frame::run(&ctx, Default::default(), |ui| {
            short = super::fitted_label(ui, "New", 12.5, 80.0);
            long = super::fitted_label(ui, "Restore default settings", 12.5, 80.0);
            width = super::painter_width(ui, &long, 12.5);
        });
        assert_eq!(short, "New", "a label that fits is not touched");
        assert!(long.ends_with('…'), "{long}");
        assert!(width <= 80.0, "the fitted label measures {width}");
        assert!(!long.contains("default settings"), "{long}");
    }
}
