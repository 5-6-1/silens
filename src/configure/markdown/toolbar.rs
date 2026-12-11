//! The Markdown formatting strip: what a source side shows in the menu bar.
//!
//! Every button here produces one [`Format`] and nothing else — the command itself lives in
//! `configure::markdown::format`, the same code the chords and (later) the toolbar of the rendered
//! side call. Keeping the buttons free of editing logic is what makes "one command, one undo step"
//! true for every entry point at once.

use crate::i18n::{self, Val};
use egui::RichText;

use crate::configure::Align;
use crate::configure::markdown::format::Format;
use crate::{app::icons, app::icons::Glyph};

/// Width the shell needs at the right end of this row for the configuration's name and the edit
/// switch. The strip measures itself against what is left over.
pub(crate) const RESERVED: f32 = 190.0;

/// Draw the strip: it writes the chosen command into `action`, and says whether the reader asked
/// for the page to be laid out again. A refresh is not a `Format` — it changes nothing in the file.
pub(crate) fn bar(ui: &mut egui::Ui, action: &mut Option<Format>) -> bool {
    ui.add_space(10.0);
    // The refresh comes first: it is the one control that is about the page rather than the text,
    // and at a narrow window the strip runs out of room before the right-hand side does — the
    // controls at the end are the ones that would be pushed under the configuration's name.
    let refreshed = refresh_chip(ui);
    // The shell draws the configuration's name and the edit switch at the right end of this same
    // row. Anything the strip adds past that point is drawn underneath them, so the strip stops
    // short of it rather than over it: the controls it cannot fit are the ones it leaves out.
    let mut room = ui.available_width() - RESERVED;
    let fits = |room: &mut f32, width: f32| {
        *room -= width;
        *room > 0.0
    };
    if fits(&mut room, 40.0) {
        heading_menu(ui, action);
    }
    if fits(&mut room, 34.0) {
        structure_menu(ui, action);
    }
    for (label, format) in
        [("B", Format::Bold), ("I", Format::Italic), ("S", Format::Strike), ("`", Format::Code)]
    {
        if !fits(&mut room, 26.0) {
            break;
        }
        let rich = match format {
            Format::Bold => RichText::new(label).strong(),
            Format::Italic => RichText::new(label).italics(),
            _ => RichText::new(label),
        };
        if chip(ui, rich).clicked() {
            *action = Some(format);
        }
    }
    if fits(&mut room, 46.0)
        && chip(ui, RichText::new(i18n::t("md-link")))
            .on_hover_text(i18n::t("md-link-hint"))
            .clicked()
    {
        *action = Some(Format::Link);
    }
    if fits(&mut room, 30.0) {
        table_menu(ui, action);
    }
    refreshed
}

/// `H1` — the block a line belongs to, with 正文 to take the marker off again.
fn heading_menu(ui: &mut egui::Ui, action: &mut Option<Format>) {
    ui.menu_button(RichText::new("H1"), |ui| {
        for level in 0..=6u8 {
            let label = if level == 0 {
                i18n::t("md-body")
            } else {
                i18n::tf("md-heading", &[("level", Val::Num(level as f64))])
            };
            // Level 0 removes the marker; `heading` treats it as "no hashes".
            if ui.button(label).clicked() {
                *action = Some(Format::Heading(level));
                ui.close();
            }
        }
    });
}

