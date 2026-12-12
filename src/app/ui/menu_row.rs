//! One row of a menu: the label on the left, the shortcut right-aligned in grey, so the
//! accelerator column lines up for every item without padding with spaces.

use crate::*;

/// The narrowest a row may get: the width every row used to be.
///
/// It is also the fallback while egui measures a popup it has not shown yet — on that sizing
/// pass the area has no size, so `available_width` is zero and a row would collapse.
const MIN_ROW: f32 = 160.0;

/// The widest a row may get, so one long popup cannot stretch the whole menu across the window.
const MAX_ROW: f32 = 420.0;

/// Where the icon starts, measured from the row's left edge.
///
/// It used to be 12 for a row that began with its label. With an icon in front, those 12 points
/// were blank space *and* the label moved 20 further right, so the popup read as double-padded;
/// the popup's own margin already gives the visual inset, so the row starts here instead.
const TEXT_INSET: f32 = 4.0;

/// The room an icon takes before the label. Reserved even on a row that has no icon, so the
/// labels of a popup all start on one line — the failure this file already fixed once.
const SLOT: f32 = 20.0;

/// The height of one row. A popup row and a 字体 sheet row are the same object to the eye, so
/// the sheet reads this instead of writing 26 again.
pub(crate) const ROW_H: f32 = 26.0;

/// The centre of the gutter glyph, measured from a row's left edge — the tick that marks a
/// chosen family and the icon that starts a menu row sit on the same axis.
pub(crate) const GUTTER_X: f32 = TEXT_INSET + SLOT / 2.0;

/// The air between a label and the shortcut column at the row's right edge.
const GAP: f32 = 18.0;

/// What a row's own text needs: the icon slot, the label, a gap, then the shortcut.
fn text_width(ui: &egui::Ui, label: &str, shortcut: &str) -> f32 {
    let measure = |text: &str, size: f32| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), egui::FontId::proportional(size), theme::text())
            .size()
            .x
    };
    let shortcut = if shortcut.is_empty() { 0.0 } else { GAP + measure(shortcut, 11.5) };
    TEXT_INSET + SLOT + measure(label, 12.5) + shortcut + TEXT_INSET
}

/// The width one row takes: the popup's own width, or more when this row's text needs it.
///
/// A popup is as wide as its widest child, and egui hands a brand-new popup the whole screen as
/// its available width. A row that filled whatever it was offered therefore pinned every menu at
/// `MAX_ROW` — 420 pt, twice what a menu row needs, and wider than the rows it drew, so the
/// shortcut column floated a screen away from the card's right edge. That is the width the
/// reader reported as "too wide again". So a row asks for the popup's width and not the screen's:
/// the first frame of a popup is the only one offered more than `MAX_ROW`, and from the second
/// frame on the offer is the width the popup settled at — which is what the rows below fill, so
/// the card and its rows share one right edge.
fn row_width(ui: &egui::Ui, label: &str, shortcut: &str) -> f32 {
    let offered = ui.available_width();
    let settled = offered.is_finite() && offered <= MAX_ROW + 8.0;
    let base = if settled { offered.max(MIN_ROW) } else { App::MENU_W };
    text_width(ui, label, shortcut).max(base).clamp(MIN_ROW, MAX_ROW)
}

impl App {
    /// The content width of every menu popup.
    ///
    /// A popup's width has to be decided before anything is laid out in it: egui offers a brand
    /// new popup the width of the whole screen as its "available" width, so one full-width child
    /// (a separator, or a row that fills the popup) would freeze the popup at that width for the
    /// rest of the session. Fixing the width here is what lets the rows below fill it.
    pub(crate) const MENU_W: f32 = 200.0;

    /// Draw one row; `true` when the reader picked it.
    pub(crate) fn menu_row(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
        Self::menu_row_icon(ui, None, label, shortcut)
    }

