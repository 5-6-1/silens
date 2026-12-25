//! Draw the reasons a reload was refused, each with its line in the file on disk.

use crate::i18n::{self, Val};
use crate::settings::settings::Problem;

pub(super) fn show(ui: &mut egui::Ui, problems: &[Problem]) {
    for problem in problems {
        let message = if problem.line == 0 {
            problem.message.clone()
        } else {
            i18n::tf(
                "settings-line-error",
                &[
                    ("line", Val::Num(problem.line as f64)),
                    ("message", Val::Text(&problem.message)),
                ],
            )
        };
        ui.colored_label(ui.visuals().error_fg_color, message);
    }
}

#[cfg(test)]
#[path = "settings_diagnostics_tests.rs"]
mod tests;
