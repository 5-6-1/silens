//! The one zoom row a picture carries: the ratio it is drawn at, `−`, `＋`, and back to the
//! original size.
//!
//! Two configurations show a picture (a raster image and an SVG), and the same row in both is
//! what makes them read as one viewer instead of two. It sits above the picture and starts where
//! the picture starts, so the two are one block rather than a caption and a stray row.

use crate::i18n;
use egui::{RichText, Ui};

use super::{Command, View, Zoom};

/// Draw the row. `percent` is the zoom the picture is being drawn at; `left_air` is the empty
/// space the picture itself starts after, so the row lines up with its left edge.
pub(crate) fn row(ui: &mut Ui, view: &mut View<'_>, percent: f32, left_air: f32) {
    ui.horizontal(|ui| {
        ui.add_space(left_air);
        ui.label(RichText::new(format!("{percent:.0}%")).size(12.0).color(view.palette.text2))
            .on_hover_text(i18n::t("zoom-hint"));
        if ui.small_button("−").on_hover_text(i18n::t("zoom-out")).clicked() {
            view.commands.push(Command::Zoom(Zoom::Out));
        }
        if ui.small_button("＋").on_hover_text(i18n::t("zoom-in")).clicked() {
            view.commands.push(Command::Zoom(Zoom::In));
        }
        // Named for the action, not a second way of saying "100%": the label on the left already
        // says where the picture is, this button says where it goes back to (the report read the
        // old `1:1` as a duplicate of the percentage).
        if ui.small_button(i18n::t("zoom-fit")).on_hover_text(i18n::t("zoom-fit-hint")).clicked() {
            view.commands.push(Command::Zoom(Zoom::Reset));
        }
    });
}