    /// Draw one row with an icon in the left slot; `true` when the reader picked it.
    pub(crate) fn menu_row_icon(
        ui: &mut egui::Ui, glyph: Option<super::icons::Glyph>, label: &str, shortcut: &str,
    ) -> bool {
        let width = row_width(ui, label, shortcut);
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
        ui.painter().text(
            rect.left_center() + egui::vec2(TEXT_INSET + SLOT, 0.0),
            egui::Align2::LEFT_CENTER,
            label,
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
    pub(crate) fn menu_submenu(
        ui: &mut egui::Ui, glyph: Option<super::icons::Glyph>, label: &str, shortcut: &str,
        contents: impl FnOnce(&mut egui::Ui),
    ) {
        // The slot lives outside whatever egui's button does, so the icon and the label keep the
        // same geometry as a painted row. `shortcut` is the answer the row names in grey, the way
        // 字体 names the current face, so a submenu row still lines up with the rows around it.
        let width = row_width(ui, label, shortcut);
        let (slot, _) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::hover());
        if let Some(glyph) = glyph {
            super::icons::paint(
                ui.painter(),
                super::icons::slot(slot, TEXT_INSET),
                glyph,
                theme::text2(),
            );
        }
        // Lay the button over the same row, after the icon slot and before the grey column.
        let right = if shortcut.is_empty() {
            slot.right()
        } else {
            slot.right() - text_width(ui, "", shortcut) + TEXT_INSET
        };
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(
                egui::pos2(slot.left() + TEXT_INSET + SLOT, slot.top()),
                egui::pos2(right, slot.bottom()),
            )),
            |ui| {
                let padding = ui.spacing().button_padding;
                ui.spacing_mut().button_padding.x = 0.0;
                // One width for every submenu, so a short list of choices cannot leave half the
                // card empty: the popup sizes itself to its widest child, and the rows inside
                // would otherwise take whatever width egui offers them.
                // The same size as a painted row: egui's default button text is 14, and a menu where one
                // label is a size larger is the same kind of tell as one label a few points to the left.
                ui.menu_button(egui::RichText::new(label).size(12.5).color(theme::text()), |ui| {
                    ui.set_min_width(Self::MENU_W);
                    contents(ui);
                });
                ui.spacing_mut().button_padding = padding;
            },
        );
        if !shortcut.is_empty() {
            ui.painter().text(
                slot.right_center() - egui::vec2(TEXT_INSET, 0.0),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                egui::FontId::proportional(11.5),
                theme::text3(),
            );
        }
    }

    /// One row whose answer is a stepper: the label on the left, `− n +` on the right.
    ///
    /// The number in the middle is a `DragValue`, so it can be dragged *or* clicked and typed —
    /// a size that only steps by one is three presses from 13 to 16 for no reason. A row like
    /// this is why 视图 keeps itself open when a press lands inside it: a menu that closes on
    /// every click turns two presses into two openings.
    pub(crate) fn menu_step_row(
        ui: &mut egui::Ui, glyph: Option<super::icons::Glyph>, label: &str, value: &mut f32,
        min: f32, max: f32,
    ) -> bool {
        let width = row_width(ui, label, "");
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::hover());
        if let Some(glyph) = glyph {
            super::icons::paint(
                ui.painter(),
                super::icons::slot(rect, TEXT_INSET),
                glyph,
                theme::text2(),
            );
        }
        ui.painter().text(
            rect.left_center() + egui::vec2(TEXT_INSET + SLOT, 0.0),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            theme::text(),
        );
        // Laid out from the right edge, so the control does not move as the number grows.
        let plus = egui::Rect::from_center_size(
            egui::pos2(rect.right() - 12.0, rect.center().y),
            egui::vec2(24.0, 22.0),
        );
        let minus = egui::Rect::from_center_size(
            egui::pos2(plus.left() - 26.0, rect.center().y),
            egui::vec2(24.0, 22.0),
        );
        let number = egui::Rect::from_min_max(
            egui::pos2(minus.left() - 36.0, rect.top() + 2.0),
            egui::pos2(minus.left() - 4.0, rect.bottom() - 2.0),
        );
        // The label salts the widget ids: two rows on one popup both have a `+` and a `−`, and
        // an id made of the glyph alone collided with the other row's (egui painted
        // "First/Second use of Widget ID" over both buttons and the click went to the first).
        let mut changed = false;
        if Self::step_at(ui, plus, "+", label, *value < max) {
            *value = (*value + 1.0).min(max);
            changed = true;
        }
        if Self::step_at(ui, minus, "−", label, *value > min) {
            *value = (*value - 1.0).max(min);
            changed = true;
        }
        let response = ui
            .put(number, egui::DragValue::new(value).speed(0.25).range(min..=max).max_decimals(0));
        if response.changed() {
            *value = value.round().clamp(min, max);
            changed = true;
        }
        changed
    }

    /// One drawn end of a stepper, at a rect this row computed; `true` on a press.
    pub(crate) fn step_at(
        ui: &mut egui::Ui, rect: egui::Rect, glyph: &str, salt: &str, enabled: bool,
    ) -> bool {
        let id = ui.scope_id().with(("step", salt, glyph));
        let response = ui.interact(rect, id, egui::Sense::click());
        if response.hovered() && enabled {
            ui.painter().rect_filled(rect.shrink(1.0), 3.0, ui.visuals().widgets.hovered.bg_fill);
        }
        let colour = if enabled { theme::text() } else { theme::text3() };
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(13.0),
            colour,
        );
        enabled && response.clicked()
    }
}