/// The structure dropdown: lists, tasks, links and tables.
///
/// It carries everything the strip cannot always show. A window narrow enough to hide the link
/// and table buttons would otherwise hide the commands themselves, and the strip is 750 points
/// wide on the machine this is written on, so that window is the ordinary one.
fn structure_menu(ui: &mut egui::Ui, action: &mut Option<Format>) {
    ui.menu_button(RichText::new("≡"), |ui| {
        if ui.button(i18n::t("md-bullets")).clicked() {
            *action = Some(Format::Bullet);
            ui.close();
        }
        if ui.button(i18n::t("md-numbered")).clicked() {
            *action = Some(Format::Ordered);
            ui.close();
        }
        if ui.button(i18n::t("md-task-toggle")).clicked() {
            *action = Some(Format::TaskToggle);
            ui.close();
        }
        ui.separator();
        if ui.button(i18n::t("md-link-menu")).clicked() {
            *action = Some(Format::Link);
            ui.close();
        }
        ui.menu_button(i18n::t("md-table"), |ui| {
            if ui
                .button(i18n::tf(
                    "md-insert-table",
                    &[("rows", Val::Num(2.0)), ("cols", Val::Num(2.0))],
                ))
                .clicked()
            {
                *action = Some(Format::Table { rows: 2, cols: 2 });
                ui.close();
            }
            ui.separator();
            for (label, format) in [
                (i18n::t("md-row-below"), Format::TableRow { add: true }),
                (i18n::t("md-row-remove"), Format::TableRow { add: false }),
                (i18n::t("md-col-left"), Format::TableColumn { add: true }),
                (i18n::t("md-col-remove"), Format::TableColumn { add: false }),
            ] {
                if ui.button(label).clicked() {
                    *action = Some(format);
                    ui.close();
                }
            }
            ui.separator();
            for (label, align) in [
                (i18n::t("md-align-left"), Align::Left),
                (i18n::t("md-align-center"), Align::Center),
                (i18n::t("md-align-right"), Align::Right),
            ] {
                if ui.button(label).clicked() {
                    *action = Some(Format::TableAlign(align));
                    ui.close();
                }
            }
        });
    });
}

/// A table sized by the reader instead of a grid picker: a grid would need its own hover state for
/// one command, and the sizes people actually want are three.
fn table_menu(ui: &mut egui::Ui, action: &mut Option<Format>) {
    ui.menu_button(RichText::new("▦"), |ui| {
        for (rows, cols) in [(2usize, 2usize), (2, 3), (3, 3), (4, 3)] {
            let label = i18n::tf(
                "md-table-size",
                &[("rows", Val::Num(rows as f64)), ("cols", Val::Num(cols as f64))],
            );
            if ui.button(label).clicked() {
                *action = Some(Format::Table { rows, cols });
                ui.close();
            }
        }
        ui.separator();
        // Rows and columns act on the table the caret is in, so the labels say "current".
        for (label, format) in [
            (i18n::t("md-row-below"), Format::TableRow { add: true }),
            (i18n::t("md-row-remove"), Format::TableRow { add: false }),
            (i18n::t("md-col-left"), Format::TableColumn { add: true }),
            (i18n::t("md-col-remove"), Format::TableColumn { add: false }),
        ] {
            if ui.button(label).clicked() {
                *action = Some(format);
                ui.close();
            }
        }
        ui.separator();
        // GFM keeps alignment in the row under the header, and the page reads it from there; the
        // three answers are all a column can give, so they are three buttons rather than a menu.
        for (label, align) in [
            (i18n::t("md-align-left"), Align::Left),
            (i18n::t("md-align-center"), Align::Center),
            (i18n::t("md-align-right"), Align::Right),
        ] {
            if ui.button(label).clicked() {
                *action = Some(Format::TableAlign(align));
                ui.close();
            }
        }
    });
}

/// One word-shaped button, in the strip's own rhythm.
///
/// A frame-less button draws no chrome, so egui does not guess a pointer: the strip says it.
fn chip(ui: &mut egui::Ui, text: RichText) -> egui::Response {
    let button = egui::Button::new(text.size(12.0)).frame(false).min_size(egui::vec2(22.0, 22.0));
    ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The refresh control: an icon rather than a word, because it is the one command here that is
/// about the page and not about the text, and it sits apart from the formatting at the head of
/// the strip.
///
/// Drawn the way the window's own tool buttons are drawn, so the two strips in this bar look like
/// one bar: the same 22-point target, a chip under the pointer, and the icon in the text colour.
fn refresh_chip(ui: &mut egui::Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    let hovered = response.hovered();
    if hovered {
        crate::theme::paint_chip(ui.painter(), rect, crate::theme::hover());
    }
    let colour = if hovered { crate::theme::text() } else { crate::theme::text2() };
    icons::paint(ui.painter(), icons::slot(rect, 3.0), Glyph::Refresh, colour);
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(i18n::t("md-reflow"));
    // Painted, not built: without a name a screen reader meets an unnamed custom box.
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), i18n::t("md-reflow"))
    });
    response.clicked()
}
