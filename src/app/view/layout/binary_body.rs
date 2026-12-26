//! What a binary file shows where the text would be.
//!
//! Any file opens. A PNG opens under the image configuration and renders; a ZIP under the
//! default configuration says what it is instead of painting its bytes as replacement
//! characters. The notice sits in the middle of the body, where the reader looks for content, and
//! offers the alternatives: inspect the bytes as hexadecimal or choose a configuration that can
//! render the file.

use crate::i18n;
use crate::theme;

/// What the reader pressed on a binary page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BinaryChoice {
    #[default]
    Nothing,
    /// Look at the bytes themselves.
    Hex,
    /// Open the configuration picker: something else may render this file.
    Choose,
}

/// The body of a tab whose file is not text: what it is, how big, and what could show it.
pub(crate) fn binary_body(
    ui: &mut egui::Ui, path: Option<&std::path::Path>, size: u64,
) -> BinaryChoice {
    let mut choice = BinaryChoice::Nothing;
    ui.vertical_centered(|ui| {
        // A third of the way down, like the empty workspace: centred on the eye line rather
        // than the exact middle of a window that may be very tall.
        ui.add_space(ui.available_height() * 0.34);
        ui.label(egui::RichText::new(i18n::t("binary-title")).size(17.0).color(theme::text2()));
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(format!("{}  ·  {}", name(path), crate::text_size::bytes(size)))
                .size(12.0)
                .color(theme::text3()),
        );
        ui.add_space(14.0);
        ui.label(egui::RichText::new(i18n::t("binary-not-text")).size(12.5).color(theme::text3()));
        ui.add_space(2.0);
        ui.label(egui::RichText::new(i18n::t("binary-hint")).size(12.5).color(theme::text3()));
        // Advice the reader cannot act on is not advice: these are the two doors.
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let centre = ui.available_width() * 0.5;
            let buttons = 150.0;
            ui.add_space((centre - buttons * 0.5).max(0.0));
            if ui.button(egui::RichText::new(i18n::t("binary-hex")).size(13.0)).clicked() {
                choice = BinaryChoice::Hex;
            }
            ui.add_space(8.0);
            if ui.button(egui::RichText::new(i18n::t("binary-pick")).size(13.0)).clicked() {
                choice = BinaryChoice::Choose;
            }
        });
    });
    choice
}

fn name(path: Option<&std::path::Path>) -> String {
    path.and_then(|path| path.file_name())
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}
